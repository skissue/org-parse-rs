// SPDX-License-Identifier: GPL-3.0-or-later

// copy
mod copy {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bold_contents_and_parent() {
        let doc = parse("*bold*");
        let [(contents, bold, parent)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::Bold(contents), .. }), parent) => (contents, node, parent)),
        );
        assert_objects!(contents, [O::Text("bold")]);
        assert_eq!(bold.span.end, 6);
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }
}

// timestamp-interpreter
mod timestamp_interpreter {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn diary_time() {
        let doc = parse("<%%(diary-float t 4 2) 12:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(end_time(timestamp).map(|time| time.hour), None);
        assert_eq!(timestamp.time.map(|time| time.hour), Some(12));
        assert_eq!(end_time(timestamp).map(|time| time.minute), None);
        assert_eq!(timestamp.time.map(|time| time.minute), Some(0));
        assert!(timestamp.end.is_none());
        assert!(matches!(timestamp.start, TimestampStart::Diary(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn diary_time_range() {
        let doc = parse("<%%(diary-float t 4 2) 12:00-14:01>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(end_time(timestamp).map(|time| time.hour), Some(14));
        assert_eq!(timestamp.time.map(|time| time.hour), Some(12));
        assert_eq!(end_time(timestamp).map(|time| time.minute), Some(1));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(0));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Time(_))));
        assert!(matches!(timestamp.start, TimestampStart::Diary(_)));
    }
}

// secondary-p
mod secondary_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_title() {
        let doc = parse("* Headline *object*");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Headline(_)));
        let [headline] = exactly(headlines(&doc));
        assert_objects!(headline.heading.title, [O::Text("Headline "), O::Bold(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_paragraph() {
        let doc = parse("Paragraph *object*");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Text(_), O::Bold(_)]);
    }
}

// map
mod map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn paragraphs_in_document_order() {
        let doc = parse("Some text \u{7}lpha\n#+BEGIN_CENTER\nSome other text\n#+END_CENTER");
        let [first_contents, second_contents] =
            exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(first_contents, [O::Text("Some text \u{7}lpha\n")]);
        assert_objects!(second_contents, [O::Text("Some other text\n")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_before_body() {
        let doc = parse("* Some \\alpha headline\n\\beta entity.");
        let [(first_name, first_parent), (second_name, second_parent)] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Entity { name, .. }, .. }), parent) => (*name, parent)),
        );
        assert_eq!(first_name, "alpha");
        assert!(matches!(first_parent, Node::Headline(_)));
        assert_eq!(second_name, "beta");
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn entity_in_center_block() {
        let doc = parse("#+BEGIN_CENTER\n\\alpha\n#+END_CENTER");
        let [body] = exactly(elements!(&doc, E::CenterBlock(body) => body));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Entity { .. }, .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_captions() {
        let doc = parse("#+CAPTION[a]: 1\n#+CAPTION[b]: 2\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long_1, short_1), (long_2, short_2)] = exactly(captions(paragraph));
        assert_objects!(long_1, [O::Text("1")]);
        assert_objects!(short_1, [O::Text("a")]);
        assert_objects!(long_2, [O::Text("2")]);
        assert_objects!(short_2, [O::Text("b")]);
    }
}

// ast-map
mod ast_map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn sibling_headlines() {
        let doc = parse("* H1\n* H2");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(second.heading.raw_title, "H2");
    }
}

// at-point
mod at_point {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_in_center_block() {
        let doc = parse("#+BEGIN_CENTER\nA\n#+END_CENTER");
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::CenterBlock(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_between_headlines() {
        let doc = parse("* H1\n  \n* H2\n");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.span.end, 8);
        assert_objects!(first.heading.title, [O::Text("H1")]);
        assert_eq!(second.span.start, 8);
        assert!(sections(&doc).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_row() {
        let doc = parse("| a | b |");
        let [(contents, table)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::Table { contents, .. }, .. }), _) => (contents, node)),
        );
        assert_eq!(table.span.start, 0);
        assert_eq!(rows(contents).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn list_item() {
        let doc = parse("- item");
        let [(items, plain_list)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PlainList { items, .. }, .. }), _) => (items, node)),
        );
        assert_eq!(plain_list.span.start, 0);
        assert_eq!(items.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn center_block_content_end() {
        let doc = parse("#+BEGIN_CENTER\nParagraph\n#+END_CENTER");
        let [body] = exactly(elements!(&doc, E::CenterBlock(body) => body));
        assert_eq!(body.span.as_ref().map(|s| s.end), Some(25));
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.end, 25);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_between_items() {
        let doc = parse("- Para1\n\n- Para2");
        let [first, second] = exactly(items(&doc));
        assert_eq!(first.span.end, 9);
        assert_eq!(first.post_blank, 1);
        assert_eq!(second.span.start, 9);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_list() {
        let doc = parse("- Para1\n- Para2\n\nPara3");
        let [_, second] = exactly(items(&doc));
        assert_eq!(second.span.end, 16);
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(plain_list.span.end, 17);
        assert_eq!(plain_list.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_list_in_subtree() {
        let doc = parse("* Headline\n- Para1\n- Para2\n\nPara3\n* Another headline");
        let [_, second] = exactly(items(&doc));
        assert_eq!(second.span.end, 27);
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(plain_list.span.end, 28);
        assert_eq!(plain_list.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_in_item() {
        let doc = parse("- a");
        let [(paragraph, parent)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::Paragraph(_), .. }), parent) => (node, parent)),
        );
        assert_eq!(paragraph.span.end, 3);
        assert!(matches!(parent, Node::Item(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn list_in_nested_block() {
        let doc = parse("- outer\n  #+begin_center\n  - inner\n  #+end_center");
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::CenterBlock(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Item(_)));
        let [first_parent, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::PlainList { .. }, .. }), parent) => parent),
        );
        assert!(matches!(first_parent, Node::Section(_)));
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::CenterBlock(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn final_newline() {
        let doc = parse("* H\n");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.span.end, 4);
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_offsets() {
        let doc = parse(":DRAWER:\ntest\n:END:\n");
        let [(body, drawer)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::Drawer { body, .. }, .. }), _) => (body, node)),
        );
        assert_eq!(drawer.span.start, 0);
        assert_eq!(body.span.as_ref().map(|s| s.start), Some(9));
        assert_eq!(body.span.as_ref().map(|s| s.end), Some(14));
        assert_eq!(drawer.span.end, 20);
    }
}

// context
mod context {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn underline_in_bold() {
        let doc = parse("Some *text with _underline_ text*");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Underline(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::Bold(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn underline_in_title() {
        let doc = parse("* Headline _with_ underlining");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Underline(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn timestamp_before_tags() {
        let doc = parse("* Headline <2020-04-01>        :tag1:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag1"]);
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(_)));
        assert_eq!(timestamp.span.end, 23);
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_in_cell() {
        let doc = parse("| a | {{{macro}}} |");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Macro { .. }, .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Cell(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_after_cell_text() {
        let doc = parse("| a | b {{{macro}}} |");
        let [_, second] = exactly(nodes!(&doc, Node::Cell));
        assert_objects!(second.contents, [O::Text(_), O::Macro { .. }]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_item_tag_at_eof() {
        let doc = parse("- *bold* ::");
        let [bold] = exactly(objects!(&doc, O::Bold(_)));
        assert_eq!(bold.span.end, 8);
        let [item] = exactly(items(&doc));
        assert_objects!(item.tag, [O::Bold(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_item_tag_before_newline() {
        let doc = parse("- *bold* ::\n");
        let [bold] = exactly(objects!(&doc, O::Bold(_)));
        assert_eq!(bold.span.end, 8);
        let [item] = exactly(items(&doc));
        assert_objects!(item.tag, [O::Bold(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rule_row_has_no_cells() {
        let doc = parse("| a | b |\n|---|---|\n| c | d |");
        let [_, second, _] = exactly(nodes!(&doc, Node::Row));
        assert!(cells(second).is_empty());
        assert!(matches!(second.kind, RowKind::Rule));
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_in_table_caption() {
        let doc = parse("#+CAPTION: {{{macro}}}\n| a | b |");
        let [table] = exactly(elements!(&doc, E::Table { .. }));
        let [(long, short)] = exactly(captions(table));
        assert_objects!(long, [O::Macro { .. }]);
        assert!(short.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_paragraph_caption() {
        let doc = parse("#+caption: *bold*\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Bold(_)]);
        assert!(short.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_at_eof() {
        let doc = parse("*bold*");
        let [bold] = exactly(objects!(&doc, O::Bold(_)));
        assert_eq!(bold.span.end, 6);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_paragraph() {
        let doc = parse("Some *bold* text");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_touches_target() {
        let doc = parse("<<target>>{{{test}}}");
        let [macro_call] = exactly(objects!(&doc, O::Macro { .. }));
        assert_eq!(macro_call.span.start, 10);
        let [target] = exactly(objects!(&doc, O::Target(_)));
        assert_eq!(target.span.end, 10);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_title() {
        let doc = parse("* *bold*");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn open_table_cell() {
        let doc = parse("|a|b|c");
        let [_, _, third] = exactly(nodes!(&doc, Node::Cell));
        assert_eq!(third.span.end, 6);
    }

    #[test]
    #[ignore = "parser pending"]
    fn link_in_inline_footnote() {
        let doc = parse("[fn::[[https://orgmode.org]]]");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Link(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::FootnoteReference { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn tags_are_not_file_links() {
        let doc = parse("* Headline :file:tags:");
        assert!(objects!(&doc, O::Link(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_link_before_tags() {
        let doc = parse("* Headline :file:tags: :real:tag:");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Link(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_splits_export_snippet() {
        let doc = parse("@@latex:\n\nparagraph\n\n@@");
        assert!(objects!(&doc, O::ExportSnippet { .. }).is_empty());
    }
}

// lineage
mod lineage {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn nested_bold_ancestors() {
        let doc = parse("* H1\n** H2\n#+BEGIN_CENTER\n*bold*\n#+END_CENTER");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::CenterBlock(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Section(_)));
        assert!(elements!(&doc, E::ExampleBlock { .. }).is_empty());
        let [first_parent, second_parent] =
            exactly(nodes!(&doc, (Node::Headline(_), parent) => parent));
        assert!(matches!(first_parent, Node::Document(_)));
        assert!(matches!(second_parent, Node::Headline(_)));
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::CenterBlock(_),
                ..
            })
        ));
        let [parent] = exactly(nodes!(&doc, (Node::Section(_), parent) => parent));
        assert!(matches!(parent, Node::Headline(_)));
    }
}

// lineage-map
mod lineage_map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn nested_bold_children() {
        let doc = parse("* H1\n** H2\n#+BEGIN_CENTER\n*bold*\n#+END_CENTER");
        let [body] = exactly(elements!(&doc, E::CenterBlock(body) => body));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        let [first, second] = exactly(headlines(&doc));
        assert!(first.section.is_none());
        assert_eq!(first.children.len(), 1);
        assert_eq!(first.heading.raw_title, "H1");
        assert!(second.section.is_some());
        assert!(second.children.is_empty());
        assert_eq!(second.heading.raw_title, "H2");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Bold(_), O::Text(_)]);
        let [section] = exactly(sections(&doc));
        assert_elements!(section.elements, [E::CenterBlock(_)]);
    }
}
