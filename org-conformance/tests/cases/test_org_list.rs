// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-list/list-ending
mod list_ending {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_blank_lines() {
        let doc = parse("- item\n\n\n  Text");
        let [item] = exactly(items(&doc));
        assert_eq!(item.span.end, 7);
        let [first_parent, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(first_parent, Node::Item(_)));
        assert!(matches!(second_parent, Node::Section(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn unindented_text() {
        let doc = parse("- item\nText");
        let [item] = exactly(items(&doc));
        assert_eq!(item.span.end, 7);
        let [first_parent, second_parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(first_parent, Node::Item(_)));
        assert!(matches!(second_parent, Node::Section(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn unindented_content_inside_quote() {
        let doc = parse("- item\n  #+begin_quote\n\n\nText at column 0\n  #+end_quote\n Text");
        let [item] = exactly(items(&doc));
        assert_eq!(item.span.end, 61);
        let [
            (_, first_parent),
            (_, second_parent),
            (_, third_parent),
            (fourth, fourth_parent),
        ] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::Paragraph(_), .. }), parent) => (node, parent)),
        );
        assert!(matches!(first_parent, Node::Item(_)));
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::QuoteBlock(_),
                ..
            })
        ));
        assert!(matches!(
            third_parent,
            Node::Element(Element {
                kind: E::QuoteBlock(_),
                ..
            })
        ));
        assert_eq!(fourth.span.start, 56);
        assert!(matches!(fourth_parent, Node::Item(_)));
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::QuoteBlock(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Item(_)));
    }
}

// test-org-list/at-radio-list-p
mod at_radio_list_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_item() {
        let doc = parse("#+attr_org: :radio t\n- foo");
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(attributes(plain_list, "org"), [":radio t"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_items() {
        let doc = parse("#+attr_org: :radio t\n- foo\n- bar");
        let [(items, plain_list)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PlainList { items, .. }, .. }), _) => (items, node)),
        );
        assert_eq!(attributes(plain_list, "org"), [":radio t"]);
        assert_eq!(items.len(), 2);
    }

    #[test]
    #[ignore = "parser pending"]
    fn uppercase_keyword() {
        let doc = parse("#+ATTR_ORG: :radio t\n- foo");
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(attributes(plain_list, "org"), [":radio t"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_radio_value() {
        let doc = parse("#+attr_org: :radio bar\n- foo");
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(attributes(plain_list, "org"), [":radio bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nil_value() {
        let doc = parse("#+attr_org: :radio nil\n- foo");
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert_eq!(attributes(plain_list, "org"), [":radio nil"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_attribute() {
        let doc = parse("- foo");
        let [plain_list] = exactly(elements!(&doc, E::PlainList { .. }));
        assert!(attributes(plain_list, "org").is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn continuation_line() {
        let doc = parse("#+attr_org: :radio t\n- foo\n  bar");
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Item(_)));
        let [(items, plain_list)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PlainList { items, .. }, .. }), _) => (items, node)),
        );
        assert_eq!(attributes(plain_list, "org"), [":radio t"]);
        assert_eq!(items.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn attribute_belongs_to_example() {
        let doc = parse("#+attr_org: :radio t\n#+begin_example\n- foo\n#+end_example");
        let [example_block] = exactly(elements!(&doc, E::ExampleBlock { .. }));
        assert_eq!(attributes(example_block, "org"), [":radio t"]);
        assert!(elements!(&doc, E::PlainList { .. }).is_empty());
    }
}
