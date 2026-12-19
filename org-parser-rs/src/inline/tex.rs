use super::{Kind, Match};
use crate::Config;
use std::{collections::HashSet, sync::LazyLock};

static ENTITIES: LazyLock<HashSet<&str>> = LazyLock::new(|| {
    include_str!("entities.txt")
        .split_ascii_whitespace()
        .collect()
});

pub(super) fn backslash<'s>(text: &'s str, config: &Config) -> Match<'s> {
    let rest = &text[1..];
    if rest.starts_with(['(', '[']) {
        let close = if rest.starts_with('(') { "\\)" } else { "\\]" };
        let end = rest.find(close)? + 3;
        return Some((Kind::LatexFragment(&text[..end]), end));
    }
    if let Some(spaces) = rest.strip_prefix('_') {
        let n = spaces.len() - spaces.trim_start_matches(' ').len();
        if config.builtin_entities && (1..=20).contains(&n) {
            return Some((
                Kind::Entity {
                    name: &rest[..=n],
                    braces: false,
                },
                n + 2,
            ));
        }
        return None;
    }
    let letters = rest.bytes().take_while(u8::is_ascii_alphabetic).count();
    if letters == 0 {
        return None;
    }
    let name = [
        "sup1", "sup2", "sup3", "frac12", "frac14", "frac34", "there4",
    ]
    .into_iter()
    .find(|n| rest.starts_with(n))
    .map_or(&rest[..letters], |n| &rest[..n.len()]);
    let tail = &rest[name.len()..];
    if !tail.starts_with(char::is_alphabetic)
        && (config.entities.iter().any(|s| s == name)
            || config.builtin_entities && ENTITIES.contains(name))
    {
        let braces = tail.starts_with("{}");
        return Some((
            Kind::Entity { name, braces },
            1 + name.len() + if braces { 2 } else { 0 },
        ));
    }
    // An unknown control word is a TeX macro, including simple adjacent arguments.
    let mut tail = &rest[letters..];
    tail = tail.strip_prefix('*').unwrap_or(tail);
    while tail.starts_with(['[', '{']) {
        let square = tail.starts_with('[');
        let Some(i) = tail[1..].find(|c| "{}\n".contains(c) || square && "[]".contains(c)) else {
            break;
        };
        if tail.as_bytes()[i + 1] != if square { b']' } else { b'}' } {
            break;
        }
        tail = &tail[i + 2..];
    }
    let end = text.len() - tail.len();
    Some((Kind::LatexFragment(&text[..end]), end))
}

pub(super) fn dollar(text: &str, prev: Option<char>) -> Match<'_> {
    let end = if let Some(rest) = text.strip_prefix("$$") {
        rest.find("$$")? + 4
    } else {
        let (body, tail) = text[1..].split_once('$')?;
        if prev == Some('$')
            || body.starts_with([' ', '\t', '\n', ',', '.', ';'])
            || body.ends_with([' ', '\t', '\n', ',', '.'])
            || tail
                .starts_with(|c: char| !c.is_whitespace() && !"!\"#'(),.:;<>?@[]^`{}".contains(c))
        {
            return None;
        }
        body.len() + 2
    };
    Some((Kind::LatexFragment(&text[..end]), end))
}
