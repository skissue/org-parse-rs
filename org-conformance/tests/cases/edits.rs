// SPDX-License-Identifier: GPL-3.0-or-later

// cache-map
mod cache_map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn drawer_before_sibling_headline() {
        let doc = parse("* headline\n:DRAWER:\nparagraph\n:END:\n* headline 2");
        let [body] = exactly(elements!(&doc, E::Drawer { body, .. } => body));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        let [first, second] = exactly(headlines(&doc));
        assert!(first.section.is_some());
        assert!(first.children.is_empty());
        assert!(second.section.is_none());
        assert!(second.children.is_empty());
        assert!(doc.preamble.is_none());
        assert_eq!(doc.headings.len(), 2);
        let [section] = exactly(sections(&doc));
        assert_elements!(section.elements, [E::Drawer { .. }]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_at_document_end() {
        let doc = parse("* headline\n:DRAWER:\nparagraph\n:END:");
        let [body] = exactly(elements!(&doc, E::Drawer { body, .. } => body));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        let [headline] = exactly(headlines(&doc));
        assert!(headline.section.is_some());
        assert!(headline.children.is_empty());
        assert!(doc.preamble.is_none());
        assert_eq!(doc.headings.len(), 1);
        let [section] = exactly(sections(&doc));
        assert_elements!(section.elements, [E::Drawer { .. }]);
    }
}

// cache
mod cache {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn third_paragraph_offset() {
        let doc = parse("addpara1\n\npara2\n\npara3");
        let [_, _, third] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(third.span.start, 17);
        assert_eq!(third.span.end, 22);
    }

    #[test]
    #[ignore = "parser pending"]
    fn centered_paragraphs() {
        let doc = parse("#+BEGIN_CENTER\nPara1\n\nPara2 \n\nPara3\n#+END_CENTER");
        let [center_block] = exactly(elements!(&doc, E::CenterBlock(_)));
        assert_eq!(center_block.span.start, 0);
        assert_eq!(center_block.span.end, 48);
        let [_, second_parent, _] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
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
    fn multiline_item() {
        let doc = parse("- item\n\n  para1\n  para2");
        let [_, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(second_parent, Node::Item(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_row_in_item() {
        let doc =
            parse("#+begin_center\nP0\n\n- item\n\n  P1\n  | a | b |\n  | c | d |\n#+end_center");
        let [_, second_parent] = exactly(nodes!(&doc, (Node::Row(_), parent) => parent));
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::Table { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_in_item() {
        let doc = parse("#+begin_center\nP0\n\n- item\n\n  P1\n  | a | b |\n#+end_center");
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Table { .. }, .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Item(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_list() {
        let doc = parse("- Top\n\n  Para\n  - item");
        let [first, _] = exactly(items(&doc));
        assert_elements!(
            first.body.elements,
            [E::Paragraph(_), E::Paragraph(_), E::PlainList { .. }]
        );
        let [(first_items, _), (second_items, second_parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::PlainList { items, .. }, .. }), parent) => (items, parent)),
        );
        assert_eq!(first_items.len(), 1);
        assert_eq!(second_items.len(), 1);
        assert!(matches!(second_parent, Node::Item(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn merged_paragraph() {
        let doc = parse("para1\nmerge\npara2");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 17);
    }

    #[test]
    #[ignore = "parser pending"]
    fn joined_fixed_width_lines() {
        let doc = parse(": fixed-width\n: not-fixed-width");
        let [fixed_width_block] = exactly(elements!(&doc, E::FixedWidth(_)));
        assert_eq!(fixed_width_block.span.start, 0);
        assert_eq!(fixed_width_block.span.end, 31);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_after_drawer() {
        let doc = parse(":DRAWER:\ntest\n:END:\n #\nParagraph");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
        let [drawer] = exactly(elements!(&doc, E::Drawer { .. }));
        assert_eq!(drawer.post_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_drawer() {
        let doc = parse(":DRAWER:\ntest\n:END:\n \nParagraph");
        assert!(elements!(&doc, E::Comment(_)).is_empty());
        let [drawer] = exactly(elements!(&doc, E::Drawer { .. }));
        assert_eq!(drawer.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_contains_no_paragraphs() {
        let doc = parse("#+BEGIN_EXAMPLE\nPara1\n\nPara2\n#+END_EXAMPLE");
        let [value] = exactly(elements!(&doc, E::ExampleBlock { value, .. } => value.as_ref()));
        assert_eq!(value, "Para1\n\nPara2\n");
        assert!(elements!(&doc, E::Paragraph(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_ends_before_example_closes() {
        let doc = parse(":DRAWER:\nP1\n#+BEGIN_EXAMPLE\n:END:\n#+END_EXAMPLE");
        assert!(elements!(&doc, E::ExampleBlock { .. }).is_empty());
        let [(first, first_parent), _] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::Paragraph(_), .. }), parent) => (node, parent)),
        );
        assert_eq!(first.span.end, 28);
        assert!(matches!(
            first_parent,
            Node::Element(Element {
                kind: E::Drawer { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn orphan_example_end_in_drawer() {
        let doc = parse(":DRAWER:\nP1\n\nP2\n#+END_EXAMPLE\n:END:");
        let [_, second_contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(
            second_contents,
            [O::Text("P2\n#+END"), O::Subscript(_), O::Text("\n")]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_inside_drawer() {
        let doc = parse(":DRAWER:\nP1\n#+BEGIN_EXAMPLE\nP2\n#+END_EXAMPLE\n:END:");
        let [(parent, value)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::ExampleBlock { value, .. }, .. }), parent) => (parent, value.as_ref())),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Drawer { .. },
                ..
            })
        ));
        assert_eq!(value, "P2\n");
    }

    #[test]
    #[ignore = "parser pending"]
    fn stars_after_text() {
        let doc = parse("* H1\nP1\nBlah*H2\n");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn stars_after_paragraph() {
        let doc = parse("* H1\nP1*H2\n");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented_comment() {
        let doc = parse("Paragraph.\n # comment");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_space_after_hash() {
        let doc = parse("Paragraph.\n #not comment anymore comment");
        assert!(elements!(&doc, E::Comment(_)).is_empty());
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_headline_offset() {
        let doc = parse("* H1\nP1\nBlah\n* H2\n");
        let [_, second] = exactly(headlines(&doc));
        assert_eq!(second.span.start, 13);
    }

    #[test]
    #[ignore = "parser pending"]
    fn appended_property() {
        let doc = parse("* H\n:PROPERTIES:\n:A: 1\n:A+:\n:END:");
        let [first, second] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(first.key, "A");
        assert_eq!(second.key, "A+");
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_without_leading_blank() {
        let doc = parse(":LOGBOOK:\nParagraph.\n:END:\n");
        let [body] = exactly(elements!(&doc, E::Drawer { body, .. } => body));
        assert_eq!(body.span.as_ref().map(|s| s.start), Some(10));
        assert_eq!(body.pre_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_with_leading_blank() {
        let doc = parse(":LOGBOOK:\n\nParagraph.\n:END:\n");
        let [body] = exactly(elements!(&doc, E::Drawer { body, .. } => body));
        assert_eq!(body.span.as_ref().map(|s| s.start), Some(11));
        assert_eq!(body.pre_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn center_block_after_blanks() {
        let doc = parse("Paragraph\n\n\n  \n\n#+begin_center\ncontents\n#+end_center");
        let [center_block] = exactly(elements!(&doc, E::CenterBlock(_)));
        assert_eq!(center_block.span.end, 52);
        let [_, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::CenterBlock(_),
                ..
            })
        ));
    }
}

// cache-affiliated
mod cache_affiliated {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn blank_separates_keywords() {
        let doc = parse("\n#+caption: test\n#+name: test\n\nline");
        assert_eq!(elements!(&doc, E::Keyword { .. }).len(), 2);
    }

    #[test]
    #[ignore = "parser pending"]
    fn attaches_keywords_to_paragraph() {
        let doc = parse("\n#+caption: test\n#+name: test\n1\nline");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 1);
        assert_eq!(affiliated_name(paragraph), Some("test"));
    }
}

// cache-table
mod cache_table {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn unindented_row_moves_to_center_block() {
        let doc =
            parse("#+begin_center\nP0\n\n- item\n\n  P1\n  | a | b |\n| c | d |\n#+end_center");
        let [first_parent, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Table { .. }, .. }), parent) => parent),
        );
        assert!(matches!(first_parent, Node::Item(_)));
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
    fn unindented_row_moves_to_section() {
        let doc = parse("\n- item 1\n\n  | a | b |\n| c | d |\n#+end_center");
        let [first_parent, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Table { .. }, .. }), parent) => parent),
        );
        assert!(matches!(first_parent, Node::Item(_)));
        assert!(matches!(second_parent, Node::Section(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_blanks_end_list_before_table() {
        let doc = parse("\n- item 1\n\n\n  | a | b |\n| c | d |\n#+end_center");
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Table { contents, .. }, .. }), parent) => (contents, parent)),
        );
        assert_eq!(rows(contents).len(), 2);
        assert!(matches!(parent, Node::Section(_)));
    }
}

// cache-headline
mod cache_headline {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn siblings_after_properties() {
        let doc = parse(
            "\n* Heading\nAliquam erat volutpat.\n\n*** Subheading\n** Another\n** Final\n:PROPERTIES:\n:ID: some\n:CATEOGORY: cat\n:END:\n* Heading 2\n** End\n",
        );
        let [first, _, _, _, fifth, _] = exactly(headlines(&doc));
        assert_eq!(first.span.end, 115);
        assert_eq!(fifth.span.start, 115);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_lines_after_properties() {
        let doc = parse(
            "\n* Heading\nAliquam erat volutpat.\n\n*** Subheading\n** Another\n** Final\n:PROPERTIES:\n:ID: some\n:CATEOGORY: cat\n:END:\n\n\n* Heading 2\n** End\n",
        );
        let [first, _, _, _, fifth, _] = exactly(headlines(&doc));
        assert_eq!(first.span.end, 117);
        assert_eq!(fifth.span.start, 117);
    }

    #[test]
    #[ignore = "parser pending"]
    fn skipped_levels_and_trailing_paragraph() {
        let doc = parse(
            "\n* Heading\n*** Sub-heading\n** Another\n*** 1\n***** 2\n** 3\n Aenean in sem ac leo mollis blandit.\n\n\n\n\nTest\n",
        );
        let [first, _, _, _, _, _] = exactly(headlines(&doc));
        assert_eq!(first.span.end, 104);
    }

    #[test]
    #[ignore = "parser pending"]
    fn last_heading_without_newline() {
        let doc = parse("\n* Heading\n*** Sub-heading\n* heading 2");
        let [_, _, third] = exactly(headlines(&doc));
        assert_eq!(third.span.end, 38);
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented_text_stays_in_heading() {
        let doc = parse("\n* Heading\n*** Sub-heading\n heading 2");
        let [first, _] = exactly(headlines(&doc));
        assert_eq!(first.span.end, 37);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_sibling_levels() {
        let doc = parse(
            "\n* Heading\n*** Sub-heading\n** heading 2\n*** Sub-heading 2\n*** Sub-heading 3\n",
        );
        let [
            (first, _),
            _,
            (third, _),
            (fourth, fourth_parent),
            (fifth, _),
        ] = exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert!(first.section.is_none());
        assert_eq!(first.children.len(), 2);
        assert!(third.section.is_none());
        assert_eq!(third.children.len(), 2);
        assert_eq!(third.heading.level.get(), 2);
        assert_eq!(fourth.heading.level.get(), 3);
        assert!(matches!(fourth_parent, Node::Headline(_)));
        assert_eq!(fifth.heading.level.get(), 3);
    }

    #[test]
    #[ignore = "parser pending"]
    fn incomplete_drawer_is_text() {
        let doc = parse("blah\n:DRAWER:\n");
        assert!(elements!(&doc, E::Drawer { .. }).is_empty());
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.end, 14);
    }

    #[test]
    #[ignore = "parser pending"]
    fn embedded_stars_are_text() {
        let doc = parse("\n* 1\n** 1-1\na\nFOO** 1-2\na\n");
        let [first, second] = exactly(headlines(&doc));
        assert!(first.section.is_none());
        assert_eq!(first.children.len(), 1);
        assert!(second.section.is_some());
        assert!(second.children.is_empty());
        assert_objects!(second.heading.title, [O::Text("1-1")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn newline_restores_subheading() {
        let doc = parse("\n* 1\n** 1-1\na\nFOO\n** 1-2\na\n");
        let [first, second, third] = exactly(headlines(&doc));
        assert!(first.section.is_none());
        assert_eq!(first.children.len(), 2);
        assert_objects!(first.heading.title, [O::Text("1")]);
        assert_objects!(second.heading.title, [O::Text("1-1")]);
        assert_objects!(third.heading.title, [O::Text("1-2")]);
    }
}
