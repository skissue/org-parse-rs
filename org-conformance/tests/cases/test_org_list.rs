// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-list/list-ending
mod list_ending {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_blank_lines() {
        let doc = parse("- item\n\n\n  Text");
        let [item] = exactly(&doc.items);
        assert_eq!(item.end, 7);
        let [first, second] = exactly(&doc.paragraphs);
        assert_eq!(first.parent, Kind::Item);
        assert_eq!(second.parent, Kind::Section);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unindented_text() {
        let doc = parse("- item\nText");
        let [item] = exactly(&doc.items);
        assert_eq!(item.end, 7);
        let [first, second] = exactly(&doc.paragraphs);
        assert_eq!(first.parent, Kind::Item);
        assert_eq!(second.parent, Kind::Section);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unindented_content_inside_quote() {
        let doc = parse("- item\n  #+begin_quote\n\n\nText at column 0\n  #+end_quote\n Text");
        let [item] = exactly(&doc.items);
        assert_eq!(item.end, 61);
        let [first, second, third, fourth] = exactly(&doc.paragraphs);
        assert_eq!(first.parent, Kind::Item);
        assert_eq!(second.parent, Kind::QuoteBlock);
        assert_eq!(third.parent, Kind::QuoteBlock);
        assert_eq!(fourth.begin, 56);
        assert_eq!(fourth.parent, Kind::Item);
        let [quote_block] = exactly(&doc.quote_blocks);
        assert_eq!(quote_block.parent, Kind::Item);
    }
}

// test-org-list/at-radio-list-p
mod at_radio_list_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_item() {
        let doc = parse("#+attr_org: :radio t\n- foo");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.attr_org, [":radio t"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_items() {
        let doc = parse("#+attr_org: :radio t\n- foo\n- bar");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.attr_org, [":radio t"]);
        assert_eq!(plain_list.children, [Kind::Item, Kind::Item]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn uppercase_keyword() {
        let doc = parse("#+ATTR_ORG: :radio t\n- foo");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.attr_org, [":radio t"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_radio_value() {
        let doc = parse("#+attr_org: :radio bar\n- foo");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.attr_org, [":radio bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nil_value() {
        let doc = parse("#+attr_org: :radio nil\n- foo");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.attr_org, [":radio nil"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_attribute() {
        let doc = parse("- foo");
        let [plain_list] = exactly(&doc.plain_lists);
        assert!(plain_list.attr_org.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn continuation_line() {
        let doc = parse("#+attr_org: :radio t\n- foo\n  bar");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.parent, Kind::Item);
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.attr_org, [":radio t"]);
        assert_eq!(plain_list.children, [Kind::Item]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn attribute_belongs_to_example() {
        let doc = parse("#+attr_org: :radio t\n#+begin_example\n- foo\n#+end_example");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.attr_org, [":radio t"]);
        assert!(doc.plain_lists.is_empty());
    }
}
