use super::{Kind, Position, blocks, delimited, drawer_bounds, keyword};
use crate::{Checkbox, Context, Count, Item, ListKind, Parser, first_line};

fn indent(line: &str) -> usize {
    let mut column = 0;
    for b in line.bytes() {
        match b {
            b' ' => column += 1,
            b'\t' => column += 8 - column % 8,
            _ => break,
        }
    }
    column
}

pub(super) fn bullet(line: &str) -> Option<&str> {
    let text = line.trim_start_matches([' ', '\t']);
    let rest = match text.as_bytes().first()? {
        b'-' | b'+' => &text[1..],
        b'*' if text.len() < line.len() => &text[1..],
        b'0'..=b'9' => text
            .trim_start_matches(|c: char| c.is_ascii_digit())
            .strip_prefix(['.', ')'])?,
        _ => return None,
    };
    if !rest.is_empty() && !rest.starts_with([' ', '\t', '\n']) {
        return None;
    }
    Some(&text[..text.len() - rest.trim_start_matches([' ', '\t']).len()])
}

fn counter(text: &str) -> Option<(Count<'_>, &str)> {
    let (value, after) = text.strip_prefix("[@")?.split_once(']')?;
    let value = match value.split_once(':') {
        Some((prefix, number)) if prefix.eq_ignore_ascii_case("start") => number,
        Some(_) => return None,
        None => value,
    };
    let number = match value.as_bytes() {
        [letter] if letter.is_ascii_alphabetic() => {
            Count::Small(u64::from(letter.to_ascii_uppercase() - b'A' + 1))
        }
        _ => {
            let (count, "") = Count::parse_prefix(value)? else {
                return None;
            };
            count
        }
    };
    Some((number, after.trim_start_matches([' ', '\t'])))
}

fn checkbox(text: &str) -> (Option<Checkbox>, &str) {
    let Some((mark, rest)) = text.split_at_checked(3) else {
        return (None, text);
    };
    if !rest.is_empty() && !rest.starts_with([' ', '\t']) {
        return (None, text);
    }
    let state = match mark {
        "[X]" => Some(Checkbox::On),
        "[ ]" => Some(Checkbox::Off),
        "[-]" => Some(Checkbox::Partial),
        "[x]" => None,
        _ => return (None, text),
    };
    (state, rest.trim_start_matches([' ', '\t']))
}

fn tag(text: &str) -> Option<(&str, &str)> {
    text.rmatch_indices("::").find_map(|(i, _)| {
        let tag = text[..i].strip_suffix([' ', '\t'])?;
        let tail = &text[i + 2..];
        (tail.is_empty() || tail.starts_with([' ', '\t']))
            .then(|| (tag, tail.trim_start_matches([' ', '\t'])))
    })
}

// A block or drawer can contain unindented lines and blank lines that would
// otherwise end the surrounding item. Skip it as a unit when finding bounds.
fn enclosed_len(text: &str, trimmed: &str) -> Option<usize> {
    if trimmed.starts_with(':') {
        return drawer_bounds(text, trimmed).map(|(_, _, len)| len);
    }
    if !trimmed.starts_with("#+") {
        return None;
    }
    if let Some(block) = blocks::named_block(text, trimmed) {
        return Some(block.len);
    }
    if keyword(trimmed)?.0.eq_ignore_ascii_case("BEGIN") {
        return delimited(text, |s| s.eq_ignore_ascii_case("#+end:")).map(|(_, len)| len);
    }
    None
}

impl<'s> Parser<'s, '_> {
    pub(super) fn plain_list(&self, text: &'s str, mut marker: &'s str) -> (Kind<'s>, usize) {
        let column = indent(text);
        let mut items = Vec::new();
        let mut start = 0;
        let mut end = first_line(text).len();
        let mut cursor = end;
        while cursor < text.len() {
            let rest = &text[cursor..];
            let line = first_line(rest);
            let trimmed = line.trim_matches([' ', '\t', '\n']);
            if trimmed.is_empty() {
                if cursor != end {
                    break;
                }
                cursor += line.len();
                continue;
            }
            if indent(line) > column {
                cursor += enclosed_len(rest, trimmed).unwrap_or(line.len());
                // An indented CR-only line can continue the list without
                // extending the item's contents.
                if trimmed.trim_matches([' ', '\t', '\r']).is_empty() {
                    continue;
                }
            } else if indent(line) == column
                && let Some(next) = bullet(line)
            {
                items.push(self.item(&text[start..cursor], marker, end - start));
                start = cursor;
                marker = next;
                cursor += line.len();
            } else {
                break;
            }
            end = cursor;
        }
        items.push(self.item(&text[start..end], marker, end - start));
        let kind = if items[0].bullet.as_bytes()[0].is_ascii_digit() {
            ListKind::Ordered
        } else if items[0].tag.is_empty() {
            ListKind::Unordered
        } else {
            ListKind::Descriptive
        };
        (Kind::PlainList { kind, items }, end)
    }

    fn item(&self, text: &'s str, marker: &'s str, end: usize) -> Item<'s> {
        let line = first_line(text).trim_end_matches('\n');
        let rest = &line.trim_start_matches([' ', '\t'])[marker.len()..];
        let (count, rest) = counter(rest).map_or((None, rest), |(n, s)| (Some(n), s));
        let (checkbox, mut rest) = checkbox(rest);
        let mut label = Vec::new();
        if !marker.as_bytes()[0].is_ascii_digit()
            && let Some((caption, tail)) = tag(rest)
        {
            label = self.objects(caption, Context::Title);
            rest = tail;
        }
        let mut body = self.body_at(&text[line.len() - rest.len()..end], Position::MidLine);
        let blank_start = if body.span.is_some() {
            end
        } else {
            body.pre_blank = 0;
            0
        };
        Item {
            span: self.span(text),
            post_blank: text[blank_start..].split_inclusive('\n').count(),
            bullet: marker,
            counter: count,
            checkbox,
            tag: label,
            body,
        }
    }
}
