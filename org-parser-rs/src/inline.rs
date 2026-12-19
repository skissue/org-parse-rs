use crate::syntax::{is_alnum, is_space, joins_latin_word};
use crate::{Object, ObjectKind as Kind, Parser};

mod citation;
mod link;
mod tex;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Context {
    Standard,
    Title,
    TableCell,
    Keyword,
    CitationAffix,
    Link,
    RadioTarget,
}

/// A successful match gives the object and its byte length before post-blank.
type Match<'s> = Option<(Kind<'s>, usize)>;

/// Failed searches can rule out later openers within the same inline region.
#[derive(Default)]
struct Scan {
    no_bracket_close: bool,
    no_diary_close: bool,
    resume_angles_at: usize,
    last_date_close: Option<usize>,
}

impl<'s> Parser<'s, '_> {
    pub(crate) fn objects(&self, text: &'s str, context: Context) -> Vec<Object<'s>> {
        let mut objects = Vec::new();
        let mut start = 0;
        let mut scan = Scan::default();
        let mut radio = match context {
            Context::Standard | Context::Title | Context::TableCell | Context::Keyword => {
                self.next_radio(text, 0)
            }
            Context::Link | Context::RadioTarget | Context::CitationAffix => None,
        };
        for (i, ch) in text.char_indices() {
            if ch == '\n' {
                scan.last_date_close = None;
            }
            if matches!(ch, '>' | '\n') {
                scan.no_diary_close = false;
            }
            if i < start {
                continue;
            }
            let rest = &text[i..];
            let prev = text[..i].chars().next_back();
            let next = radio.map(|(at, path)| (at - i, path));
            let Some((kind, len)) = self.object_at(rest, prev, ch, context, next, &mut scan) else {
                continue;
            };
            if i > start {
                objects.push(self.plain_text(&text[start..i]));
            }
            let tail = &rest[len..];
            let post_blank = if matches!(kind, Kind::LineBreak) {
                0
            } else {
                tail.len() - tail.trim_start_matches([' ', '\t']).len()
            };
            start = i + len + post_blank;
            if radio.is_some_and(|(at, _)| at < start) {
                radio = self.next_radio(text, start);
            }
            objects.push(Object {
                span: self.span(&text[i..start]),
                post_blank,
                kind,
            });
        }
        if start < text.len() || (objects.is_empty() && context == Context::Title) {
            objects.push(self.plain_text(&text[start..]));
        }
        objects
    }

    fn plain_text(&self, text: &'s str) -> Object<'s> {
        Object {
            span: self.span(text),
            post_blank: 0,
            kind: Kind::Text(text),
        }
    }

    fn object_at(
        &self,
        rest: &'s str,
        prev: Option<char>,
        ch: char,
        context: Context,
        radio: Option<(usize, &'s str)>,
        scan: &mut Scan,
    ) -> Match<'s> {
        if ch == '$'
            && let Some(fragment) = tex::dollar(rest, prev)
        {
            return Some(fragment);
        }
        // An opener can look one character into a radio match. Once it
        // fits, its body can extend through the match, e.g. *word*.
        let opener = match radio {
            Some((0, path)) => return Some(self.radio_link(path)),
            Some((offset, path)) => &rest[..offset + path.chars().next().unwrap().len_utf8()],
            None => rest,
        };
        match ch {
            '*' | '/' | '+' | '~' | '=' => self.emphasis(rest, prev, ch),
            '_' => self
                .emphasis(rest, prev, ch)
                .or_else(|| self.script(rest, prev)),
            // Only '_' can also reach the script parser via the emphasis lexer.
            '^' if !rest.starts_with("^\\") => self.script(rest, prev),
            '\\' if opener == "\\_" => None,
            '\\' if rest.starts_with("\\\\")
                && matches!(context, Context::Standard | Context::Keyword)
                && prev != Some('\\') =>
            {
                let line = rest.split_inclusive('\n').next()?;
                line[2..]
                    .trim_matches([' ', '\t', '\n'])
                    .is_empty()
                    .then_some((Kind::LineBreak, line.len()))
            }
            '\\' => tex::backslash(rest, self.config),
            _ if context == Context::RadioTarget => None,
            'a'..='z' | 'A'..='Z' if !prev.is_some_and(joins_latin_word) => {
                if context != Context::TableCell
                    && let Some(call) = crate::babel::inline(rest)
                {
                    return Some(call);
                }
                if matches!(context, Context::Link | Context::CitationAffix) {
                    return None;
                }
                self.plain_link(rest, opener)
            }
            '{' if opener.starts_with("{{{") => macro_call(rest),
            '@' => export_snippet(rest),
            '[' if context == Context::Link => statistics_cookie(rest),
            _ if context == Context::Link => None,
            '[' if context != Context::CitationAffix && rest.starts_with("[[") => {
                self.bracket_link(rest, scan)
            }
            '<' if rest.starts_with("<<") => {
                if let Some(text) = rest.strip_prefix("<<<") {
                    let value = target_value(text, ">>>")?;
                    let contents = self.objects(value, Context::RadioTarget);
                    Some((Kind::RadioTarget { value, contents }, value.len() + 6))
                } else {
                    let value = target_value(&rest[2..], ">>")?;
                    Some((Kind::Target(value), value.len() + 4))
                }
            }
            '[' if context != Context::CitationAffix
                && opener.starts_with("[c")
                && opener.len() >= "[cite:".len() =>
            {
                self.citation(rest)
            }
            '[' if !matches!(context, Context::Keyword | Context::CitationAffix)
                && opener.starts_with("[f")
                && opener.len() >= "[fn:".len() =>
            {
                self.footnote_reference(rest)
            }
            '<' if opener == "<%" => None,
            '[' | '<' => {
                let diary = rest.starts_with("<%%(");
                if (diary && !scan.no_diary_close)
                    || (rest.as_bytes().get(1).is_some_and(u8::is_ascii_digit)
                        && self.has_date_close(rest, scan))
                {
                    if let Some(ts) = crate::time::timestamp(rest) {
                        let len = ts.raw.len();
                        return Some((Kind::Timestamp(Box::new(ts)), len));
                    }
                    // Later diary openers need a ')' before the same '>'.
                    if diary {
                        scan.no_diary_close = true;
                    }
                }
                if ch == '[' && context != Context::TableCell {
                    if rest.starts_with("[%") || rest.starts_with("[/") {
                        statistics_cookie(opener)
                    } else {
                        statistics_cookie(rest)
                    }
                } else if ch == '<' && context != Context::CitationAffix && opener.len() > 2 {
                    self.angle_link(rest, scan)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    fn has_date_close(&self, text: &str, scan: &mut Scan) -> bool {
        let start = self.span(text).start;
        let last = scan
            .last_date_close
            .get_or_insert_with(|| start + crate::first_line(text).rfind(['>', ']']).unwrap_or(0));
        start < *last
    }

    fn emphasis(&self, text: &'s str, prev: Option<char>, marker: char) -> Match<'s> {
        if prev.is_some_and(|c| !is_space(c) && !"-('\"{".contains(c))
            || text[1..].starts_with(is_space)
        {
            return None;
        }
        let inner = &text[1..];
        let end = inner.match_indices(marker).find_map(|(i, _)| {
            let before = &inner[..i];
            let after = &inner[i + 1..];
            let boundary = after.is_empty()
                || after.starts_with(|c| is_space(c) || "-.,;:!?'\")}\\[".contains(c));
            (boundary && !before.is_empty() && !before.ends_with(is_space)).then_some(i)
        })?;
        let mut value = &inner[..end];
        let wrap = match marker {
            '*' => Kind::Bold,
            '/' => Kind::Italic,
            '+' => Kind::StrikeThrough,
            '_' => Kind::Underline,
            '=' => return Some((Kind::Verbatim(value), end + 2)),
            '~' => return Some((Kind::Code(value), end + 2)),
            _ => unreachable!(),
        };
        // The outermost match already ruled out earlier closers. Peel runs
        // such as ___word___ without searching or recursing for each pair.
        let mut depth = 0;
        while let Some(body) = value
            .strip_prefix(marker)
            .and_then(|s| s.strip_suffix(marker))
            && !body.is_empty()
            && !body.starts_with(is_space)
            && !body.ends_with(is_space)
            && self.radio_at(value, marker).is_none()
        {
            value = body;
            depth += 1;
        }
        let mut contents = self.objects(value, Context::Standard);
        for i in (0..depth).rev() {
            contents = vec![Object {
                span: self.span(&inner[i..end - i]),
                post_blank: 0,
                kind: wrap(contents),
            }];
        }
        Some((wrap(contents), end + 2))
    }

    fn script(&self, text: &'s str, prev: Option<char>) -> Match<'s> {
        if is_space(prev?) {
            return None;
        }
        let rest = &text[1..];
        let (body, len) = match rest.as_bytes().first()? {
            b'{' => {
                let group = balanced(rest, '{', '}')?;
                (&group[1..group.len() - 1], group.len())
            }
            b'(' => {
                let group = balanced(rest, '(', ')')?;
                (group, group.len())
            }
            b'*' => (&rest[..1], 1),
            _ => {
                let unsigned = rest.strip_prefix(['+', '-']).unwrap_or(rest);
                let tail = unsigned.trim_start_matches(|c| is_alnum(c) || ".,\\".contains(c));
                let body = rest[..rest.len() - tail.len()].trim_end_matches(['.', ',', '\\']);
                if !body.ends_with(is_alnum) {
                    return None;
                }
                (body, body.len())
            }
        };
        let children = self.objects(body, Context::Standard);
        let kind = if text.starts_with('_') {
            Kind::Subscript(children)
        } else {
            Kind::Superscript(children)
        };
        Some((kind, 1 + len))
    }
}

/// The square-bracket syntax used by notes and citations treats only
/// brackets as special, including those preceded by a backslash.
pub(crate) fn square_group(text: &str) -> Option<&str> {
    let mut depth = 1;
    for (i, bracket) in text[1..].match_indices(['[', ']']) {
        if bracket == "[" {
            depth += 1;
        } else {
            depth -= 1;
            if depth == 0 {
                return Some(&text[..i + 2]);
            }
        }
    }
    None
}

/// Take one balanced group including its delimiters. Escaped delimiters are literal.
pub(crate) fn balanced(text: &str, open: char, close: char) -> Option<&str> {
    let rest = text.strip_prefix(open)?;
    let mut depth = 1;
    let mut chars = rest.char_indices();
    while let Some((i, ch)) = chars.next() {
        if ch == '\\' {
            chars.next();
        } else if ch == open {
            depth += 1;
        } else if ch == close {
            depth -= 1;
            if depth == 0 {
                return Some(&text[..open.len_utf8() + i + close.len_utf8()]);
            }
        }
    }
    None
}

pub(crate) fn target_value<'s>(text: &'s str, closing: &str) -> Option<&'s str> {
    let (value, tail) = text.split_at(text.find(['<', '>', '\n', '\r'])?);
    (!value.is_empty() && value.trim_matches([' ', '\t']) == value && tail.starts_with(closing))
        .then_some(value)
}

fn statistics_cookie(text: &str) -> Match<'_> {
    let digit = |c: char| c.is_ascii_digit();
    let rest = text[1..].trim_start_matches(digit);
    let tail = if let Some(second) = rest.strip_prefix('/') {
        second.trim_start_matches(digit)
    } else {
        rest.strip_prefix('%')?
    };
    let len = text.len() - tail.strip_prefix(']')?.len();
    Some((Kind::StatisticsCookie(&text[..len]), len))
}

fn export_snippet(text: &str) -> Match<'_> {
    let rest = text.strip_prefix("@@")?;
    let len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'-')
        .count();
    if len == 0 {
        return None;
    }
    let backend = &rest[..len];
    let body = rest[len..].strip_prefix(':')?;
    let (value, tail) = body.split_once("@@")?;
    Some((
        Kind::ExportSnippet { backend, value },
        text.len() - tail.len(),
    ))
}

fn macro_call(text: &str) -> Match<'_> {
    let rest = text.strip_prefix("{{{")?;
    if !rest.as_bytes().first()?.is_ascii_alphabetic() {
        return None;
    }
    let len = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        .count();
    let (name, rest) = rest.split_at(len);
    let (args, tail) = if let Some(args) = rest.strip_prefix('(') {
        let (args, tail) = args.split_once(")}}}")?;
        (macro_arguments(args), tail)
    } else {
        (vec![], rest.strip_prefix("}}}")?)
    };
    Some((Kind::Macro { name, args }, text.len() - tail.len()))
}

fn macro_arguments(mut rest: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut arg = String::new();
    while let Some((part, tail)) = rest.split_once(',') {
        let literal = part.trim_end_matches('\\');
        let slashes = part.len() - literal.len();
        arg.push_str(&part[..literal.len() + slashes / 2]);
        if slashes % 2 == 1 {
            arg.push(',');
        } else {
            args.push(std::mem::take(&mut arg));
        }
        rest = tail;
    }
    arg.push_str(rest);
    args.push(arg);
    args
}
