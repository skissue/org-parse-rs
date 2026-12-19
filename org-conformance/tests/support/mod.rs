// SPDX-License-Identifier: GPL-3.0-or-later

#[path = "../../../org-parser-rs/tests/support/mod.rs"]
mod ast;
pub(crate) use ast::*;

/// Buffer-local settings used by the upstream examples.
pub enum Setup {
    /// Add the user entity `test`, with `test` as its expansion.
    UserEntity,
    /// Replace the built-in entities with a single entry for `foo`.
    CaptionEntity,
    /// Set the minimum inline task level to three or four stars.
    InlineTask3,
    InlineTask4,
    /// Expand `Org:` to `https://orgmode.org/`.
    Abbreviation,
    /// Keep the link type but translate its path to `127.0.0.1`.
    Translation,
    /// Discover radio targets before parsing links.
    Radio,
    /// As above, with `org-target-link-regexp-limit` set to 9.
    RadioLimit9,
}

#[track_caller]
pub fn parse_with(input: &str, setup: Setup) -> Document<'_> {
    let mut config = Config::default();
    match setup {
        Setup::UserEntity => config.entities.push("test".into()),
        Setup::CaptionEntity => {
            config.builtin_entities = false;
            config.entities.push("foo".into());
        }
        Setup::InlineTask3 => config.inline_task_min_level = 3,
        Setup::InlineTask4 => config.inline_task_min_level = 4,
        Setup::Abbreviation => {
            config
                .link_abbreviations
                .insert("Org".into(), "https://orgmode.org/".into());
        }
        Setup::Translation => {
            config.link_translation = Some(|kind, _| Some((kind.into(), "127.0.0.1".into())));
        }
        // Discovery runs for every document. The handwritten matcher has
        // no compiled regexp to split when the upstream limit is small.
        Setup::Radio | Setup::RadioLimit9 => {}
    }
    config.parse(input)
}

pub fn sections<'a>(doc: &'a Document<'_>) -> Vec<&'a Section<'a>> {
    nodes!(doc, Node::Section)
}

pub fn section_elements<'a>(section: Option<&'a Section<'_>>) -> &'a [Element<'a>] {
    section.map_or(&[], |s| &s.elements)
}

pub fn first_planning<'a>(elements: &'a [Element<'_>]) -> Option<&'a Planning<'a>> {
    match &elements.first()?.kind {
        E::Planning(plan) => Some(plan),
        _ => None,
    }
}

pub fn affiliated_name<'a>(element: &'a Element<'_>) -> Option<&'a str> {
    element.affiliated.iter().rev().find_map(|a| match a.kind {
        AffiliatedKind::Name(name) => Some(name),
        _ => None,
    })
}

pub fn attributes<'a>(element: &'a Element<'_>, format: &str) -> Vec<&'a str> {
    element
        .affiliated
        .iter()
        .filter_map(|a| match a.kind {
            AffiliatedKind::Attribute { backend, value }
                if backend.eq_ignore_ascii_case(format) =>
            {
                Some(value)
            }
            _ => None,
        })
        .collect()
}

pub fn captions<'a>(element: &'a Element<'_>) -> Vec<(&'a [Object<'a>], &'a [Object<'a>])> {
    element
        .affiliated
        .iter()
        .filter_map(|a| match &a.kind {
            AffiliatedKind::Caption { long, short } => Some((long.as_slice(), short.as_slice())),
            _ => None,
        })
        .collect()
}

pub fn cells<'a>(row: &'a TableRow<'_>) -> &'a [TableCell<'a>] {
    match &row.kind {
        RowKind::Standard(cells) => cells,
        RowKind::Rule => &[],
    }
}

pub fn start_date(timestamp: &Timestamp<'_>) -> Date {
    match timestamp.start {
        TimestampStart::Active(date) | TimestampStart::Inactive(date) => date,
        TimestampStart::Diary(_) => panic!("expected a calendar date"),
    }
}

pub fn end_date(timestamp: &Timestamp<'_>) -> Date {
    match timestamp.end {
        Some(TimestampEnd::Date(date, _)) => date,
        _ => start_date(timestamp),
    }
}
