//! Parse complete Org documents into a tree borrowing the original source.
//! Spans are half-open UTF-8 byte ranges into [`Document::source`].

mod ast;
mod inline;
mod outline;
mod time;

pub use ast::*;
use inline::Context;
use std::ops::Range;
pub use time::*;

pub fn parse(source: &str) -> Document<'_> {
    Config::default().parse(source)
}

/// Buffer settings that aren't specified in the document itself.
#[derive(Debug)]
pub struct Config {
    pub entities: Vec<String>,
    pub builtin_entities: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            entities: Vec::new(),
            builtin_entities: true,
        }
    }
}

impl Config {
    pub fn parse<'s>(&self, source: &'s str) -> Document<'s> {
        Parser {
            source,
            config: self,
            todos: outline::todo_keywords(source),
        }
        .document()
    }
}

struct Parser<'s, 'config> {
    source: &'s str,
    config: &'config Config,
    todos: Vec<Todo<'s>>,
}

impl<'s> Parser<'s, '_> {
    fn span(&self, part: &str) -> Range<usize> {
        self.source.substr_range(part).expect("source slice").into()
    }

    fn elements(&self, text: &'s str) -> Vec<Element<'s>> {
        let mut rest = text;
        let mut elements = Vec::new();
        while !rest.is_empty() {
            let len = rest
                .split_inclusive('\n')
                .take_while(|line| !blank(line))
                .map(str::len)
                .sum();
            let (paragraph, tail) = rest.split_at(len);
            let after = skip_blank(tail);
            elements.push(Element {
                span: self.span(&rest[..rest.len() - after.len()]),
                post_blank: tail[..tail.len() - after.len()]
                    .split_inclusive('\n')
                    .count(),
                affiliated: Vec::new(),
                kind: ElementKind::Paragraph(self.objects(paragraph, Context::Standard)),
            });
            rest = after;
        }
        elements
    }
}

fn blank(line: &str) -> bool {
    line.trim_matches([' ', '\t', '\n']).is_empty()
}

fn skip_blank(text: &str) -> &str {
    let len: usize = text
        .split_inclusive('\n')
        .take_while(|line| line.trim_matches([' ', '\t', '\r', '\n']).is_empty())
        .map(str::len)
        .sum();
    &text[len..]
}
