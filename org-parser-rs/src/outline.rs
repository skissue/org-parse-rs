use crate::elements::{Position, literal_block_len};
use crate::{
    Context, Document, ElementKind, Heading, Headline, Parser, Section, Todo, first_line,
    skip_blank,
};
use std::{iter::Peekable, num::NonZeroUsize};

pub(super) fn todo_keywords(mut source: &str) -> Vec<Todo<'_>> {
    let mut todos = Vec::new();
    while !source.is_empty() {
        let line = first_line(source);
        if let Some(len) = literal_block_len(source, line.trim()) {
            source = &source[len..];
            continue;
        }
        source = &source[line.len()..];
        let Some((key, value)) = line
            .trim_start()
            .strip_prefix("#+")
            .and_then(|s| s.split_once(':'))
        else {
            continue;
        };
        if !["TODO", "SEQ_TODO", "TYP_TODO"]
            .iter()
            .any(|k| key.eq_ignore_ascii_case(k))
        {
            continue;
        }
        let mut done = false;
        let mut words = value.split_ascii_whitespace().peekable();
        while let Some(word) = words.next() {
            if word == "|" {
                done = true;
            } else {
                let keyword = word.split('(').next().unwrap();
                todos.push(Todo {
                    keyword,
                    done: done || words.peek().is_none(),
                });
            }
        }
    }
    if todos.is_empty() {
        todos.extend([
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
    todos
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

impl<'s> Parser<'s, '_> {
    pub(super) fn document(&self) -> Document<'s> {
        let mut outline = self
            .source
            .split_inclusive('\n')
            .filter_map(|line| {
                let level = level(line)?;
                (level.get() < self.config.inline_task_min_level)
                    .then(|| (self.span(line).start, level))
            })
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

    pub(super) fn inline_task(
        &self,
        text: &'s str,
        line: &'s str,
        depth: NonZeroUsize,
    ) -> (ElementKind<'s>, usize) {
        let heading = self.heading(line.trim_end_matches('\n'), depth);
        let mut end = line.len();
        for next in text[end..].split_inclusive('\n') {
            if let Some(level) = level(next) {
                if next[level.get()..]
                    .trim_matches([' ', '\t', '\n'])
                    .eq_ignore_ascii_case("END")
                {
                    let body = self.body_at(&text[line.len()..end], Position::Heading);
                    return (
                        ElementKind::InlineTask {
                            heading,
                            body: Some(body),
                        },
                        end + next.len(),
                    );
                }
                break;
            }
            end += next.len();
        }
        (
            ElementKind::InlineTask {
                heading,
                body: None,
            },
            line.len(),
        )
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
            && line
                .trim_end_matches([' ', '\t'])
                .strip_suffix(last)
                .is_some_and(|s| s.ends_with([' ', '\t']))
            && group
                .chars()
                .all(|c| c.is_alphanumeric() || "_@#%:".contains(c))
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
