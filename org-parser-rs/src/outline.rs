use crate::{Context, Document, Heading, Headline, Parser, Section, Todo, skip_blank};
use std::{iter::Peekable, num::NonZeroUsize};

pub(super) fn todo_keywords(source: &str) -> Vec<Todo<'_>> {
    let mut todos = Vec::new();
    for line in source.lines() {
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

impl<'s> Parser<'s, '_> {
    pub(super) fn document(&self) -> Document<'s> {
        let mut outline = self
            .source
            .split_inclusive('\n')
            .filter_map(|line| {
                let level = level(line)?;
                (level.get() < 15).then(|| (self.span(line).start, level))
            })
            .peekable();
        let end = outline
            .peek()
            .map_or(self.source.len(), |&(start, _)| start);
        Document {
            source: self.source,
            preamble: self.section(&self.source[..end]),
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
                section: self.section(body),
                children,
            });
        }
        result
    }

    fn section(&self, text: &'s str) -> Option<Section<'s>> {
        let body = skip_blank(text);
        (!body.is_empty()).then(|| Section {
            span: self.span(body),
            elements: self.elements(body),
        })
    }

    fn heading(&self, line: &'s str, level: NonZeroUsize) -> Heading<'s> {
        let mut rest = line[level.get()..].trim_matches([' ', '\t']);
        let mut todo = None;
        if let Some(word) = rest.split_ascii_whitespace().next()
            && let Some(state) = self.todos.iter().find(|state| state.keyword == word)
        {
            todo = Some(Todo {
                keyword: word,
                done: state.done,
            });
            rest = rest[word.len()..].trim_start_matches([' ', '\t']);
        }
        let mut priority = None;
        if let Some((value, tail)) = rest.strip_prefix("[#").and_then(|s| s.split_once(']')) {
            priority = match value.as_bytes() {
                [c @ b'A'..=b'Z'] => Some(*c as usize),
                [b'0'..=b'9'] | [b'0'..=b'9', b'0'..=b'9'] => value.parse().ok(),
                _ => None,
            };
            if priority.is_some() {
                rest = tail.trim_start_matches([' ', '\t']);
            }
        }
        let commented = rest == "COMMENT"
            || rest
                .strip_prefix("COMMENT")
                .is_some_and(|s| s.starts_with([' ', '\t']));
        if commented {
            rest = rest["COMMENT".len()..].trim_start_matches([' ', '\t']);
        }
        let mut tags = Vec::new();
        let last = rest.rsplit([' ', '\t']).next().unwrap();
        if let Some(group) = last.strip_prefix(':').and_then(|s| s.strip_suffix(':'))
            && group
                .chars()
                .all(|c| c.is_alphanumeric() || "_@#%:".contains(c))
        {
            tags.extend(group.split(':'));
            rest = rest[..rest.len() - last.len()].trim_end_matches([' ', '\t']);
        }
        let title = if rest.is_empty() && todo.is_some() {
            Vec::new()
        } else {
            self.objects(rest, Context::Title)
        };
        Heading {
            level,
            todo,
            priority,
            commented,
            raw_title: rest,
            title,
            tags,
        }
    }
}
