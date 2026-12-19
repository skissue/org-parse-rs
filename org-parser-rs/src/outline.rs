use crate::elements::{Position, keyword};
use crate::inline::target_value;
use crate::syntax::{case_fold, is_alnum};
use crate::{
    AffiliatedKind, Context, Document, Element, ElementKind, Heading, Headline, LinkFormat, Object,
    ObjectKind, Parser, RowKind, Section, Table, Todo, skip_blank,
};
use std::{
    borrow::Cow, cmp::Reverse, collections::VecDeque, iter::Peekable, num::NonZeroUsize, ops::Range,
};

fn todo_key(key: &str) -> bool {
    ["TODO", "SEQ_TODO", "TYP_TODO"]
        .iter()
        .any(|k| key.eq_ignore_ascii_case(k))
}

fn abbreviation(value: &str) -> Option<(&str, &str)> {
    if let Some(quoted) = value.strip_prefix('"') {
        for (i, _) in quoted.rmatch_indices('"') {
            let name = &quoted[..i];
            let tail = &quoted[i + 1..];
            if name.chars().nth(1).is_some()
                && !name.ends_with('\\')
                && tail.starts_with([' ', '\t'])
            {
                return Some((name, tail.trim_start_matches([' ', '\t'])));
            }
        }
    }
    let (name, template) = value.split_once([' ', '\t'])?;
    Some((name, template.trim_start_matches([' ', '\t'])))
}

fn level(line: &str) -> Option<NonZeroUsize> {
    let rest = line.trim_start_matches('*');
    if !rest.starts_with(' ') {
        return None;
    }
    NonZeroUsize::new(line.len() - rest.len())
}

// Org searches as far as the first valid cookie, even past ordinary words.
fn priority(text: &str) -> (Option<usize>, &str) {
    for (pos, _) in text.match_indices("[#") {
        let rest = &text[pos + 2..];
        let (value, len) = match rest.as_bytes() {
            [letter, b']', ..] if letter.is_ascii_alphabetic() => (*letter as usize, 2),
            [digit @ b'0'..=b'9', b']', ..] => ((digit - b'0') as usize, 2),
            [b'1'..=b'6', b'0'..=b'9', b']', ..] => {
                let number = rest[..2].parse().unwrap();
                if number > 64 {
                    continue;
                }
                (number, 3)
            }
            _ => continue,
        };
        let tail = &rest[len..];
        return (Some(value), tail.strip_prefix(' ').unwrap_or(tail));
    }
    (None, text)
}

struct Discovery<'s> {
    targets: Vec<&'s str>,
    // From the bracket link's start through the end of its sibling group.
    probes: Option<Vec<(Range<usize>, Cow<'s, str>)>>,
}

// Resolution defers headline and inline task titles until all body links
// have used the abbreviation table.
enum Pass<'a, 'tree, 's> {
    Settings(&'a mut Discovery<'s>),
    Links(&'a mut VecDeque<&'tree mut [Object<'s>]>),
}

impl<'s> Parser<'s, '_> {
    // A setting anywhere in the buffer can change the first headline. Only
    // pre-parse sections with a candidate, using the normal container bounds.
    pub(super) fn read_settings(&mut self) {
        let mut start = 0;
        let mut end = 0;
        let mut candidate = false;
        let mut discovery = Discovery {
            targets: Vec::new(),
            probes: self.source.contains("<<<").then(Vec::new),
        };
        for line in self.source.split_inclusive('\n').chain([""]) {
            let level = self.headline_level(line);
            if line.is_empty() || level.is_some() {
                let position = if start == 0 {
                    Position::Preamble
                } else {
                    Position::Heading
                };
                if candidate
                    && let Some(mut section) = self.section(&self.source[start..end], position)
                {
                    self.visit_elements(&mut section.elements, &mut Pass::Settings(&mut discovery));
                }
                if let Some(level) = level
                    && line.contains("<<<")
                {
                    let mut heading = self.heading(line.trim_end_matches('\n'), level);
                    self.visit_objects(&mut heading.title, &mut Pass::Settings(&mut discovery));
                }
                candidate = false;
                start = end + line.len();
            } else if line.contains("<<<")
                || keyword(line)
                    .is_some_and(|(key, _)| todo_key(key) || key.eq_ignore_ascii_case("LINK"))
            {
                candidate = true;
            }
            end += line.len();
        }
        // Org asks for the context at the final '>' of every candidate,
        // even one inside code. Only links on the way to that position can
        // disable abbreviations. All definitions are available by this point.
        if let Some(probes) = discovery.probes
            && self
                .abbreviations
                .values()
                .flatten()
                .any(|v| v.contains("%("))
        {
            let mut probes = probes.into_iter().peekable();
            let mut active = Vec::new();
            for (at, _) in self.source.match_indices('<') {
                let Some(value) = self.source[at..]
                    .strip_prefix("<<<")
                    .and_then(|s| target_value(s, ">>>"))
                else {
                    continue;
                };
                let pos = self.span(value).end + 2;
                while let Some((range, raw)) = probes.next_if(|(r, _)| r.start <= pos) {
                    active.push((range.end, raw));
                }
                active.retain(|(end, _)| pos < *end);
                for (_, raw) in &active {
                    self.expand_link(raw);
                }
            }
        }
        // Enable matching only after discovery, so links cannot hide targets.
        for value in discovery.targets.into_iter().rev() {
            let initial = case_fold(value.chars().next().unwrap());
            self.radio_targets.entry(initial).or_default().push(value);
        }
        for group in self.radio_targets.values_mut() {
            group.sort_by_cached_key(|value| Reverse(value.chars().count()));
            group.dedup();
        }
        if self.todos.is_empty() {
            self.todos.extend([
                Todo {
                    keyword: "TODO",
                    done: false,
                },
                Todo {
                    keyword: "DONE",
                    done: true,
                },
            ]);
        }
    }

    fn visit_objects(&mut self, objects: &mut [Object<'s>], pass: &mut Pass<'_, '_, 's>) {
        use ObjectKind as O;
        let mut pending = vec![objects.iter_mut()];
        while let Some(siblings) = pending.last_mut() {
            let Some(object) = siblings.next() else {
                pending.pop();
                continue;
            };
            match &mut object.kind {
                O::RadioTarget { value, contents } => match pass {
                    Pass::Settings(discovery) => discovery.targets.push(value),
                    Pass::Links(_) => pending.push(contents.iter_mut()),
                },
                O::Bold(children)
                | O::Italic(children)
                | O::StrikeThrough(children)
                | O::Underline(children)
                | O::Subscript(children)
                | O::Superscript(children)
                | O::FootnoteReference {
                    definition: Some(children),
                    ..
                } => {
                    pending.push(children.iter_mut());
                }
                O::Link(link) => {
                    match pass {
                        Pass::Settings(discovery) => {
                            if link.format == LinkFormat::Bracket
                                && let Some(probes) = &mut discovery.probes
                            {
                                let end = siblings
                                    .as_slice()
                                    .last()
                                    .map_or(object.span.end, |last| last.span.end);
                                probes
                                    .push((object.span.start..end, std::mem::take(&mut link.raw)));
                            }
                        }
                        Pass::Links(_) => self.resolve_link(link),
                    }
                    pending.push(link.contents.iter_mut());
                }
                // Citation affixes don't define radio targets. Org parses
                // both common affixes before the individual references.
                O::Citation {
                    prefix,
                    suffix,
                    contents,
                    ..
                } if matches!(pass, Pass::Links(_)) => {
                    pending.push(contents.iter_mut());
                    pending.push(suffix.iter_mut());
                    pending.push(prefix.iter_mut());
                }
                O::CitationReference { prefix, suffix, .. } => {
                    pending.push(suffix.iter_mut());
                    pending.push(prefix.iter_mut());
                }
                _ => {}
            }
        }
    }

    fn visit_elements<'tree>(
        &mut self,
        elements: &'tree mut [Element<'s>],
        pass: &mut Pass<'_, 'tree, 's>,
    ) {
        use ElementKind as E;
        let end = elements.last().map_or(0, |element| element.span.end);
        for element in elements {
            for keyword in &mut element.affiliated {
                if let AffiliatedKind::Caption { long, short } = &mut keyword.kind {
                    self.visit_objects(short, pass);
                    self.visit_objects(long, pass);
                }
            }
            match &mut element.kind {
                E::Keyword { .. } if matches!(pass, Pass::Links(_)) => {
                    // On rejection Org rewinds, consumes one keyword, then
                    // tries the remaining affiliations (including captions) again.
                    if !element.affiliated.is_empty() {
                        continue;
                    }
                    for line in self.source[element.span.start..end].split_inclusive('\n') {
                        let Some(mut kind) = self.affiliation(line) else {
                            break;
                        };
                        if let AffiliatedKind::Caption { short, long } = &mut kind {
                            self.visit_objects(short, pass);
                            self.visit_objects(long, pass);
                        }
                    }
                }
                E::Keyword { key, value } if key == "LINK" => {
                    if let Some((name, template)) = abbreviation(value) {
                        self.abbreviations.entry(name).or_default().push(template);
                    }
                }
                E::Keyword { key, value } if todo_key(key) => {
                    let mut done = false;
                    let mut words = value.split_ascii_whitespace().peekable();
                    while let Some(word) = words.next() {
                        if word == "|" {
                            done = true;
                        } else {
                            self.todos.push(Todo {
                                keyword: word.split('(').next().unwrap(),
                                done: done || words.peek().is_none(),
                            });
                        }
                    }
                }
                E::CenterBlock(body)
                | E::QuoteBlock(body)
                | E::Drawer { body, .. }
                | E::FootnoteDefinition { body, .. }
                | E::DynamicBlock { body, .. }
                | E::SpecialBlock { body, .. } => self.visit_elements(&mut body.elements, pass),
                E::InlineTask { heading, body } => {
                    match pass {
                        Pass::Settings(_) => self.visit_objects(&mut heading.title, pass),
                        Pass::Links(titles) => titles.push_back(&mut heading.title),
                    }
                    if let Some(body) = body {
                        self.visit_elements(&mut body.elements, pass);
                    }
                }
                E::PlainList { items, .. } => {
                    for item in items {
                        self.visit_objects(&mut item.tag, pass);
                        self.visit_elements(&mut item.body.elements, pass);
                    }
                }
                E::Paragraph(objects) | E::VerseBlock(objects) => self.visit_objects(objects, pass),
                E::Table {
                    contents: Table::Org(rows),
                    ..
                } => {
                    for row in rows {
                        if let RowKind::Standard(cells) = &mut row.kind {
                            for cell in cells {
                                self.visit_objects(&mut cell.contents, pass);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn headline_level(&self, line: &str) -> Option<NonZeroUsize> {
        level(line).filter(|n| n.get() < self.config.inline_task_min_level)
    }

    pub(super) fn document(&mut self) -> Document<'s> {
        let mut outline = self
            .source
            .split_inclusive('\n')
            .filter_map(|line| Some((self.span(line).start, self.headline_level(line)?)))
            .peekable();
        let end = outline
            .peek()
            .map_or(self.source.len(), |&(start, _)| start);
        let mut doc = Document {
            source: self.source,
            preamble: self.section(&self.source[..end], Position::Preamble),
            headings: self.headlines(&mut outline, 0),
        };
        // Lookahead can parse a list before its preceding paragraph. Only
        // commit stateful link effects in Org's order on the finished tree.
        if !self.abbreviations.is_empty()
            || self.config.link_translation.is_some()
            || self.source.contains("[[~")
        {
            let mut titles = VecDeque::new();
            if let Some(section) = &mut doc.preamble {
                self.visit_elements(&mut section.elements, &mut Pass::Links(&mut titles));
            }
            let mut headings: Vec<_> = doc.headings.iter_mut().rev().collect();
            while let Some(headline) = headings.pop() {
                titles.push_back(&mut headline.heading.title);
                if let Some(section) = &mut headline.section {
                    self.visit_elements(&mut section.elements, &mut Pass::Links(&mut titles));
                }
                headings.extend(headline.children.iter_mut().rev());
            }
            while let Some(title) = titles.pop_front() {
                self.visit_objects(title, &mut Pass::Links(&mut titles));
            }
        }
        doc
    }

    fn headlines(
        &self,
        outline: &mut Peekable<impl Iterator<Item = (usize, NonZeroUsize)>>,
        parent: usize,
    ) -> Vec<Headline<'s>> {
        let mut result = Vec::new();
        while let Some((start, level)) = outline.next_if(|(_, level)| level.get() > parent) {
            let section_end = outline.peek().map_or(self.source.len(), |&(pos, _)| pos);
            let text = &self.source[start..section_end];
            let (line, body) = text.split_once('\n').unwrap_or((text, &text[text.len()..]));
            let children = self.headlines(outline, level.get());
            let end = children.last().map_or(section_end, |h| h.span.end);
            result.push(Headline {
                span: start..end,
                heading: self.heading(line, level),
                section: self.section(body, Position::Heading),
                children,
            });
        }
        result
    }

    fn section(&self, text: &'s str, mut position: Position) -> Option<Section<'s>> {
        let body = skip_blank(text);
        if position == Position::Heading && text.len() != body.len() {
            position = Position::Body;
        }
        (!body.is_empty()).then(|| Section {
            span: self.span(body),
            elements: self.elements(body, position),
        })
    }

    pub(super) fn task_level(&self, line: &str) -> Option<NonZeroUsize> {
        level(line).filter(|n| n.get() >= self.config.inline_task_min_level)
    }

    pub(super) fn task_bounds(&self, text: &'s str, line: &str) -> (Option<&'s str>, usize) {
        let mut end = line.len();
        for next in text[end..].split_inclusive('\n') {
            if let Some(level) = level(next) {
                if next[level.get()..]
                    .trim_matches([' ', '\t', '\n'])
                    .eq_ignore_ascii_case("END")
                {
                    return (Some(&text[line.len()..end]), end + next.len());
                }
                break;
            }
            end += next.len();
        }
        (None, line.len())
    }

    pub(super) fn inline_task(
        &self,
        text: &'s str,
        line: &'s str,
        depth: NonZeroUsize,
    ) -> (ElementKind<'s>, usize) {
        let heading = self.heading(line.trim_end_matches('\n'), depth);
        let (contents, len) = self.task_bounds(text, line);
        let body = contents.map(|s| self.body_at(s, Position::Heading));
        (ElementKind::InlineTask { heading, body }, len)
    }

    fn heading(&self, line: &'s str, level: NonZeroUsize) -> Heading<'s> {
        let mut rest = line[level.get()..].trim_start_matches([' ', '\t']);
        let word = rest.split(' ').next().unwrap();
        let todo = self
            .todos
            .iter()
            .find(|state| state.keyword == word)
            .map(|state| Todo {
                keyword: word,
                done: state.done,
            });
        if todo.is_some() {
            rest = rest[word.len()..].trim_start_matches([' ', '\t']);
        }
        let (priority, mut rest) = priority(rest);
        let commented = rest == "COMMENT" || rest.starts_with("COMMENT ");
        if commented {
            rest = &rest["COMMENT".len()..];
        }
        // A tag group or whitespace can leave an empty text node, whereas
        // metadata ending exactly at end of line leaves no title objects.
        let has_title = !rest.is_empty() || line.ends_with([' ', '\t']);
        rest = rest.trim_matches([' ', '\t']);
        let mut tags = Vec::new();
        let last = rest.rsplit([' ', '\t']).next().unwrap();
        if let Some(group) = last.strip_prefix(':').and_then(|s| s.strip_suffix(':'))
            && !group.is_empty()
            && line
                .trim_end_matches([' ', '\t'])
                .strip_suffix(last)
                .is_some_and(|s| s.ends_with([' ', '\t']))
            && group.chars().all(|c| is_alnum(c) || "_@#%:".contains(c))
        {
            tags.extend(group.split(':'));
            rest = rest[..rest.len() - last.len()].trim_end_matches([' ', '\t']);
        }
        let title = if has_title {
            self.objects(rest, Context::Title)
        } else {
            Vec::new()
        };
        Heading {
            level,
            todo,
            priority,
            commented,
            raw_title: rest.trim(),
            title,
            tags,
        }
    }
}
