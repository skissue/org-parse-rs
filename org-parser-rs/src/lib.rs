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
use std::{collections::HashMap, fmt, ops::Range};
pub use time::*;

/// Parse with the default settings, without inline tasks.
///
/// # Panics
/// Panics if headlines nest more than 32 deep. Use [`try_parse`] to handle
/// the error or [`Config::max_headline_depth`] to change the limit.
#[track_caller]
pub fn parse(source: &str) -> Document<'_> {
    Config::default().parse(source)
}

/// Like [`Config::try_parse`] with the default headline depth limit of 32
/// and inline tasks disabled.
pub fn try_parse(source: &str) -> Result<Document<'_>, ParseError> {
    Config::default().try_parse(source)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    /// Org can produce overlapping headline subtrees with both settings enabled.
    InlineTasksWithOddLevels,
    /// A headline would exceed [`Config::max_headline_depth`].
    HeadlineDepthExceeded { limit: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InlineTasksWithOddLevels => {
                f.write_str("inline tasks are not supported with #+STARTUP: odd")
            }
            Self::HeadlineDepthExceeded { limit } => {
                write!(f, "headline depth exceeds the configured limit of {limit}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Translate a normalized link type and path, or return `None` to keep them.
pub type LinkTranslation = fn(kind: &str, path: &str) -> Option<(String, String)>;

/// Buffer settings that aren't specified in the document itself.
#[derive(Debug)]
pub struct Config {
    pub entities: Vec<String>,
    pub builtin_entities: bool,
    /// Treat headings at or above this star count as inline tasks.
    /// Disabled by default. `Some(15)` matches Org with `org-inlinetask` loaded.
    pub inline_task_min_level: Option<usize>,
    /// Maximum number of headlines on a path from a root to a leaf (default 32).
    /// Roots count as one, regardless of star count. Skipped levels and inline
    /// tasks do not count. Zero allows only documents without headlines.
    ///
    /// The parser is recursive. Setting this too high can overflow the thread
    /// stack even when using [`Self::try_parse`].
    pub max_headline_depth: usize,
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
            inline_task_min_level: None,
            max_headline_depth: 32,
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
    /// # Panics
    /// Panics if inline tasks and odd-only levels are both enabled or the
    /// outline exceeds [`Self::max_headline_depth`]. Use [`Self::try_parse`]
    /// to handle these errors instead.
    #[track_caller]
    pub fn parse<'s>(&self, source: &'s str) -> Document<'s> {
        match self.try_parse(source) {
            Ok(document) => document,
            Err(err) => panic!("{err}"),
        }
    }

    /// # Errors
    /// Returns [`ParseError::InlineTasksWithOddLevels`] if inline tasks are
    /// enabled and the last `odd` or `oddeven` STARTUP option is `odd`, or
    /// [`ParseError::HeadlineDepthExceeded`] if the outline exceeds
    /// [`Self::max_headline_depth`].
    pub fn try_parse<'s>(&self, source: &'s str) -> Result<Document<'s>, ParseError> {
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
        if self.inline_task_min_level.is_some() && parser.odd_levels_only {
            return Err(ParseError::InlineTasksWithOddLevels);
        }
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
