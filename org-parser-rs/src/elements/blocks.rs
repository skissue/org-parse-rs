use super::{Kind, Match, delimited};
use crate::syntax::{is_space, joins_latin_word};
use crate::{Context, Count, Numbering, Parser, Switches};
use std::borrow::Cow;

pub(super) struct Block<'s> {
    name: &'s str,
    header: &'s str,
    contents: &'s str,
    pub len: usize,
}

fn split_name(text: &str) -> (&str, &str) {
    text.split_at(text.find(is_space).unwrap_or(text.len()))
}

pub(super) fn named_block<'s>(text: &'s str, line: &'s str) -> Option<Block<'s>> {
    let line = line.trim_start_matches([' ', '\t']);
    let (prefix, rest) = line.split_at_checked("#+begin_".len())?;
    if !prefix.eq_ignore_ascii_case("#+begin_") {
        return None;
    }
    let (name, header) = split_name(rest.trim_end_matches('\n'));
    if name.is_empty() {
        return None;
    }
    let closer = format!("#+end_{name}");
    let (contents, len) = delimited(text, |s| s.eq_ignore_ascii_case(&closer))?;
    Some(Block {
        name,
        header,
        contents,
        len,
    })
}

impl<'s> Parser<'s, '_> {
    pub(super) fn block(&self, block: &Block<'s>) -> Kind<'s> {
        let Block {
            name,
            header,
            contents,
            ..
        } = *block;
        let arguments = header
            .trim_end_matches([' ', '\t', '\r'])
            .trim_start_matches([' ', '\t']);
        match name.to_ascii_uppercase().as_str() {
            "CENTER" => Kind::CenterBlock(self.body(contents)),
            "QUOTE" => Kind::QuoteBlock(self.body(contents)),
            "VERSE" => Kind::VerseBlock(self.objects(contents, Context::Standard)),
            "COMMENT" => Kind::CommentBlock(contents),
            "EXPORT" => Kind::ExportBlock {
                backend: arguments
                    .split_ascii_whitespace()
                    .next()
                    .map(str::to_uppercase),
                value: unescape(contents),
            },
            "EXAMPLE" => Kind::ExampleBlock {
                // Org captures everything after the separating spaces, even an empty string.
                switches: switches(header.strip_prefix(' ').map(|s| s.trim_start_matches(' '))),
                value: unescape(contents),
            },
            "SRC" => {
                let (language, rest) = split_name(arguments);
                let (raw, parameters) = source_switches(rest.trim_start_matches([' ', '\t']));
                Kind::SrcBlock {
                    language: (!language.is_empty()).then_some(language),
                    switches: switches(raw),
                    parameters,
                    value: unescape(contents),
                }
            }
            _ => Kind::SpecialBlock {
                name,
                parameters: (!arguments.is_empty()).then_some(arguments),
                body: self.body(contents),
            },
        }
    }

    pub(super) fn dynamic_block(&self, text: &'s str, line: &'s str) -> Match<'s> {
        let arguments = line
            .split_once(':')?
            .1
            .trim_start_matches([' ', '\t'])
            .trim_end_matches('\n');
        let (name, rest) = split_name(arguments);
        if name.is_empty() {
            return None;
        }
        let (contents, len) = delimited(text, |s| {
            s.strip_suffix(':')
                .unwrap_or(s)
                .eq_ignore_ascii_case("#+end")
        })?;
        // Org requires both a separator and a nonempty capture, so an
        // all-blank argument leaves the final blank in the capture.
        let parameters = rest
            .strip_prefix([' ', '\t'])
            .filter(|s| !s.is_empty())
            .map(|s| {
                let args = s.trim_start_matches([' ', '\t']);
                if args.is_empty() {
                    &s[s.len() - 1..]
                } else {
                    args
                }
            });
        Some((
            Kind::DynamicBlock {
                name,
                parameters,
                body: self.body(contents),
            },
            len,
        ))
    }
}

fn unescape(text: &str) -> Cow<'_, str> {
    if !text.contains(',') {
        return Cow::Borrowed(text);
    }
    let mut output = String::new();
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start_matches([' ', '\t']);
        let literal = trimmed.trim_start_matches(',');
        if trimmed.starts_with(',') && (literal.starts_with('*') || literal.starts_with("#+")) {
            output.push_str(&line[..line.len() - trimmed.len()]);
            output.push_str(&trimmed[1..]);
        } else {
            output.push_str(line);
        }
    }
    Cow::Owned(output)
}

fn source_switches(text: &str) -> (Option<&str>, Option<&str>) {
    let mut rest = text;
    while let Some((flag, mut tail)) = rest.split_at_checked(2) {
        match flag {
            "-i" | "-k" | "-r" => {}
            "-n" | "+n" => {
                let digits = tail.trim_start_matches(' ');
                if digits.starts_with(|c: char| c.is_ascii_digit()) {
                    tail = digits.trim_start_matches(|c: char| c.is_ascii_digit());
                }
            }
            "-l" => {
                let Some((_, after)) = tail.strip_prefix(" \"").and_then(|s| s.split_once('"'))
                else {
                    break;
                };
                tail = after;
            }
            _ => break,
        }
        rest = tail.trim_start_matches(' ');
        if tail.len() == rest.len() {
            break;
        }
    }
    let raw = text[..text.len() - rest.len()].trim_end();
    (
        (!raw.is_empty()).then_some(raw),
        (!rest.is_empty()).then_some(rest),
    )
}

fn switches(raw: Option<&str>) -> Switches<'_> {
    let text = raw.unwrap_or_default();
    let mut numbering = None;
    let mut preserve_indent = false;
    let mut remove = false;
    let mut keep = false;
    let mut label_format = None;
    for (i, _) in text.match_indices(['-', '+']) {
        let Some((flag, tail)) = text[i..].split_at_checked(2) else {
            continue;
        };
        match flag {
            "-i" | "-I" if !tail.starts_with(joins_latin_word) => preserve_indent = true,
            "-k" | "-K" if !tail.starts_with(joins_latin_word) => keep = true,
            "-r" | "-R" if !tail.starts_with(joins_latin_word) => remove = true,
            "-n" | "+n" | "-N" | "+N" if numbering.is_none() => {
                // `-n 0x` matches the bare switch, but `-n0x` has no word boundary.
                let start = match Count::parse_prefix(tail.trim_start_matches(' ')) {
                    Some((count, after)) if !after.starts_with(joins_latin_word) => count,
                    _ if !tail.starts_with(joins_latin_word) => Count::Small(1),
                    _ => continue,
                };
                numbering = Some(if flag.starts_with('-') {
                    Numbering::New { start }
                } else {
                    Numbering::Continued { start }
                });
            }
            "-l" | "-L" if label_format.is_none() => {
                label_format = tail
                    .strip_prefix(' ')
                    .and_then(|s| s.trim_start_matches(' ').strip_prefix('"'))
                    .and_then(|s| s.split_once('"'))
                    .map(|(label, _)| label)
                    .filter(|label| !label.is_empty());
            }
            _ => {}
        }
    }
    let retain_labels = !remove || (numbering.is_some() && keep);
    Switches {
        raw,
        numbering,
        preserve_indent,
        retain_labels,
        use_labels: retain_labels && !keep,
        label_format,
    }
}

pub(super) fn latex_environment<'s>(text: &'s str, line: &str) -> Match<'s> {
    let (prefix, rest) = line.split_at_checked("\\begin{".len())?;
    if !prefix.eq_ignore_ascii_case("\\begin{") {
        return None;
    }
    let (name, _) = rest.split_once('}')?;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'*') {
        return None;
    }
    let closer = format!("\\end{{{name}}}");
    let mut len = 0;
    for line in text.split_inclusive('\n') {
        len += line.len();
        let line = line.trim_end_matches([' ', '\t', '\n']);
        if line
            .get(line.len().saturating_sub(closer.len())..)
            .is_some_and(|s| s.eq_ignore_ascii_case(&closer))
        {
            return Some((Kind::LatexEnvironment(&text[..len]), len));
        }
    }
    None
}
