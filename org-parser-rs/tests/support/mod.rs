// SPDX-License-Identifier: MIT

mod walk;
pub use org_parser_rs::{ElementKind as E, ObjectKind as O, *};
pub use walk::{Node, walk};

/// The binding pattern determines the exact number of expected nodes.
#[track_caller]
pub fn exactly<T, const N: usize>(nodes: Vec<T>) -> [T; N] {
    nodes
        .try_into()
        .unwrap_or_else(|nodes: Vec<T>| panic!("expected {N} nodes, found {}", nodes.len()))
}

macro_rules! nodes {
    ($doc:expr, $variant:path) => {
        nodes!($doc, ($variant(node), _) => node)
    };
    ($doc:expr, $pattern:pat => $result:expr) => {
        walk($doc).filter_map(|pair| match pair {
            $pattern => Some($result),
            _ => None,
        }).collect::<Vec<_>>()
    };
}

macro_rules! elements {
    ($doc:expr, $kind:pat) => {
        nodes!($doc, (Node::Element(node @ Element { kind: $kind, .. }), _) => node)
    };
    ($doc:expr, $kind:pat => $result:expr) => {
        nodes!($doc, (Node::Element(Element { kind: $kind, .. }), _) => $result)
    };
}

macro_rules! objects {
    ($doc:expr, $kind:pat) => {
        nodes!($doc, (Node::Object(node @ Object { kind: $kind, .. }), _) => node)
    };
    ($doc:expr, $kind:pat => $result:expr) => {
        nodes!($doc, (Node::Object(Object { kind: $kind, .. }), _) => $result)
    };
}

macro_rules! assert_objects {
    ($objects:expr, [$($kind:pat),* $(,)?] $(,)?) => {{
        let objects = &$objects[..];
        assert!(matches!(objects, [$(Object { kind: $kind, .. }),*]), "{objects:#?}");
    }};
}

macro_rules! assert_elements {
    ($elements:expr, [$($kind:pat),* $(,)?] $(,)?) => {{
        let elements = &$elements[..];
        assert!(matches!(elements, [$(Element { kind: $kind, .. }),*]), "{elements:#?}");
    }};
}

pub(crate) use {assert_elements, assert_objects, elements, nodes, objects};

pub fn headlines<'a>(doc: &'a Document<'_>) -> Vec<&'a Headline<'a>> {
    nodes!(doc, Node::Headline)
}

pub fn items<'a>(doc: &'a Document<'_>) -> Vec<&'a Item<'a>> {
    nodes!(doc, Node::Item)
}

pub fn property<'a>(elements: &'a [Element<'_>], key: &str) -> Option<&'a str> {
    elements
        .iter()
        .take_while(|e| !matches!(e.kind, E::Planning(_)) || e.post_blank == 0)
        .filter_map(|e| match &e.kind {
            E::PropertyDrawer(props) => Some(props),
            _ => None,
        })
        .flatten()
        .filter(|p| p.key.to_uppercase() == key)
        .map(|p| p.value)
        .last()
}

pub fn rows<'a>(table: &'a Table<'_>) -> &'a [TableRow<'a>] {
    match table {
        Table::Org(rows) => rows,
        Table::TableEl(_) => &[],
    }
}

pub fn end_time(timestamp: &Timestamp<'_>) -> Option<Time> {
    match timestamp.end {
        Some(TimestampEnd::Time(time)) => Some(time),
        Some(TimestampEnd::Date(_, time)) => time.or(timestamp.time),
        Some(TimestampEnd::DiaryRange(time)) => time,
        None if matches!(timestamp.start, TimestampStart::Diary(_)) => None,
        None => timestamp.time,
    }
}
