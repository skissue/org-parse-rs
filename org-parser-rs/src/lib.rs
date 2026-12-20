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
use std::{collections::HashMap, ops::Range};
pub use time::*;

pub fn parse(source: &str) -> Document<'_> {
    Config::default().parse(source)
}

/// Translate a normalized link type and path, or return `None` to keep them.
pub type LinkTranslation = fn(kind: &str, path: &str) -> Option<(String, String)>;

/// Buffer settings that aren't specified in the document itself.
#[derive(Debug)]
pub struct Config {
    pub entities: Vec<String>,
    pub builtin_entities: bool,
    pub inline_task_min_level: usize,
    /// Defaults for bracket links, overridden by the document's `#+LINK` keywords.
    pub link_abbreviations: HashMap<String, String>,
    pub link_translation: Option<LinkTranslation>,
    /// Recognize `~name` in bracket links. The default consults the account
    /// database on supported Unix systems and returns false elsewhere.
    /// Set to `|_| false` to avoid OS lookups.
    pub home_user_exists: fn(&str) -> bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            entities: Vec::new(),
            builtin_entities: true,
            inline_task_min_level: 15,
            link_abbreviations: HashMap::new(),
            link_translation: None,
            home_user_exists: std::cfg_select! {
                any(
                    target_os = "linux", target_os = "android", target_os = "macos",
                    target_os = "freebsd", target_os = "dragonfly", target_os = "openbsd",
                    target_os = "netbsd", target_os = "redox", target_os = "solaris",
                    target_os = "illumos", target_os = "haiku", target_os = "hurd",
                ) => |name| uzers::get_user_by_name(name).is_some(),
                _ => |_| false,
            },
        }
    }
}

impl Config {
    pub fn parse<'s>(&self, source: &'s str) -> Document<'s> {
        let mut parser = Parser {
            source,
            config: self,
            odd_levels_only: false,
            todos: Vec::new(),
            abbreviations: self
                .link_abbreviations
                .iter()
                .map(|(name, template)| (name.as_str(), vec![template.as_str()]))
                .collect(),
            radio_targets: HashMap::new(),
        };
        parser.read_settings();
        parser.document()
    }
}

struct Parser<'s: 'config, 'config> {
    source: &'s str,
    config: &'config Config,
    odd_levels_only: bool,
    todos: Vec<Todo<'s>>,
    abbreviations: HashMap<&'config str, Vec<&'config str>>,
    radio_targets: HashMap<char, Vec<&'s str>>,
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
