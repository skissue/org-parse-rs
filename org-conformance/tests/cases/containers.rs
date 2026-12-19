// SPDX-License-Identifier: GPL-3.0-or-later

// item-parser
mod item_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bullet() {
        let doc = parse("- item");
        assert_eq!(doc.items.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn explicit_counter() {
        let doc = parse("6. [@6] item");
        let [item] = exactly(&doc.items);
        assert_eq!(item.counter, Some(6));
    }

    #[test]
    #[ignore = "parser pending"]
    fn description_tag() {
        let doc = parse("- tag :: description");
        let [item] = exactly(&doc.items);
        assert_eq!(item.tag, [Inline::Text("tag".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn numbered_item_has_no_tag() {
        let doc = parse("1. tag :: description");
        let [item] = exactly(&doc.items);
        assert!(item.tag.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_checkboxes() {
        let doc = parse("\n- [-] item 1\n  - [X] item 1.1\n  - [ ] item 1.2");
        let [first, second, third] = exactly(&doc.items);
        assert_eq!(first.checkbox.as_deref(), Some("trans"));
        assert_eq!(second.checkbox.as_deref(), Some("on"));
        assert_eq!(third.checkbox.as_deref(), Some("off"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_dash_is_text() {
        let doc = parse("- - item");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.contents, [Inline::Text("- item".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn contains_source_block() {
        let doc = parse("- item\n  #+begin_src emacs-lisp\n(+ 1 1)\n  #+end_src");
        let [item] = exactly(&doc.items);
        assert_eq!(item.end, 51);
    }

    #[test]
    #[ignore = "parser pending"]
    fn body_on_same_line() {
        let doc = parse("- A");
        let [item] = exactly(&doc.items);
        assert_eq!(item.pre_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn body_on_next_line() {
        let doc = parse("-\n  A");
        let [item] = exactly(&doc.items);
        assert_eq!(item.pre_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_line_before_body() {
        let doc = parse("-\n\n  A");
        let [item] = exactly(&doc.items);
        assert_eq!(item.pre_blank, 2);
    }

    #[test]
    #[ignore = "parser pending"]
    fn list_owns_trailing_blank() {
        let doc = parse("- A\n\n- B\n\nEnd list");
        let [_, second] = exactly(&doc.items);
        assert_eq!(second.post_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_list_owns_trailing_blank() {
        let doc = parse("- A\n\n  - B\n\n  - C\n\n  End sub-list");
        let [_, _, third] = exactly(&doc.items);
        assert_eq!(third.post_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn uneven_indentation() {
        let doc = parse("1. foo\n   1. bar\n  2.  baz\n\n2. lorem\nipsum");
        let [_, _, third, _] = exactly(&doc.items);
        assert_eq!(third.post_blank, 0);
    }
}

// plain-list-parser
mod plain_list_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_item() {
        let doc = parse("- item");
        assert_eq!(doc.plain_lists.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("- A\n\n- B\n\nEnd list");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_trailing_blank() {
        let doc = parse("- A\n\n  - B\n\n  - C\n\n  End sub-list");
        let [_, second] = exactly(&doc.plain_lists);
        assert_eq!(second.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_end_offsets() {
        let doc = parse("\n- outer\n  - inner\n\nOutside list");
        let [first, second] = exactly(&doc.plain_lists);
        assert_eq!(first.end, 20);
        assert_eq!(second.end, 19);
    }

    #[test]
    #[ignore = "parser pending"]
    fn whitespace_only_tail() {
        let doc = parse("- list\n   \n   ");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.end, 14);
    }

    #[test]
    #[ignore = "parser pending"]
    fn ends_before_headline() {
        let doc = parse("- list\n* Headline\n");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.end, 7);
    }
}

// table-parser
mod table_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_cell() {
        let doc = parse("| a |");
        assert_eq!(doc.tables.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase_formula() {
        let doc = parse("| a |\n#+tblfm: test");
        let [table] = exactly(&doc.tables);
        assert_eq!(table.formulas, ["test"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn formulas_in_reverse_order() {
        let doc = parse("| a |\n#+TBLFM: test1\n#+TBLFM: test2");
        let [table] = exactly(&doc.tables);
        assert_eq!(table.formulas, ["test2", "test1"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("| a |\n ");
        let [table] = exactly(&doc.tables);
        assert_eq!(table.end, 7);
    }
}

// table-cell-parser
mod table_cell_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn closed() {
        let doc = parse("| a |");
        assert_eq!(doc.table_cells.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn open_at_end_of_line() {
        let doc = parse("| a ");
        assert_eq!(doc.table_cells.len(), 1);
    }
}

// table-row-parser
mod table_row_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn standard_then_rule() {
        let doc = parse("| a |\n|---|");
        let [first, second] = exactly(&doc.table_rows);
        assert_eq!(first.kind, "standard");
        assert_eq!(second.kind, "rule");
    }
}

// footnote-definition-parser
mod footnote_definition_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn simple() {
        let doc = parse("[fn:1] Definition");
        assert_eq!(doc.footnote_definitions.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn includes_table() {
        let doc = parse("[fn:1] Definition\n\n| a | b |");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.end, 28);
    }

    #[test]
    #[ignore = "parser pending"]
    fn excludes_trailing_blanks_from_contents() {
        let doc = parse("[fn:1] Definition\n\n\n");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.contents_end, Some(18));
        assert_eq!(footnote_definition.end, 20);
    }

    #[test]
    #[ignore = "parser pending"]
    fn dash_after_label_is_text() {
        let doc = parse("[fn:1] - no item");
        assert_eq!(doc.footnote_definitions.len(), 1);
        assert!(doc.items.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented_body_after_blank() {
        let doc = parse("[fn:1]\n\n  Body");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.contents_begin, Some(8));
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("[fn:1] Definition\n ");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.end, 19);
    }

    #[test]
    #[ignore = "parser pending"]
    fn accepts_affiliated_attribute() {
        let doc = parse("#+attr_latex: :offset 0in\n[fn:1] A footnote.");
        assert_eq!(doc.footnote_definitions.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn next_attribute_starts_new_definition() {
        let doc = parse("[fn:1] 1\n\n#+attr_latex: :offset 0in\n[fn:2] 2");
        let [first, second] = exactly(&doc.footnote_definitions);
        assert_eq!(first.end, 10);
        assert_eq!(second.begin, 10);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_body() {
        let doc = parse("[fn:1]\n\n");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.contents_begin, None);
        assert_eq!(footnote_definition.contents_end, None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn body_on_same_line() {
        let doc = parse("[fn:1] A");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.pre_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn body_on_next_line() {
        let doc = parse("[fn:1]\nA");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.pre_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_before_body() {
        let doc = parse("[fn:1]\n\nA");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.pre_blank, 2);
    }
}

// footnote-reference-parser
mod footnote_reference_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn labeled() {
        let doc = parse("Text[fn:label]");
        assert_eq!(doc.footnote_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_inline() {
        let doc = parse("Text[fn:test:def]");
        assert_eq!(doc.footnote_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_inline() {
        let doc = parse("Text[fn::def]");
        assert_eq!(doc.footnote_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_paren() {
        let doc = parse("Text[fn::(def]");
        assert_eq!(doc.footnote_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_quote() {
        let doc = parse("Text[fn::\"def]");
        assert_eq!(doc.footnote_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested() {
        let doc = parse("Text[fn::def [fn:label]]");
        let [_, second] = exactly(&doc.footnote_references);
        assert_eq!(second.parent, Kind::FootnoteReference);
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent() {
        let doc = parse("Text[fn:label1][fn:label2]");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.parent, Kind::Paragraph);
        assert_eq!(second.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_close_bracket() {
        let doc = parse("Text[fn:label");
        assert!(doc.footnote_references.is_empty());
    }
}
