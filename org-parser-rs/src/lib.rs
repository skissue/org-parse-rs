//! Parse complete Org documents into a tree borrowing the original source.
//! Spans are half-open UTF-8 byte ranges into [`Document::source`].

mod ast;
mod babel;
mod elements;
mod footnote;
mod inline;
mod outline;
mod syntax;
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
    pub inline_task_min_level: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            entities: Vec::new(),
            builtin_entities: true,
            inline_task_min_level: 15,
        }
    }
}

impl Config {
    pub fn parse<'s>(&self, source: &'s str) -> Document<'s> {
        let mut parser = Parser {
            source,
            config: self,
            todos: Vec::new(),
        };
        parser.read_settings();
        parser.document()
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
}

fn first_line(text: &str) -> &str {
    text.split_inclusive('\n').next().unwrap_or(text)
}

fn skip_blank(text: &str) -> &str {
    let len: usize = text
        .split_inclusive('\n')
        .take_while(|line| line.trim_matches([' ', '\t', '\r', '\n']).is_empty())
        .map(str::len)
        .sum();
    &text[len..]
}
