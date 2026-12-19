// SPDX-License-Identifier: MIT

use org_parser_rs::{AffiliatedKind as A, ElementKind as E, ObjectKind as O, *};

/// A traversal cursor. Each variant borrows a node of the original tree.
#[derive(Clone, Copy, Debug)]
pub enum Node<'a> {
    Document(&'a Document<'a>),
    Headline(&'a Headline<'a>),
    Section(&'a Section<'a>),
    Element(&'a Element<'a>),
    Object(&'a Object<'a>),
    Item(&'a Item<'a>),
    Property(&'a NodeProperty<'a>),
    Row(&'a TableRow<'a>),
    Cell(&'a TableCell<'a>),
}

/// Visit descendants in `org-element-map` order, paired with their direct parent.
pub fn walk<'a>(doc: &'a Document<'_>) -> impl Iterator<Item = (Node<'a>, Node<'a>)> {
    let mut pending = Vec::new();
    Node::Document(doc).push_children(&mut pending);
    std::iter::from_fn(move || {
        let (node, parent) = pending.pop()?;
        node.push_children(&mut pending);
        Some((node, parent))
    })
}

impl<'a> Node<'a> {
    fn push<T>(self, stack: &mut Vec<(Self, Self)>, children: &'a [T], node: fn(&'a T) -> Self) {
        stack.extend(children.iter().rev().map(|child| (node(child), self)));
    }

    fn push_children(self, stack: &mut Vec<(Self, Self)>) {
        // Push the last children first so the next pop visits the first child.
        match self {
            Self::Document(doc) => {
                self.push(stack, &doc.headings, Self::Headline);
                self.push(stack, doc.preamble.as_slice(), Self::Section);
            }
            Self::Headline(h) => {
                self.push(stack, &h.children, Self::Headline);
                self.push(stack, h.section.as_slice(), Self::Section);
                self.push(stack, &h.heading.title, Self::Object);
            }
            Self::Section(s) => self.push(stack, &s.elements, Self::Element),
            Self::Element(e) => {
                match &e.kind {
                    E::Paragraph(c) | E::VerseBlock(c) => self.push(stack, c, Self::Object),
                    E::Drawer { body, .. }
                    | E::SpecialBlock { body, .. }
                    | E::DynamicBlock { body, .. }
                    | E::FootnoteDefinition { body, .. }
                    | E::QuoteBlock(body)
                    | E::CenterBlock(body) => self.push(stack, &body.elements, Self::Element),
                    E::PropertyDrawer(props) => self.push(stack, props, Self::Property),
                    E::PlainList { items, .. } => self.push(stack, items, Self::Item),
                    E::Table {
                        contents: Table::Org(rows),
                        ..
                    } => self.push(stack, rows, Self::Row),
                    E::InlineTask { heading, body } => {
                        if let Some(b) = body {
                            self.push(stack, &b.elements, Self::Element);
                        }
                        self.push(stack, &heading.title, Self::Object);
                    }
                    E::Comment(_)
                    | E::FixedWidth(_)
                    | E::HorizontalRule
                    | E::DiarySexp(_)
                    | E::Keyword { .. }
                    | E::CommentBlock(_)
                    | E::ExportBlock { .. }
                    | E::ExampleBlock { .. }
                    | E::SrcBlock { .. }
                    | E::LatexEnvironment(_)
                    | E::BabelCall { .. }
                    | E::Planning(_)
                    | E::Clock { .. }
                    | E::Table {
                        contents: Table::TableEl(_),
                        ..
                    } => {}
                }
                for a in e.affiliated.iter().rev() {
                    if let A::Caption { long, short } = &a.kind {
                        self.push(stack, short, Self::Object);
                        self.push(stack, long, Self::Object);
                    }
                }
            }
            Self::Item(item) => {
                self.push(stack, &item.body.elements, Self::Element);
                self.push(stack, &item.tag, Self::Object);
            }
            Self::Row(r) => {
                if let RowKind::Standard(cells) = &r.kind {
                    self.push(stack, cells, Self::Cell);
                }
            }
            Self::Cell(c) => self.push(stack, &c.contents, Self::Object),
            Self::Property(_) => {}
            Self::Object(o) => {
                match &o.kind {
                    O::Bold(c)
                    | O::Italic(c)
                    | O::StrikeThrough(c)
                    | O::Underline(c)
                    | O::Subscript(c)
                    | O::Superscript(c)
                    | O::Citation { contents: c, .. }
                    | O::RadioTarget { contents: c, .. }
                    | O::FootnoteReference {
                        definition: Some(c),
                        ..
                    } => self.push(stack, c, Self::Object),
                    O::Link(link) => self.push(stack, &link.contents, Self::Object),
                    O::Text(_)
                    | O::Code(_)
                    | O::Verbatim(_)
                    | O::LineBreak
                    | O::StatisticsCookie(_)
                    | O::Target(_)
                    | O::FootnoteReference {
                        definition: None, ..
                    }
                    | O::CitationReference { .. }
                    | O::Macro { .. }
                    | O::ExportSnippet { .. }
                    | O::Entity { .. }
                    | O::Timestamp(_)
                    | O::LatexFragment(_)
                    | O::InlineBabelCall(_)
                    | O::InlineSrcBlock { .. } => {}
                }
                if let O::Citation { prefix, suffix, .. }
                | O::CitationReference { prefix, suffix, .. } = &o.kind
                {
                    self.push(stack, suffix, Self::Object);
                    self.push(stack, prefix, Self::Object);
                }
            }
        }
    }
}
