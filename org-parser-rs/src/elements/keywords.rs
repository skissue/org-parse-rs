use super::marked_line;
use crate::{Affiliated, AffiliatedKind as Kind, Context, Parser, first_line};

pub(crate) fn keyword(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start_matches([' ', '\t']).strip_prefix("#+")?;
    let colon = rest.split([' ', '\t']).next()?.rfind(':')?;
    (colon != 0).then(|| {
        (
            &rest[..colon],
            rest[colon + 1..].trim_matches([' ', '\t', '\n']),
        )
    })
}

fn dual_keyword(rest: &str) -> Option<(&str, &str, &str)> {
    let (key, rest) = rest.split_once('[')?;
    if !key.eq_ignore_ascii_case("CAPTION") && !key.eq_ignore_ascii_case("RESULTS") {
        return None;
    }
    let (extra, value) = rest.rsplit_once("]:")?;
    Some((key, extra, value))
}

pub(super) fn interrupts_paragraph(line: &str) -> bool {
    keyword(line).is_some()
        || line
            .trim_start_matches([' ', '\t'])
            .strip_prefix("#+")
            .and_then(dual_keyword)
            .is_some()
}

impl<'s> Parser<'s, '_> {
    pub(super) fn affiliated(&self, text: &'s str) -> (Vec<Affiliated<'s>>, &'s str) {
        let mut rest = text;
        let mut keywords = Vec::new();
        for line in text.split_inclusive('\n') {
            let Some(kind) = self.affiliation(line) else {
                break;
            };
            keywords.push(Affiliated {
                span: self.span(line),
                kind,
            });
            rest = &rest[line.len()..];
        }
        let target = first_line(rest);
        if keywords.is_empty()
            || target.trim().is_empty()
            || marked_line(target, '#').is_some()
            || self.task_level(target).is_some()
            || crate::time::clock(target.trim_matches([' ', '\t', '\n'])).is_some()
        {
            (Vec::new(), text)
        } else {
            (keywords, rest)
        }
    }

    pub(crate) fn affiliation(&self, line: &'s str) -> Option<Kind<'s>> {
        let rest = line.trim_start_matches([' ', '\t']).strip_prefix("#+")?;
        let (key, extra, tail) = if let Some((key, opt, value)) = dual_keyword(rest) {
            (key, Some(opt), value)
        } else {
            let (key, value) = rest.split_once(':')?;
            (key, None, value)
        };
        let value = tail.trim_matches([' ', '\t', '\n']);
        let caption = |s: &'s str| {
            if s.is_empty() {
                vec![]
            } else {
                self.objects(s, Context::Keyword)
            }
        };
        match key.to_ascii_uppercase().as_str() {
            "CAPTION" => Some(Kind::Caption {
                long: caption(value),
                short: extra.map(caption).unwrap_or_default(),
            }),
            "RESULTS" => Some(Kind::Results { hash: extra, value }),
            "NAME" | "LABEL" | "SOURCE" | "SRCNAME" | "TBLNAME" | "DATA" | "RESNAME" => {
                Some(Kind::Name(value))
            }
            "HEADER" | "HEADERS" => Some(Kind::Header(value)),
            "PLOT" => Some(Kind::Plot(value)),
            k if k.starts_with("ATTR_") && k.len() > 5 && !k.contains(char::is_whitespace) => {
                Some(Kind::Attribute {
                    backend: &key[5..],
                    value,
                })
            }
            _ => None,
        }
    }
}
