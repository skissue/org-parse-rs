// SPDX-License-Identifier: GPL-3.0-or-later

// paragraph-parser
mod paragraph_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn plain() {
        let doc = parse("Paragraph");
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn ends_before_comment() {
        let doc = parse("Paragraph\n# Comment");
        let [comment] = exactly(elements!(&doc, E::Comment(_)));
        assert_eq!(comment.span.start, 10);
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.end, 10);
    }

    #[test]
    #[ignore = "parser pending"]
    fn malformed_keyword() {
        let doc = parse("#+wrong_keyword something");
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unclosed_drawer() {
        let doc = parse(":TEST:\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 16);
    }

    #[test]
    #[ignore = "parser pending"]
    fn orphan_drawer_end() {
        let doc = parse("foo\n:end:\nbar");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 13);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unclosed_center_block() {
        let doc = parse("#+BEGIN_CENTER\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 24);
    }

    #[test]
    #[ignore = "parser pending"]
    fn orphan_center_end() {
        let doc = parse("foo\n#+END_CENTER\nbar");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 20);
    }

    #[test]
    #[ignore = "parser pending"]
    fn upstream_backspace_at_start() {
        let doc = parse("\u{8}egin{equation}\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 25);
    }

    #[test]
    #[ignore = "parser pending"]
    fn upstream_backspace_on_second_line() {
        let doc = parse("Paragraph\n\u{8}egin{equation}");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 25);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unclosed_latex_environment_at_start() {
        let doc = parse("\\begin{equation}\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 26);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unclosed_latex_environment_on_second_line() {
        let doc = parse("Paragraph\n\\begin{equation}");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(paragraph.span.end, 26);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_belongs_to_table() {
        let doc = parse("Paragraph\n#+NAME: test\n| table |");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.end, 10);
        assert_eq!(affiliated_name(paragraph), None);
        let [table] = exactly(elements!(&doc, E::Table { .. }));
        assert_eq!(table.span.start, 10);
        assert_eq!(affiliated_name(table), Some("test"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn caption_belongs_to_table() {
        let doc = parse("Paragraph\n#+CAPTION[with short caption]: test\n| table |");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.end, 10);
        assert_eq!(affiliated_name(paragraph), None);
        let [table] = exactly(elements!(&doc, E::Table { .. }));
        assert_eq!(table.span.start, 10);
        let [(long, short)] = exactly(captions(table));
        assert_objects!(long, [O::Text("test")]);
        assert_objects!(short, [O::Text("with short caption")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn attribute_belongs_to_list() {
        let doc = parse("#+ATTR_LATEX: test\n- item 1");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert!(attributes(paragraph, "latex").is_empty());
        assert_eq!(paragraph.span.start, 21);
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(attributes(plain_list, "latex"), ["test"]);
        assert_eq!(plain_list.span.start, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn ends_before_block_closer() {
        let doc = parse("#+BEGIN_CENTER\nC\n#+END_CENTER\n  ");
        let [center_block] = exactly(elements!(&doc, E::CenterBlock(_)));
        assert_eq!(center_block.span.end, 32);
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.end, 17);
    }
}

// comment-parser
mod comment_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn simple() {
        let doc = parse("# Comment");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented() {
        let doc = parse("  # Comment");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn strips_one_space() {
        let doc = parse("# No blank\n#  One blank");
        let [value] = exactly(elements!(&doc, E::Comment(value) => value.as_str()));
        assert_eq!(value, "No blank\n One blank");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_comment_lines() {
        let doc = parse("# First part\n# \n#\n# Second part");
        let [value] = exactly(elements!(&doc, E::Comment(value) => value.as_str()));
        assert_eq!(value, "First part\n\n\nSecond part");
    }

    #[test]
    #[ignore = "parser pending"]
    fn between_keywords() {
        let doc = parse("#+keyword: value\n# comment\n#+keyword: value");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn value_between_keywords() {
        let doc = parse("#+key: value\n# comment\n#+key: value");
        let [value] = exactly(elements!(&doc, E::Comment(value) => value.as_str()));
        assert_eq!(value, "comment");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("# A\n ");
        let [comment] = exactly(elements!(&doc, E::Comment(_)));
        assert_eq!(comment.span.end, 5);
    }
}

// fixed-width-parser
mod fixed_width_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn strips_one_space() {
        let doc = parse(": no blank\n:  one blank");
        let [value] = exactly(elements!(&doc, E::FixedWidth(value) => value.as_str()));
        assert_eq!(value, "no blank\n one blank");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_lines() {
        let doc = parse(": first part\n:\n: \n: second part");
        let [value] = exactly(elements!(&doc, E::FixedWidth(value) => value.as_str()));
        assert_eq!(value, "first part\n\n\nsecond part");
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented_after_paragraph() {
        let doc = parse("Text\n  : no blank\n  :  one blank");
        let [fixed_width_block] = exactly(elements!(&doc, E::FixedWidth(_)));
        assert_eq!(fixed_width_block.span.start, 5);
    }

    #[test]
    #[ignore = "parser pending"]
    fn indentation_splits_at_item_boundary() {
        let doc = parse("\n- Item\n  : fixed-width inside\n: fixed-width outside");
        let [(first, first_parent), (second, second_parent)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::FixedWidth(_), .. }), parent) => (node, parent)),
        );
        assert_eq!(first.span.end, 31);
        assert!(matches!(first_parent, Node::Item(_)));
        assert_eq!(second.span.start, 31);
        assert!(matches!(second_parent, Node::Section(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse(": A\n ");
        let [fixed_width_block] = exactly(elements!(&doc, E::FixedWidth(_)));
        assert_eq!(fixed_width_block.span.end, 5);
        assert_eq!(fixed_width_block.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn followed_by_text() {
        let doc = parse(": A\nB");
        let [fixed_width_block] = exactly(elements!(&doc, E::FixedWidth(_)));
        assert_eq!(fixed_width_block.post_blank, 0);
    }
}

// horizontal-rule-parser
mod horizontal_rule_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn five_dashes() {
        let doc = parse("-----");
        assert_eq!(elements!(&doc, E::HorizontalRule).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented() {
        let doc = parse("  -----");
        assert_eq!(elements!(&doc, E::HorizontalRule).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_suffix() {
        let doc = parse("-----wrong");
        assert!(elements!(&doc, E::HorizontalRule).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn four_dashes_are_text() {
        let doc = parse("----");
        assert!(elements!(&doc, E::HorizontalRule).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("-----\n ");
        let [horizontal_rule] = exactly(elements!(&doc, E::HorizontalRule));
        assert_eq!(horizontal_rule.span.end, 7);
    }
}

// keyword-parser
mod keyword_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+KEYWORD: value");
        assert_eq!(elements!(&doc, E::Keyword { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+keyword: value");
        assert_eq!(elements!(&doc, E::Keyword { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_attaches_to_paragraph() {
        let doc = parse("#+NAME: value\nParagraph");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn call_is_not_a_keyword() {
        let doc = parse("#+CALL: fun()");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn dynamic_block_is_not_a_keyword() {
        let doc = parse("#+BEGIN: my-fun\nBody\n#+END:");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+KEYWORD: value\n ");
        let [keyword] = exactly(elements!(&doc, E::Keyword { .. }));
        assert_eq!(keyword.span.end, 18);
    }
}

// diary-sexp-parser
mod diary_sexp_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn anniversary() {
        let doc = parse("%%(org-anniversary 1956  5 14)(2) Arthur Dent is %d years old");
        assert_eq!(elements!(&doc, E::DiarySexp(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_indentation() {
        let doc = parse(" %%(org-bbdb-anniversaries)");
        assert!(elements!(&doc, E::DiarySexp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("%%(org-bbdb-anniversaries)\n ");
        let [diary_sexp] = exactly(elements!(&doc, E::DiarySexp(_)));
        assert_eq!(diary_sexp.span.end, 28);
    }
}

// drawer-parser
mod drawer_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse(":TEST:\nText\n:END:");
        assert_eq!(elements!(&doc, E::Drawer { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse(":TEST:");
        assert!(elements!(&doc, E::Drawer { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn orphan_end() {
        let doc = parse(":END:");
        assert!(elements!(&doc, E::Drawer { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse(":TEST:\nC\n:END:\n ");
        let [drawer] = exactly(elements!(&doc, E::Drawer { .. }));
        assert_eq!(drawer.span.end, 16);
    }
}

// node-property
mod node_property {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:abc: value\n:END:");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.key, "abc");
        assert_eq!(node_property.value, "value");
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse(":PROPERTIES:\n:abc: value\n:END:");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.key, "abc");
        assert_eq!(node_property.value, "value");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trims_trailing_space() {
        let doc = parse("* H\n:PROPERTIES:\n:abc: value  \n:END:");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.value, "value");
    }

    #[test]
    #[ignore = "parser pending"]
    fn outside_drawer() {
        let doc = parse(":abc: value");
        assert!(nodes!(&doc, Node::Property).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_second_value() {
        let doc = parse("* H\n:PROPERTIES:\n:foo: value\n:bar:\n:END:");
        let [first, second] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(first.key, "foo");
        assert_eq!(first.value, "value");
        assert_eq!(second.key, "bar");
        assert_eq!(second.value, "");
    }
}

// property-drawer-parser
mod property_drawer_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:prop: value\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_deadline() {
        let doc = parse("* H\nDEADLINE: <2014-03-04 tue.>\n:PROPERTIES:\n:prop: value\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse(":PROPERTIES:\n:prop: value\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_comments() {
        let doc = parse("# C\n# C\n:PROPERTIES:\n:prop: value\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_comments_and_blanks() {
        let doc = parse("\n  \t\n# C\n# C\n  \n\n\n:PROPERTIES:\n:prop: value\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_leading_blank() {
        let doc = parse("\n:PROPERTIES:\n:prop: value\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_value() {
        let doc = parse("* H\n:PROPERTIES:\n:prop:\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_drawer() {
        let doc = parse("* H\n:PROPERTIES:\n:END:");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("* H\n:PROPERTIES:\n:prop: value");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_paragraph() {
        let doc = parse("* H\nParagraph\n:PROPERTIES:\n:prop: value\n:END:");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_paragraph_with_non_property() {
        let doc = parse("* H\nParagraph\n:PROPERTIES:\nparagraph\n:END:");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_heading() {
        let doc = parse("* H\n\n:PROPERTIES:\n:prop: value\n:END:");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("* H\n:PROPERTIES:\n:END:\n ");
        let [property_drawer] = exactly(elements!(&doc, E::PropertyDrawer(_)));
        assert_eq!(property_drawer.span.end, 24);
    }
}
