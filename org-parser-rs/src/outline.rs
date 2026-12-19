use crate::elements::{Position, keyword};
use crate::syntax::{case_fold, is_alnum};
use crate::{
    AffiliatedKind, Context, Document, Element, ElementKind, Heading, Headline, Object, ObjectKind,
    Parser, RowKind, Section, Table, Todo, skip_blank,
};
use std::{cmp::Reverse, iter::Peekable, num::NonZeroUsize};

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

// Look only in accepted objects: a literal block, a discarded caption, or
// a citation affix can contain the same delimiters without defining a link.
fn collect_targets<'s>(objects: &[Object<'s>], targets: &mut Vec<&'s str>) {
    use ObjectKind as O;
    let mut pending = vec![objects];
    while let Some(objects) = pending.pop() {
        for object in objects {
            match &object.kind {
                O::RadioTarget { value, .. } => targets.push(value),
                O::Bold(children)
                | O::Italic(children)
                | O::StrikeThrough(children)
                | O::Underline(children)
                | O::Subscript(children)
                | O::Superscript(children)
                | O::FootnoteReference {
                    definition: Some(children),
                    ..
                } => pending.push(children),
                O::Link(link) => pending.push(&link.contents),
                _ => {}
            }
        }
    }
}

impl<'s> Parser<'s, '_> {
    // A setting anywhere in the buffer can change the first headline. Only
    // pre-parse sections with a candidate, using the normal container bounds.
    pub(super) fn read_settings(&mut self) {
        let mut start = 0;
        let mut end = 0;
        let mut candidate = false;
        let mut targets = Vec::new();
        for line in self.source.split_inclusive('\n').chain([""]) {
            let level = self.headline_level(line);
            if line.is_empty() || level.is_some() {
                let position = if start == 0 {
                    Position::Preamble
                } else {
                    Position::Heading
                };
                if candidate && let Some(section) = self.section(&self.source[start..end], position)
                {
                    self.collect_settings(&section.elements, &mut targets);
                }
                if let Some(level) = level
                    && line.contains("<<<")
                {
                    let heading = self.heading(line.trim_end_matches('\n'), level);
                    collect_targets(&heading.title, &mut targets);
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
        // Enable matching only after discovery, so links cannot hide targets.
        for value in targets.into_iter().rev() {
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

    fn collect_settings(&mut self, elements: &[Element<'s>], targets: &mut Vec<&'s str>) {
        use ElementKind as E;
        for element in elements {
            for keyword in &element.affiliated {
                if let AffiliatedKind::Caption { long, short } = &keyword.kind {
                    collect_targets(long, targets);
                    collect_targets(short, targets);
                }
            }
            match &element.kind {
                E::Keyword { key, value } if key == "LINK" => {
                    if let Some((name, template)) = abbreviation(value) {
                        self.abbreviations.insert(name, template);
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
                | E::SpecialBlock { body, .. } => self.collect_settings(&body.elements, targets),
                E::InlineTask { heading, body } => {
                    collect_targets(&heading.title, targets);
                    if let Some(body) = body {
                        self.collect_settings(&body.elements, targets);
                    }
                }
                E::PlainList { items, .. } => {
                    for item in items {
                        collect_targets(&item.tag, targets);
                        self.collect_settings(&item.body.elements, targets);
                    }
                }
                E::Paragraph(objects) | E::VerseBlock(objects) => collect_targets(objects, targets),
                E::Table {
                    contents: Table::Org(rows),
                    ..
                } => {
                    for row in rows {
                        if let RowKind::Standard(cells) = &row.kind {
                            for cell in cells {
                                collect_targets(&cell.contents, targets);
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

    pub(super) fn document(&self) -> Document<'s> {
        let mut outline = self
            .source
            .split_inclusive('\n')
            .filter_map(|line| Some((self.span(line).start, self.headline_level(line)?)))
            .peekable();
        let end = outline
            .peek()
            .map_or(self.source.len(), |&(start, _)| start);
        Document {
            source: self.source,
            preamble: self.section(&self.source[..end], Position::Preamble),
            headings: self.headlines(&mut outline, 0),
        }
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
