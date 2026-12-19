use super::{Context, Kind, Match, Object, Parser, Scan};
use crate::syntax::{case_fold, is_space, is_word, radio_boundary};
use crate::{Link, LinkFormat};
use std::{borrow::Cow, fmt::Write};

// Protocols registered in a fresh Org buffer.
const PROTOCOLS: &[&str] = &[
    "bbdb",
    "bibtex",
    "docview",
    "doi",
    "elisp",
    "eww",
    "file",
    "file+emacs",
    "file+sys",
    "ftp",
    "gnus",
    "help",
    "http",
    "https",
    "id",
    "info",
    "irc",
    "mailto",
    "mhe",
    "news",
    "rmail",
    "shell",
    "shortdoc",
    "w3m",
];

fn protocol(text: &str) -> Option<(&str, &str)> {
    let len = text
        .bytes()
        .take("file+emacs".len())
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'+')
        .count();
    let (name, rest) = text.split_at(len);
    let path = rest.strip_prefix(':')?;
    PROTOCOLS
        .iter()
        .any(|s| s.eq_ignore_ascii_case(name))
        .then_some((name, path))
}

/// The address cannot contain an unescaped bracket. The description is
/// nonempty and ends at the first double close, even inside other markup.
fn bracket_parts<'s>(text: &'s str, scan: &mut Scan) -> Option<(&'s str, Option<&'s str>)> {
    if scan.no_bracket_close {
        return None;
    }
    let mut fallback = None;
    for (i, delimiter) in text.match_indices(['[', ']']) {
        let address = &text[..i];
        if address.is_empty() {
            return None;
        }
        let slashes = address.len() - address.trim_end_matches('\\').len();
        if slashes == 1 {
            continue;
        }
        let tail = &text[i + 1..];
        if delimiter == "]" {
            if tail.starts_with(']') {
                if slashes.is_multiple_of(2) {
                    return Some((address, None));
                }
                fallback = Some((address, None));
            } else if let Some(description) = tail.strip_prefix('[')
                && let Some(first) = description.chars().next()
            {
                let Some(end) = description[first.len_utf8()..].find("]]") else {
                    scan.no_bracket_close = true;
                    return fallback;
                };
                return Some((address, Some(&description[..first.len_utf8() + end])));
            }
        }
        // Three or more slashes can also be read as a literal run followed
        // by an escape. Prefer the escaped close for an odd run.
        if slashes < 3 {
            break;
        }
    }
    fallback
}

fn join_lines<'s>(mut text: &'s str, separator: &str) -> Cow<'s, str> {
    if !text.contains('\n') {
        return text.into();
    }
    let mut result = String::with_capacity(text.len());
    while let Some((line, next)) = text.split_once('\n') {
        result.push_str(line.trim_end_matches([' ', '\t']));
        result.push_str(separator);
        text = next.trim_start_matches([' ', '\t']);
    }
    result.push_str(text);
    result.into()
}

fn decode(address: &str) -> Cow<'_, str> {
    let raw = join_lines(address, " ");
    if !raw.contains(['[', ']']) && !raw.ends_with('\\') {
        return raw;
    }
    let mut result = String::with_capacity(raw.len());
    let mut start = 0;
    for (i, bracket) in raw.match_indices(['[', ']']).chain([(raw.len(), "")]) {
        let part = &raw[start..i];
        let literal = part.trim_end_matches('\\');
        let slashes = part.len() - literal.len();
        result.push_str(&part[..literal.len() + slashes / 2]);
        result.push_str(bracket);
        start = i + bracket.len();
    }
    result.into()
}

fn expand(template: &str, tag: Option<&str>) -> Option<String> {
    // Never evaluate Lisp supplied by the document. The pure identity
    // placeholder has the same substitution as a literal tag.
    if let Some((before, rest)) = template.split_once("%(")
        && let Some((function, after)) = rest.split_once(')')
        && !function.is_empty()
    {
        return match function {
            "identity" => Some(format!("{before}{}{after}", tag?)),
            _ => None,
        };
    }
    let tag = tag.unwrap_or_default();
    let find = |marker: &[u8]| {
        template
            .as_bytes()
            .windows(2)
            .position(|p| p.eq_ignore_ascii_case(marker))
    };
    if let Some(i) = find(b"%s") {
        return Some(format!("{}{tag}{}", &template[..i], &template[i + 2..]));
    }
    if let Some(i) = find(b"%h") {
        let mut result = template[..i].to_owned();
        for b in tag.bytes() {
            if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
                result.push(b as char);
            } else {
                write!(result, "%{b:02X}").unwrap();
            }
        }
        result.push_str(&template[i + 2..]);
        return Some(result);
    }
    Some(format!("{template}{tag}"))
}

fn file_path(path: &str) -> &str {
    if !path.starts_with("//") {
        return path;
    }
    let rest = path.trim_start_matches('/');
    let slashes = path.len() - rest.len();
    let mut drive = rest.chars();
    drive.next();
    if drive.as_str().starts_with(":/") {
        rest
    } else if slashes > 2 {
        &path[slashes - 1..]
    } else {
        path
    }
}

impl<'s> Link<'s> {
    fn from_address(raw: Cow<'s, str>, format: LinkFormat, contents: Vec<Object<'s>>) -> Self {
        // Keep subfields borrowed unless the address itself was rewritten.
        let part = |s: &str| match &raw {
            Cow::Borrowed(input) => Cow::Borrowed(&input[input.substr_range(s).unwrap()]),
            Cow::Owned(_) => Cow::Owned(s.to_owned()),
        };
        let explicit = protocol(&raw);
        let (mut kind, mut path) = if let Some((name, path)) = explicit {
            (part(name), path)
        } else if raw.starts_with(['/', '~']) || raw.starts_with("./") || raw.starts_with("../") {
            (Cow::Borrowed("file"), raw.as_ref())
        } else if raw.starts_with('(') && raw.ends_with(')') {
            (Cow::Borrowed("coderef"), &raw[1..raw.len() - 1])
        } else if let Some(id) = raw.strip_prefix('#') {
            (Cow::Borrowed("custom-id"), id)
        } else {
            (Cow::Borrowed("fuzzy"), raw.as_ref())
        };
        let mut application = None;
        let mut search_option = None;
        if kind
            .get(..4)
            .is_some_and(|s| s.eq_ignore_ascii_case("file"))
        {
            application = explicit
                .and_then(|(name, _)| name.split_once('+'))
                .map(|(_, app)| part(app));
            kind = Cow::Borrowed("file");
            if let Some((filename, option)) = path.split_once("::") {
                path = filename;
                search_option = Some(part(option));
            }
            path = file_path(path);
        }
        Link {
            format,
            kind,
            explicit_type: explicit.is_some(),
            path: part(path),
            raw,
            application,
            search_option,
            contents,
        }
    }
}

// Org treats any bracket pair, including mixed delimiters, as a single
// path unit. A link needs at least two units and may nest pairs only twice.
fn plain_path_len(path: &str) -> Option<usize> {
    let mut depth = 0;
    let mut first = true;
    let mut end = None;
    for (i, ch) in path.char_indices() {
        match ch {
            ' ' | '\t' | '\n' => break,
            '(' | '[' | '<' if depth == 2 => break,
            '(' | '[' | '<' => depth += 1,
            ')' | ']' | '>' if depth == 0 => break,
            ')' | ']' | '>' => depth -= 1,
            _ => {}
        }
        if depth != 0 {
            continue;
        }
        let can_end = if ch.is_ascii() {
            matches!(ch, ')' | ']' | '>' | '-' | '/')
                || !(ch.is_ascii_punctuation() || ch.is_ascii_whitespace())
        } else {
            is_word(ch)
        };
        if !first && can_end {
            end = Some(i + ch.len_utf8());
        }
        first = false;
    }
    end
}

// A run of spaces in the target stands for one or more whitespace
// characters in the link. The matched slice retains its original spelling.
fn radio_match<'s>(text: &'s str, target: &str) -> Option<&'s str> {
    let mut rest = text.chars();
    let mut words = target
        .split(' ')
        .filter(|s| !s.is_empty())
        .enumerate()
        .peekable();
    while let Some((i, word)) = words.next() {
        if i > 0 {
            let input = rest.as_str().strip_prefix(is_space)?;
            let extra = &input[..input.len() - input.trim_start_matches(is_space).len()];
            // Leave literal whitespace (e.g. a tab) for the next word.
            // Between two flexible gaps the earliest fit leaves most room.
            let literal = word.len() - word.trim_start_matches(is_space).len();
            let skip = if literal < word.len() {
                extra.len().checked_sub(literal)?
            } else if words.peek().is_some() {
                extra.find(word)?
            } else {
                extra.rfind(word)?
            };
            rest = input.get(skip..)?.chars();
        }
        for expected in word.chars() {
            let actual = rest.next()?;
            if expected != actual && case_fold(expected) != case_fold(actual) {
                return None;
            }
        }
    }
    let len = text.len() - rest.as_str().len();
    rest.next()
        .is_none_or(radio_boundary)
        .then_some(&text[..len])
}

impl<'s> Parser<'s, '_> {
    pub(crate) fn expand_link(&mut self, raw: &str) -> Option<String> {
        let (name, tag) = match raw.split_once(':') {
            Some((name, tag)) => (name, Some(tag.strip_prefix(':').unwrap_or(tag))),
            None => (raw, None),
        };
        let templates = self.abbreviations.get_mut(name)?;
        let template = *templates.last()?;
        let result = expand(template, tag);
        if result.is_none() {
            // Org removes every equal definition, without retrying this link.
            templates.retain(|&other| other != template);
        }
        result
    }

    pub(crate) fn resolve_link(&mut self, target: &mut Link<'s>) {
        if target.format == LinkFormat::Bracket {
            if let Some(raw) = self.expand_link(&target.raw) {
                *target = Link::from_address(
                    raw.into(),
                    target.format,
                    std::mem::take(&mut target.contents),
                );
            }
            // A leading ~ can itself be an abbreviation. Only consult the
            // account database for the final address, before translation.
            if let Some(home) = target.raw.strip_prefix('~') {
                let name = home.split('/').next().unwrap();
                if !name.is_empty() && !(self.config.home_user_exists)(name) {
                    target.kind = "fuzzy".into();
                    target.path = target.raw.clone();
                    target.search_option = None;
                }
            }
        }
        if let Some(translate) = self.config.link_translation
            && let Some((kind, path)) = translate(&target.kind, &target.path)
        {
            if target.kind == "radio" {
                target.raw = path.clone().into();
            }
            target.kind = kind.into();
            target.path = path.into();
            target.explicit_type = true;
        }
    }

    pub(super) fn next_radio(&self, text: &'s str, start: usize) -> Option<(usize, &'s str)> {
        if self.radio_targets.is_empty() {
            return None;
        }
        text[start..].char_indices().find_map(|(offset, ch)| {
            let at = start + offset;
            if !text[..at].chars().next_back().is_none_or(radio_boundary) {
                return None;
            }
            self.radio_at(&text[at..], ch).map(|path| (at, path))
        })
    }

    pub(super) fn radio_at(&self, text: &'s str, ch: char) -> Option<&'s str> {
        let targets = self.radio_targets.get(&case_fold(ch))?;
        targets.iter().find_map(|target| radio_match(text, target))
    }

    pub(super) fn radio_link(&self, path: &'s str) -> (Kind<'s>, usize) {
        let link = Link {
            format: LinkFormat::Plain,
            kind: "radio".into(),
            explicit_type: false,
            raw: path.into(),
            path: path.into(),
            application: None,
            search_option: None,
            contents: self.objects(path, Context::Link),
        };
        (Kind::Link(Box::new(link)), path.len())
    }

    pub(super) fn plain_link(&self, text: &'s str, opener: &str) -> Match<'s> {
        let (scheme, _) = protocol(opener)?;
        let start = scheme.len() + 1;
        let len = start + plain_path_len(&text[start..])?;
        let link = Link::from_address(text[..len].into(), LinkFormat::Plain, Vec::new());
        Some((Kind::Link(Box::new(link)), len))
    }

    pub(super) fn angle_link(&self, text: &'s str, scan: &mut Scan) -> Match<'s> {
        let span = self.span(text);
        if span.start < scan.resume_angles_at {
            return None;
        }
        let (_, mut path) = protocol(&text[1..])?;
        let len = loop {
            let Some(end) = path.find(['>', '\n']) else {
                scan.resume_angles_at = span.end;
                return None;
            };
            if path.as_bytes()[end] == b'>' {
                break text.len() - path.len() + end + 1;
            }
            path = path[end + 1..].trim_start_matches([' ', '\t']);
            if path.starts_with(['>', '\n']) {
                scan.resume_angles_at = self.span(path).start;
                return None;
            }
        };
        let raw = &text[1..len - 1];
        let mut link = Link::from_address(join_lines(raw, ""), LinkFormat::Angle, Vec::new());
        link.raw = raw.into();
        Some((Kind::Link(Box::new(link)), len))
    }

    pub(super) fn bracket_link(&self, text: &'s str, scan: &mut Scan) -> Match<'s> {
        let (address, description) = bracket_parts(&text[2..], scan)?;
        let len = address.len() + 4 + description.map_or(0, |s| s.len() + 2);
        let contents = description.map_or_else(Vec::new, |s| self.objects(s, Context::Link));
        let link = Link::from_address(decode(address), LinkFormat::Bracket, contents);
        Some((Kind::Link(Box::new(link)), len))
    }
}
