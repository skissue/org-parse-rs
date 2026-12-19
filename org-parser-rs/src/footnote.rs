use crate::{Context, ElementKind, ObjectKind, Parser, elements::Position, inline::square_group};

fn label(rest: &str) -> (&str, &str) {
    let tail = rest.trim_start_matches(|c: char| c.is_alphanumeric() || matches!(c, '-' | '_'));
    (&rest[..rest.len() - tail.len()], tail)
}

fn marker(line: &str) -> Option<(&str, &str)> {
    let (prefix, rest) = line.split_at_checked(4)?;
    if !prefix.eq_ignore_ascii_case("[fn:") {
        return None;
    }
    let (label, tail) = label(rest);
    if label.is_empty() {
        return None;
    }
    Some((
        label,
        tail.strip_prefix(']')?
            .trim_start_matches([' ', '\t', '\r']),
    ))
}

impl<'s> Parser<'s, '_> {
    pub(super) fn footnote_definition(
        &self,
        text: &'s str,
        line: &'s str,
    ) -> Option<(ElementKind<'s>, usize)> {
        let (label, tail) = marker(line)?;
        let start = line.len() - tail.len();
        let mut end = line.len();
        let mut cursor = end;
        let mut before_keywords = None;
        for next in text[end..].split_inclusive('\n') {
            if marker(next).is_some() {
                end = before_keywords.unwrap_or(end);
                break;
            }
            if self.task_level(next).is_some() {
                break;
            }
            if self.affiliation(next).is_some() {
                before_keywords.get_or_insert(end);
            } else {
                before_keywords = None;
            }
            if next.trim_matches([' ', '\t', '\n']).is_empty() {
                if end != cursor {
                    break;
                }
            } else {
                end = cursor + next.len();
            }
            cursor += next.len();
        }
        let mut body = self.body_at(&text[start..end], Position::MidLine);
        if body.span.is_none() {
            body.pre_blank = 0;
        }
        Some((ElementKind::FootnoteDefinition { label, body }, end))
    }

    pub(super) fn footnote_reference(&self, text: &'s str) -> Option<(ObjectKind<'s>, usize)> {
        let (label, tail) = label(&text[4..]);
        let label = (!label.is_empty()).then_some(label);
        let (definition, len) = if tail.starts_with(':') {
            let group = square_group(text)?;
            let body = &group[text.len() - tail.len() + 1..group.len() - 1];
            let objects = if body.is_empty() {
                Vec::new()
            } else {
                self.objects(body, Context::Standard)
            };
            (Some(objects), group.len())
        } else if label.is_some() && tail.starts_with(']') {
            (None, text.len() - tail.len() + 1)
        } else {
            return None;
        };
        Some((ObjectKind::FootnoteReference { label, definition }, len))
    }
}
