use crate::{
    Body, Context, Element, ElementKind as Kind, NodeProperty, Parser, first_line, skip_blank,
    syntax::is_word,
    time::{Case, planning},
};

mod blocks;
mod keywords;
mod lists;
mod tables;

pub(crate) use keywords::keyword;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Position {
    Preamble,
    Heading,
    AfterPlanning,
    MidLine,
    Body,
}

type Match<'s> = Option<(Kind<'s>, usize)>;

impl<'s> Parser<'s, '_> {
    pub(crate) fn elements(&self, mut text: &'s str, mut position: Position) -> Vec<Element<'s>> {
        let mut elements = Vec::new();
        let mut pending = None;
        while !text.is_empty() {
            let (affiliated, body) = if position == Position::MidLine {
                (Vec::new(), text)
            } else {
                self.affiliated(text)
            };
            if !affiliated.is_empty() {
                position = Position::Body;
            }
            let (mut kind, len) = pending
                .take()
                .or_else(|| self.element_at(body, position))
                .unwrap_or_else(|| {
                    // Keep a successful lookahead: a nested element after a paragraph
                    // must be recognized under exactly the same bounds, only once.
                    let first = first_line(body);
                    let mut len = first.len();
                    while first != "\n" && len < body.len() {
                        let tail = &body[len..];
                        let line = first_line(tail);
                        if line.trim_matches([' ', '\t', '\n']).is_empty()
                            || keywords::interrupts_paragraph(line)
                        {
                            break;
                        }
                        pending = self.element_at(tail, Position::Body);
                        if pending.is_some() {
                            break;
                        }
                        len += line.len();
                    }
                    // A CR-only line doesn't interrupt a paragraph, but trailing
                    // whitespace lines lie outside its contents in Org.
                    let paragraph = &body[..len];
                    let last = paragraph.trim_end_matches([' ', '\t', '\r', '\n']).len();
                    let contents = &paragraph[..last + first_line(&paragraph[last..]).len()];
                    (
                        Kind::Paragraph(self.objects(contents, Context::Standard)),
                        len,
                    )
                });
            if let Kind::FootnoteDefinition { body, .. } = &mut kind
                && body.pre_blank > 0
            {
                body.pre_blank += affiliated.len();
            }
            // An out-of-item table formula extends the table span, not the item.
            let consumed = len.min(body.len());
            let after = skip_blank(&body[consumed..]);
            let mut span = self.span(&text[..text.len() - after.len()]);
            span.end += len - consumed;
            let blank_start = if matches!(kind, Kind::Paragraph(_)) && body.starts_with('\n') {
                0
            } else if matches!(kind, Kind::BabelCall { .. }) {
                first_line(body).len()
            } else {
                consumed
            };
            let post_blank = body[blank_start..body.len() - after.len()]
                .split_inclusive('\n')
                .count();
            position = match kind {
                Kind::Planning(_) => Position::AfterPlanning,
                Kind::Comment(_) if position == Position::Preamble => Position::Preamble,
                _ => Position::Body,
            };
            elements.push(Element {
                span,
                post_blank,
                affiliated,
                kind,
            });
            text = after;
        }
        elements
    }

    fn element_at(&self, text: &'s str, position: Position) -> Match<'s> {
        if position == Position::MidLine {
            return None;
        }
        let line = first_line(text);
        let trimmed = line.trim_matches([' ', '\t', '\n']);
        if let Some(level) = self.task_level(line) {
            return Some(self.inline_task(text, line, level));
        }
        if position == Position::Heading
            && let Some(plan) = planning(line, Case::Exact)
        {
            return Some((Kind::Planning(plan), line.len()));
        }
        if let Some(clock) = crate::time::clock(trimmed) {
            return Some((clock, line.len()));
        }
        if line.starts_with("%%(") {
            return Some((Kind::DiarySexp(trimmed), line.len()));
        }
        if line.starts_with('[')
            && let Some(definition) = self.footnote_definition(text, line)
        {
            return Some(definition);
        }
        if trimmed.starts_with("-----") && trimmed.bytes().all(|b| b == b'-') {
            return Some((Kind::HorizontalRule, line.len()));
        }
        if trimmed.starts_with(['|', '+'])
            && let Some(table) = self.table(text, trimmed)
        {
            return Some(table);
        }
        if let Some(bullet) = lists::bullet(line) {
            return Some(self.plain_list(text, bullet));
        }
        if trimmed.starts_with('\\') {
            return blocks::latex_environment(text, trimmed);
        }
        if let Some(block) = blocks::named_block(text, line) {
            return Some((self.block(&block), block.len));
        }
        if trimmed.starts_with("#+")
            && let Some(call) = crate::babel::call(text)
        {
            return Some(call);
        }
        if let Some((key, value)) = keyword(line) {
            if key.eq_ignore_ascii_case("BEGIN") {
                return self.dynamic_block(text, line);
            }
            return Some((
                Kind::Keyword {
                    key: key.to_uppercase(),
                    value,
                },
                line.len(),
            ));
        }
        if trimmed.starts_with(':') && marked_line(line, ':').is_none() {
            return self.drawer(text, trimmed, position);
        }
        let marker = trimmed.chars().next()?;
        if !matches!(marker, '#' | ':') || marked_line(line, marker).is_none() {
            return None;
        }
        let mut len = 0;
        let mut value = String::new();
        for line in text.split_inclusive('\n') {
            let Some(content) = marked_line(line, marker) else {
                break;
            };
            if len > 0 {
                value.push('\n');
            }
            value.push_str(content);
            len += line.len();
        }
        let kind = if marker == '#' {
            Kind::Comment(value)
        } else {
            Kind::FixedWidth(value)
        };
        Some((kind, len))
    }

    fn drawer(&self, text: &'s str, opener: &'s str, position: Position) -> Match<'s> {
        let (name, contents, len) = drawer_bounds(text, opener)?;
        if position != Position::Body
            && name.eq_ignore_ascii_case("PROPERTIES")
            && let Some(properties) = contents
                .split_inclusive('\n')
                .map(|line| self.property(line))
                .collect::<Option<Vec<_>>>()
        {
            return Some((Kind::PropertyDrawer(properties), len));
        }
        Some((
            Kind::Drawer {
                name,
                body: self.body_at(contents, Position::Body),
            },
            len,
        ))
    }

    fn property(&self, line: &'s str) -> Option<NodeProperty<'s>> {
        let content = line.trim_matches([' ', '\t', '\n']).strip_prefix(':')?;
        let end = content.find([' ', '\t']).unwrap_or(content.len());
        let key = content[..end].strip_suffix(':')?;
        if key.is_empty() {
            return None;
        }
        Some(NodeProperty {
            span: self.span(line),
            key,
            value: content[end..].trim_start_matches([' ', '\t']),
        })
    }

    fn body(&self, text: &'s str) -> Body<'s> {
        Body {
            span: (!text.is_empty()).then(|| self.span(text)),
            pre_blank: 0,
            elements: self.elements(text, Position::Body),
        }
    }

    pub(super) fn body_at(&self, text: &'s str, position: Position) -> Body<'s> {
        let contents = skip_blank(text);
        Body {
            span: (!contents.is_empty()).then(|| self.span(contents)),
            pre_blank: text[..text.len() - contents.len()]
                .split_inclusive('\n')
                .count(),
            elements: self.elements(
                contents,
                if contents.len() == text.len() {
                    position
                } else {
                    Position::Body
                },
            ),
        }
    }
}

fn drawer_bounds<'s>(text: &'s str, opener: &'s str) -> Option<(&'s str, &'s str, usize)> {
    let name = opener.strip_prefix(':')?.strip_suffix(':')?;
    if name.is_empty() || !name.chars().all(|c| is_word(c) || "_-".contains(c)) {
        return None;
    }
    let (contents, len) = delimited(text, |line| line.eq_ignore_ascii_case(":END:"))?;
    Some((name, contents, len))
}

fn marked_line(line: &str, marker: char) -> Option<&str> {
    let content = line
        .trim_start_matches([' ', '\t'])
        .trim_end_matches('\n')
        .strip_prefix(marker)?;
    if content.is_empty() {
        Some(content)
    } else {
        content.strip_prefix(' ')
    }
}

/// Return the interior and the total byte length, never searching past the parent.
fn delimited(text: &str, closes: impl Fn(&str) -> bool) -> Option<(&str, usize)> {
    let mut lines = text.split_inclusive('\n');
    let start = lines.next()?.len();
    let mut end = start;
    for line in lines {
        if closes(line.trim_matches([' ', '\t', '\n'])) {
            return Some((&text[start..end], end + line.len()));
        }
        end += line.len();
    }
    None
}
