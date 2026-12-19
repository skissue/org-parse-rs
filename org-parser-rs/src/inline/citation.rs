use super::{Context::CitationAffix, Kind, Match, Object, Parser, square_group};
use crate::syntax::is_word;
use std::ops::Range;

fn next_key(text: &str) -> Option<Range<usize>> {
    text.match_indices('@').find_map(|(at, _)| {
        let tail = text[at + 1..]
            .trim_start_matches(|c| is_word(c) || "-.:?!`/*@+|(){}<>&_^#~".contains(c));
        let end = text.len() - tail.len();
        (end > at + 1).then_some(at..end)
    })
}

impl<'s> Parser<'s, '_> {
    pub(super) fn citation(&self, text: &'s str) -> Match<'s> {
        if !text.get(..5)?.eq_ignore_ascii_case("[cite") {
            return None;
        }
        let group = square_group(text)?;
        let (style, body) = group[5..group.len() - 1].split_once(':')?;
        let style = if style.is_empty() {
            None
        } else {
            let style = style.strip_prefix('/')?;
            if style.is_empty()
                || !style
                    .chars()
                    .all(|c| c.is_alphanumeric() || "/_-".contains(c))
            {
                return None;
            }
            Some(style)
        };
        let body = body
            .trim_start_matches([' ', '\t', '\n'])
            .trim_end_matches([' ', '\t', '\n', '\r']);
        let first = next_key(body)?;
        // Only semicolons outside the first and last keys can separate
        // common affixes. A separator belongs to the preceding reference.
        let start = body[..first.start].rfind(';').map_or(0, |i| i + 1);
        let end = body
            .rfind(';')
            .filter(|&i| i >= first.end && next_key(&body[i + 1..]).is_none())
            .map_or(body.len(), |i| i + 1);
        let prefix = self.objects(&body[..start.saturating_sub(1)], CitationAffix);
        let suffix = self.objects(&body[end..], CitationAffix);
        let mut rest = &body[start..end];
        let mut contents = Vec::new();
        while let Some(key) = next_key(rest) {
            let (suffix_end, len) = match rest[key.end..].find(';') {
                Some(i) => (key.end + i, key.end + i + 1),
                None => (rest.len(), rest.len()),
            };
            contents.push(Object {
                span: self.span(&rest[..len]),
                post_blank: 0,
                kind: Kind::CitationReference {
                    key: &rest[key.start + 1..key.end],
                    prefix: self.objects(&rest[..key.start], CitationAffix),
                    suffix: self.objects(&rest[key.end..suffix_end], CitationAffix),
                },
            });
            rest = &rest[len..];
        }
        if !rest.is_empty() {
            contents.push(self.plain_text(rest));
        }
        Some((
            Kind::Citation {
                style,
                prefix,
                contents,
                suffix,
            },
            group.len(),
        ))
    }
}
