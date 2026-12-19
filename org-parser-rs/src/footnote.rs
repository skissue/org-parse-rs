use crate::{
    Context, ElementKind, ObjectKind, Parser, elements::Position, first_line, inline::square_group,
    syntax::is_word,
};

fn label(text: &str) -> Option<(&str, &str)> {
    let (prefix, rest) = text.split_at_checked(4)?;
    if !prefix.eq_ignore_ascii_case("[fn:") {
        return None;
    }
    let tail = rest.trim_start_matches(|c| is_word(c) || matches!(c, '-' | '_'));
    Some((&rest[..rest.len() - tail.len()], tail))
}

fn marker(line: &str) -> Option<(&str, &str)> {
    let (label, tail) = label(line)?;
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
        let mut previous_blank = false;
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
            let blank = next.trim_start_matches([' ', '\t']) == "\n";
            if blank && previous_blank {
                break;
            }
            previous_blank = blank;
            end += next.len();
        }
        // Interior CRLF lines don't separate definitions, but trailing ones
        // count as post-blank. Keep the final line ending with the body.
        let last = text[..end].trim_end_matches([' ', '\t', '\r', '\n']).len();
        let end = last + first_line(&text[last..end]).len();
        let mut body = self.body_at(&text[start..end], Position::MidLine);
        if body.span.is_none() {
            body.pre_blank = 0;
        }
        Some((ElementKind::FootnoteDefinition { label, body }, end))
    }

    pub(super) fn footnote_reference(&self, text: &'s str) -> Option<(ObjectKind<'s>, usize)> {
        let (label, tail) = label(text)?;
        let label = (!label.is_empty()).then_some(label);
        let (definition, len) = if tail.starts_with(':') {
            let group = square_group(text)?;
            let body = &group[text.len() - tail.len() + 1..group.len() - 1];
            (Some(self.objects(body, Context::Standard)), group.len())
        } else if label.is_some() && tail.starts_with(']') {
            (None, text.len() - tail.len() + 1)
        } else {
            return None;
        };
        Some((ObjectKind::FootnoteReference { label, definition }, len))
    }
}
