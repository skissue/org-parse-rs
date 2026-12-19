use super::{Kind, Match};
use crate::{Context, Parser, RowKind, Table, TableCell, TableRow};

fn grid_rule(line: &str) -> bool {
    line.strip_prefix('+')
        .and_then(|s| s.strip_suffix('+'))
        .is_some_and(|s| {
            s.split('+')
                .all(|part| !part.is_empty() && part.bytes().all(|b| b == b'-'))
        })
}

impl<'s> Parser<'s, '_> {
    pub(super) fn table(&self, text: &'s str, opener: &str) -> Match<'s> {
        let grid = opener.starts_with('+');
        if grid && !grid_rule(opener) {
            return None;
        }
        let mut rows = Vec::new();
        let mut last = "";
        let mut len = 0;
        for line in text.split_inclusive('\n') {
            let row = line.trim_matches([' ', '\t', '\n']);
            if let Some(rest) = row.strip_prefix('|') {
                if !grid {
                    let kind = if rest.starts_with('-') {
                        RowKind::Rule
                    } else {
                        RowKind::Standard(rest.split_inclusive('|').map(|s| self.cell(s)).collect())
                    };
                    rows.push(TableRow {
                        span: self.span(line),
                        kind,
                    });
                }
            } else if !grid || !row.starts_with('+') {
                break;
            }
            last = row;
            len += line.len();
        }
        let contents = if grid {
            if len == crate::first_line(text).len() || !grid_rule(last) {
                return None;
            }
            Table::TableEl(&text[..len])
        } else {
            Table::Org(rows)
        };
        let mut formulas = Vec::new();
        for line in text[len..].split_inclusive('\n') {
            let Some((key, value)) = line.trim_start_matches([' ', '\t']).split_once(": ") else {
                break;
            };
            if !key.eq_ignore_ascii_case("#+tblfm") {
                break;
            }
            formulas.push(value.trim_start_matches(' ').trim_end_matches('\n'));
            len += line.len();
        }
        formulas.reverse();
        Some((Kind::Table { contents, formulas }, len))
    }

    fn cell(&self, cell: &'s str) -> TableCell<'s> {
        let text = cell.trim_end_matches('|').trim_matches([' ', '\t']);
        TableCell {
            span: self.span(cell),
            contents: if text.is_empty() {
                Vec::new()
            } else {
                self.objects(text, Context::TableCell)
            },
        }
    }
}
