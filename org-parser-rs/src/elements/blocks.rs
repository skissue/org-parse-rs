use super::{Kind, Match, delimited};
use crate::{Context, Numbering, Parser, Switches};
use std::borrow::Cow;

pub(super) struct Block<'s> {
    name: &'s str,
    arguments: &'s str,
    contents: &'s str,
    pub len: usize,
}

fn word(text: &str) -> (&str, &str) {
    let (name, tail) = text.split_at(text.find([' ', '\t']).unwrap_or(text.len()));
    (name, tail.trim_start_matches([' ', '\t']))
}

pub(super) fn named_block<'s>(text: &'s str, line: &'s str) -> Option<Block<'s>> {
    let (prefix, rest) = line.split_at_checked("#+begin_".len())?;
    if !prefix.eq_ignore_ascii_case("#+begin_") {
        return None;
    }
    let (name, arguments) = word(rest);
    if name.is_empty() {
        return None;
    }
    let closer = format!("#+end_{name}");
    let (contents, len) = delimited(text, |s| s.eq_ignore_ascii_case(&closer))?;
    Some(Block {
        name,
        arguments,
        contents,
        len,
    })
}

// The document settings pass runs before the outline has bounded each section.
pub(crate) fn literal_block_len(text: &str, line: &str) -> Option<usize> {
    let block = named_block(text, line)?;
    if !matches!(
        block.name.to_ascii_uppercase().as_str(),
        "EXAMPLE" | "SRC" | "COMMENT" | "EXPORT" | "VERSE"
    ) || block
        .contents
        .lines()
        .any(|s| s.starts_with('*') && s.trim_start_matches('*').starts_with(' '))
    {
        return None;
    }
    Some(block.len)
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
                switches: switches(arguments).0,
                value: unescape(contents),
            },
            "SRC" => {
                let (language, rest) = word(arguments);
                let (switches, parameters) = switches(rest);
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
        let (name, rest) = word(arguments);
        if name.is_empty() {
            return None;
        }
        let (contents, len) = delimited(text, |s| s.eq_ignore_ascii_case("#+end:"))?;
        Some((
            Kind::DynamicBlock {
                name,
                parameters: (!rest.is_empty()).then_some(rest),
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

fn switches(text: &str) -> (Switches<'_>, Option<&str>) {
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
                let digits = tail.trim_start_matches(' ');
                let count = digits.bytes().take_while(u8::is_ascii_digit).count();
                let mut offset = 0;
                if count > 0 {
                    offset = digits[..count]
                        .parse::<usize>()
                        .unwrap_or(usize::MAX)
                        .saturating_sub(1);
                    tail = &digits[count..];
                }
                numbering.get_or_insert(if flag == "-n" {
                    Numbering::New(offset)
                } else {
                    Numbering::Continued(offset)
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
    let (name, tail) = line.strip_prefix("\\begin{")?.split_once('}')?;
    if name.is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '*') {
        return None;
    }
    let closer = format!("\\end{{{name}}}");
    let len = if !name.contains('*') && tail.ends_with(&closer) {
        crate::first_line(text).len()
    } else {
        delimited(text, |s| s == closer)?.1
    };
    Some((Kind::LatexEnvironment(&text[..len]), len))
}
