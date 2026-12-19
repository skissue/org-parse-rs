use super::marked_line;
use crate::{Affiliated, AffiliatedKind as Kind, Context, Parser, first_line};

pub(super) fn keyword(line: &str) -> Option<(&str, &str)> {
    let rest = line.trim_start_matches([' ', '\t']).strip_prefix("#+")?;
    let (key, value) = rest.split_once(':')?;
    if key.is_empty() || key.contains([' ', '\t']) {
        return None;
    }
    Some((key, value.trim_matches([' ', '\t', '\n'])))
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
        if target.trim().is_empty() || marked_line(target, '#').is_some() {
            (Vec::new(), text)
        } else {
            (keywords, rest)
        }
    }

    fn affiliation(&self, line: &'s str) -> Option<Kind<'s>> {
        let rest = line.trim_start_matches([' ', '\t']).strip_prefix("#+")?;
        let (key, tail) = rest.split_at(rest.find(['[', ':'])?);
        let (extra, tail) = if let Some(opt) = tail.strip_prefix('[') {
            let (opt, tail) = opt.rsplit_once("]:")?;
            (Some(opt), tail)
        } else {
            (None, tail.strip_prefix(':')?)
        };
        let value = tail.trim_matches([' ', '\t', '\n']);
        let caption = |s: &'s str| {
            if s.is_empty() {
                vec![]
            } else {
                self.objects(s, Context::Standard)
            }
        };
        match key.to_ascii_uppercase().as_str() {
            "CAPTION" => Some(Kind::Caption {
                long: caption(value),
                short: extra.map(caption).unwrap_or_default(),
            }),
            "RESULTS" => Some(Kind::Results { hash: extra, value }),
            _ if extra.is_some() => None,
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
