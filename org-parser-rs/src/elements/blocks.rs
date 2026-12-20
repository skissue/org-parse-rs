use super::{Kind, Match, delimited};
use crate::syntax::{is_space, joins_latin_word};
use crate::{Context, Count, Numbering, Parser, Switches};
use std::borrow::Cow;

pub(super) struct Block<'s> {
    name: &'s str,
    arguments: &'s str,
    contents: &'s str,
    pub len: usize,
}

fn split_name(text: &str) -> (&str, &str) {
    text.split_at(text.find(is_space).unwrap_or(text.len()))
}

pub(super) fn named_block<'s>(text: &'s str, line: &'s str) -> Option<Block<'s>> {
    let (prefix, rest) = line.split_at_checked("#+begin_".len())?;
    if !prefix.eq_ignore_ascii_case("#+begin_") {
        return None;
    }
    let (name, arguments) = split_name(rest.trim_end_matches([' ', '\t', '\r']));
    if name.is_empty() {
        return None;
    }
    let closer = format!("#+end_{name}");
    let (contents, len) = delimited(text, |s| s.eq_ignore_ascii_case(&closer))?;
    Some(Block {
        name,
        arguments: arguments.trim_start_matches([' ', '\t']),
        contents,
        len,
    })
}

impl<'s> Parser<'s, '_> {
    pub(super) fn block(&self, block: &Block<'s>) -> Kind<'s> {
        let Block {
            name,
            arguments,
            contents,
            ..
        } = *block;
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
                switches: switches(arguments, true).0,
                value: unescape(contents),
            },
            "SRC" => {
                let (language, rest) = split_name(arguments);
                let (switches, parameters) = switches(rest.trim_start_matches([' ', '\t']), false);
                Kind::SrcBlock {
                    language: (!language.is_empty()).then_some(language),
                    switches,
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

    pub(super) fn dynamic_block(&self, text: &'s str, arguments: &'s str) -> Match<'s> {
        let (name, rest) = split_name(arguments);
        if name.is_empty() {
            return None;
        }
        let (contents, len) = delimited(text, |s| s.eq_ignore_ascii_case("#+end:"))?;
        Some((
            Kind::DynamicBlock {
                name,
                parameters: rest
                    .strip_prefix([' ', '\t'])
                    .map(|s| s.trim_start_matches([' ', '\t'])),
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

fn switches(text: &str, example: bool) -> (Switches<'_>, Option<&str>) {
    let mut rest = text;
    let mut numbering = None;
    let mut preserve_indent = false;
    let mut remove = false;
    let mut keep = false;
    let mut label_format = None;
    while let Some((flag, mut tail)) = rest.split_at_checked(2) {
        match flag {
            "-i" => preserve_indent = true,
            "-k" => keep = true,
            "-r" => remove = true,
            "-n" | "+n" => {
                let mut start = Count::Small(1);
                if let Some((count, after)) = Count::parse_prefix(tail.trim_start_matches(' ')) {
                    // Source blocks split off parameters first. In examples, `-n 0x`
                    // matches the bare switch, but `-n0x` has no word boundary.
                    if !example || !after.starts_with(joins_latin_word) {
                        start = count;
                    } else if !tail.starts_with(' ') {
                        break;
                    }
                    tail = after;
                }
                numbering.get_or_insert(if flag == "-n" {
                    Numbering::New { start }
                } else {
                    Numbering::Continued { start }
                });
            }
            "-l" => {
                let Some((label, after)) = tail.strip_prefix(" \"").and_then(|s| s.split_once('"'))
                else {
                    break;
                };
                label_format = Some(label);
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
    let retain_labels = !remove || (numbering.is_some() && keep);
    (
        Switches {
            raw: (!raw.is_empty()).then_some(raw),
            numbering,
            preserve_indent,
            retain_labels,
            use_labels: retain_labels && !keep,
            label_format,
        },
        (!rest.is_empty()).then_some(rest),
    )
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
