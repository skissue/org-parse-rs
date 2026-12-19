// SPDX-License-Identifier: GPL-3.0-or-later

// cache-map
mod cache_map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn drawer_before_sibling_headline() {
        let doc = parse("* headline\n:DRAWER:\nparagraph\n:END:\n* headline 2");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.children, [Kind::Paragraph]);
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Section]);
        assert!(second.children.is_empty());
        let [root] = exactly(&doc.roots);
        assert_eq!(root.children, [Kind::Headline, Kind::Headline]);
        let [section] = exactly(&doc.sections);
        assert_eq!(section.children, [Kind::Drawer]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_at_document_end() {
        let doc = parse("* headline\n:DRAWER:\nparagraph\n:END:");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.children, [Kind::Paragraph]);
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.children, [Kind::Section]);
        let [root] = exactly(&doc.roots);
        assert_eq!(root.children, [Kind::Headline]);
        let [section] = exactly(&doc.sections);
        assert_eq!(section.children, [Kind::Drawer]);
    }
}

// cache
mod cache {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn third_paragraph_offset() {
        let doc = parse("addpara1\n\npara2\n\npara3");
        let [_, _, third] = exactly(&doc.paragraphs);
        assert_eq!(third.begin, 17);
        assert_eq!(third.end, 22);
    }

    #[test]
    #[ignore = "parser pending"]
    fn centered_paragraphs() {
        let doc = parse("#+BEGIN_CENTER\nPara1\n\nPara2 \n\nPara3\n#+END_CENTER");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.begin, 0);
        assert_eq!(center_block.end, 48);
        let [_, second, _] = exactly(&doc.paragraphs);
        assert_eq!(second.parent, Kind::CenterBlock);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_item() {
        let doc = parse("- item\n\n  para1\n  para2");
        let [_, second] = exactly(&doc.paragraphs);
        assert_eq!(second.parent, Kind::Item);
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_row_in_item() {
        let doc =
            parse("#+begin_center\nP0\n\n- item\n\n  P1\n  | a | b |\n  | c | d |\n#+end_center");
        let [_, second] = exactly(&doc.table_rows);
        assert_eq!(second.parent, Kind::Table);
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_in_item() {
        let doc = parse("#+begin_center\nP0\n\n- item\n\n  P1\n  | a | b |\n#+end_center");
        let [table] = exactly(&doc.tables);
        assert_eq!(table.parent, Kind::Item);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_list() {
        let doc = parse("- Top\n\n  Para\n  - item");
        let [first, _] = exactly(&doc.items);
        assert_eq!(
            first.children,
            [Kind::Paragraph, Kind::Paragraph, Kind::PlainList]
        );
        let [first, second] = exactly(&doc.plain_lists);
        assert_eq!(first.children, [Kind::Item]);
        assert_eq!(second.children, [Kind::Item]);
        assert_eq!(second.parent, Kind::Item);
    }

    #[test]
    #[ignore = "parser pending"]
    fn merged_paragraph() {
        let doc = parse("para1\nmerge\npara2");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.begin, 0);
        assert_eq!(paragraph.end, 17);
    }

    #[test]
    #[ignore = "parser pending"]
    fn joined_fixed_width_lines() {
        let doc = parse(": fixed-width\n: not-fixed-width");
        let [fixed_width_block] = exactly(&doc.fixed_width_blocks);
        assert_eq!(fixed_width_block.begin, 0);
        assert_eq!(fixed_width_block.end, 31);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_after_drawer() {
        let doc = parse(":DRAWER:\ntest\n:END:\n #\nParagraph");
        assert_eq!(doc.comments.len(), 1);
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.post_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_drawer() {
        let doc = parse(":DRAWER:\ntest\n:END:\n \nParagraph");
        assert!(doc.comments.is_empty());
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_contains_no_paragraphs() {
        let doc = parse("#+BEGIN_EXAMPLE\nPara1\n\nPara2\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.value, "Para1\n\nPara2\n");
        assert!(doc.paragraphs.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_ends_before_example_closes() {
        let doc = parse(":DRAWER:\nP1\n#+BEGIN_EXAMPLE\n:END:\n#+END_EXAMPLE");
        assert!(doc.example_blocks.is_empty());
        let [first, _] = exactly(&doc.paragraphs);
        assert_eq!(first.end, 28);
        assert_eq!(first.parent, Kind::Drawer);
    }

    #[test]
    #[ignore = "parser pending"]
    fn orphan_example_end_in_drawer() {
        let doc = parse(":DRAWER:\nP1\n\nP2\n#+END_EXAMPLE\n:END:");
        let [_, second] = exactly(&doc.paragraphs);
        assert_eq!(
            second.contents,
            [
                Inline::Text("P2\n#+END".into()),
                Inline::Object(Kind::Subscript),
                Inline::Text("\n".into())
            ]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_inside_drawer() {
        let doc = parse(":DRAWER:\nP1\n#+BEGIN_EXAMPLE\nP2\n#+END_EXAMPLE\n:END:");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.parent, Kind::Drawer);
        assert_eq!(example_block.value, "P2\n");
    }

    #[test]
    #[ignore = "parser pending"]
    fn stars_after_text() {
        let doc = parse("* H1\nP1\nBlah*H2\n");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn stars_after_paragraph() {
        let doc = parse("* H1\nP1*H2\n");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented_comment() {
        let doc = parse("Paragraph.\n # comment");
        assert_eq!(doc.comments.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_space_after_hash() {
        let doc = parse("Paragraph.\n #not comment anymore comment");
        assert!(doc.comments.is_empty());
        assert_eq!(doc.paragraphs.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_headline_offset() {
        let doc = parse("* H1\nP1\nBlah\n* H2\n");
        let [_, second] = exactly(&doc.headlines);
        assert_eq!(second.begin, 13);
    }

    #[test]
    #[ignore = "parser pending"]
    fn appended_property() {
        let doc = parse("* H\n:PROPERTIES:\n:A: 1\n:A+:\n:END:");
        let [first, second] = exactly(&doc.node_properties);
        assert_eq!(first.key, "A");
        assert_eq!(second.key, "A+");
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_without_leading_blank() {
        let doc = parse(":LOGBOOK:\nParagraph.\n:END:\n");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.contents_begin, Some(10));
        assert_eq!(drawer.pre_blank, 0);
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_with_leading_blank() {
        let doc = parse(":LOGBOOK:\n\nParagraph.\n:END:\n");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.contents_begin, Some(11));
        assert_eq!(drawer.pre_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn center_block_after_blanks() {
        let doc = parse("Paragraph\n\n\n  \n\n#+begin_center\ncontents\n#+end_center");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.end, 52);
        let [_, second] = exactly(&doc.paragraphs);
        assert_eq!(second.parent, Kind::CenterBlock);
    }
}

// cache-affiliated
mod cache_affiliated {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn blank_separates_keywords() {
        let doc = parse("\n#+caption: test\n#+name: test\n\nline");
        assert_eq!(doc.keywords.len(), 2);
    }

    #[test]
    #[ignore = "parser pending"]
    fn attaches_keywords_to_paragraph() {
        let doc = parse("\n#+caption: test\n#+name: test\n1\nline");
        assert!(doc.keywords.is_empty());
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.begin, 1);
        assert_eq!(paragraph.name.as_deref(), Some("test"));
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
        let [first, second] = exactly(&doc.tables);
        assert_eq!(first.parent, Kind::Item);
        assert_eq!(second.parent, Kind::CenterBlock);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unindented_row_moves_to_section() {
        let doc = parse("\n- item 1\n\n  | a | b |\n| c | d |\n#+end_center");
        let [first, second] = exactly(&doc.tables);
        assert_eq!(first.parent, Kind::Item);
        assert_eq!(second.parent, Kind::Section);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_blanks_end_list_before_table() {
        let doc = parse("\n- item 1\n\n\n  | a | b |\n| c | d |\n#+end_center");
        let [table] = exactly(&doc.tables);
        assert_eq!(table.children, [Kind::TableRow, Kind::TableRow]);
        assert_eq!(table.parent, Kind::Section);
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
        let [first, _, _, _, fifth, _] = exactly(&doc.headlines);
        assert_eq!(first.end, 115);
        assert_eq!(fifth.begin, 115);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_lines_after_properties() {
        let doc = parse(
            "\n* Heading\nAliquam erat volutpat.\n\n*** Subheading\n** Another\n** Final\n:PROPERTIES:\n:ID: some\n:CATEOGORY: cat\n:END:\n\n\n* Heading 2\n** End\n",
        );
        let [first, _, _, _, fifth, _] = exactly(&doc.headlines);
        assert_eq!(first.end, 117);
        assert_eq!(fifth.begin, 117);
    }

    #[test]
    #[ignore = "parser pending"]
    fn skipped_levels_and_trailing_paragraph() {
        let doc = parse(
            "\n* Heading\n*** Sub-heading\n** Another\n*** 1\n***** 2\n** 3\n Aenean in sem ac leo mollis blandit.\n\n\n\n\nTest\n",
        );
        let [first, _, _, _, _, _] = exactly(&doc.headlines);
        assert_eq!(first.end, 104);
    }

    #[test]
    #[ignore = "parser pending"]
    fn last_heading_without_newline() {
        let doc = parse("\n* Heading\n*** Sub-heading\n* heading 2");
        let [_, _, third] = exactly(&doc.headlines);
        assert_eq!(third.end, 38);
    }

    #[test]
    #[ignore = "parser pending"]
    fn indented_text_stays_in_heading() {
        let doc = parse("\n* Heading\n*** Sub-heading\n heading 2");
        let [first, _] = exactly(&doc.headlines);
        assert_eq!(first.end, 37);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_sibling_levels() {
        let doc = parse(
            "\n* Heading\n*** Sub-heading\n** heading 2\n*** Sub-heading 2\n*** Sub-heading 3\n",
        );
        let [first, _, third, fourth, fifth] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Headline, Kind::Headline]);
        assert_eq!(third.children, [Kind::Headline, Kind::Headline]);
        assert_eq!(third.level, 2);
        assert_eq!(fourth.level, 3);
        assert_eq!(fourth.parent, Kind::Headline);
        assert_eq!(fifth.level, 3);
    }

    #[test]
    #[ignore = "parser pending"]
    fn incomplete_drawer_is_text() {
        let doc = parse("blah\n:DRAWER:\n");
        assert!(doc.drawers.is_empty());
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.end, 14);
    }

    #[test]
    #[ignore = "parser pending"]
    fn embedded_stars_are_text() {
        let doc = parse("\n* 1\n** 1-1\na\nFOO** 1-2\na\n");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Headline]);
        assert_eq!(second.children, [Kind::Section]);
        assert_eq!(second.title, [Inline::Text("1-1".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn newline_restores_subheading() {
        let doc = parse("\n* 1\n** 1-1\na\nFOO\n** 1-2\na\n");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Headline, Kind::Headline]);
        assert_eq!(first.title, [Inline::Text("1".into())]);
        assert_eq!(second.title, [Inline::Text("1-1".into())]);
        assert_eq!(third.title, [Inline::Text("1-2".into())]);
    }
}
