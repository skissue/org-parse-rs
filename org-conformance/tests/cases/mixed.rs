// SPDX-License-Identifier: GPL-3.0-or-later

// copy
mod copy {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bold_contents_and_parent() {
        let doc = parse("*bold*");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.contents, [Inline::Text("bold".into())]);
        assert_eq!(bold.end, 6);
        assert_eq!(bold.parent, Kind::Paragraph);
    }
}

// timestamp-interpreter
mod timestamp_interpreter {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn diary_time() {
        let doc = parse("<%%(diary-float t 4 2) 12:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_end, None);
        assert_eq!(timestamp.hour_start, Some(12));
        assert_eq!(timestamp.minute_end, None);
        assert_eq!(timestamp.minute_start, Some(0));
        assert_eq!(timestamp.range_type.as_deref(), None);
        assert_eq!(timestamp.kind, "diary");
    }

    #[test]
    #[ignore = "parser pending"]
    fn diary_time_range() {
        let doc = parse("<%%(diary-float t 4 2) 12:00-14:01>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_end, Some(14));
        assert_eq!(timestamp.hour_start, Some(12));
        assert_eq!(timestamp.minute_end, Some(1));
        assert_eq!(timestamp.minute_start, Some(0));
        assert_eq!(timestamp.range_type.as_deref(), Some("timerange"));
        assert_eq!(timestamp.kind, "diary");
    }
}

// secondary-p
mod secondary_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_title() {
        let doc = parse("* Headline *object*");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.parent, Kind::Headline);
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.title,
            [Inline::Text("Headline ".into()), Inline::Object(Kind::Bold)]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_paragraph() {
        let doc = parse("Paragraph *object*");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.parent, Kind::Paragraph);
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::PlainText, Kind::Bold]);
    }
}

// map
mod map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn paragraphs_in_document_order() {
        let doc = parse("Some text \u{7}lpha\n#+BEGIN_CENTER\nSome other text\n#+END_CENTER");
        let [first, second] = exactly(&doc.paragraphs);
        assert_eq!(
            first.contents,
            [Inline::Text("Some text \u{7}lpha\n".into())]
        );
        assert_eq!(second.contents, [Inline::Text("Some other text\n".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_before_body() {
        let doc = parse("* Some \\alpha headline\n\\beta entity.");
        let [first, second] = exactly(&doc.entities);
        assert_eq!(first.name, "alpha");
        assert_eq!(first.parent, Kind::Headline);
        assert_eq!(second.name, "beta");
        assert_eq!(second.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn entity_in_center_block() {
        let doc = parse("#+BEGIN_CENTER\n\\alpha\n#+END_CENTER");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.children, [Kind::Paragraph]);
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_captions() {
        let doc = parse("#+CAPTION[a]: 1\n#+CAPTION[b]: 2\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [
                (
                    vec![Inline::Text("1".into())],
                    vec![Inline::Text("a".into())]
                ),
                (
                    vec![Inline::Text("2".into())],
                    vec![Inline::Text("b".into())]
                )
            ]
        );
    }
}

// ast-map
mod ast_map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn sibling_headlines() {
        let doc = parse("* H1\n* H2");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.raw_value, "H2");
    }
}

// at-point
mod at_point {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_in_center_block() {
        let doc = parse("#+BEGIN_CENTER\nA\n#+END_CENTER");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.parent, Kind::CenterBlock);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_between_headlines() {
        let doc = parse("* H1\n  \n* H2\n");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.end, 8);
        assert_eq!(first.title, [Inline::Text("H1".into())]);
        assert_eq!(second.begin, 8);
        assert!(doc.sections.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_row() {
        let doc = parse("| a | b |");
        let [table] = exactly(&doc.tables);
        assert_eq!(table.begin, 0);
        assert_eq!(table.children, [Kind::TableRow]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn list_item() {
        let doc = parse("- item");
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.begin, 0);
        assert_eq!(plain_list.children, [Kind::Item]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn center_block_content_end() {
        let doc = parse("#+BEGIN_CENTER\nParagraph\n#+END_CENTER");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.contents_end, Some(25));
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.end, 25);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_between_items() {
        let doc = parse("- Para1\n\n- Para2");
        let [first, second] = exactly(&doc.items);
        assert_eq!(first.end, 9);
        assert_eq!(first.post_blank, 1);
        assert_eq!(second.begin, 9);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_list() {
        let doc = parse("- Para1\n- Para2\n\nPara3");
        let [_, second] = exactly(&doc.items);
        assert_eq!(second.end, 16);
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.end, 17);
        assert_eq!(plain_list.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_after_list_in_subtree() {
        let doc = parse("* Headline\n- Para1\n- Para2\n\nPara3\n* Another headline");
        let [_, second] = exactly(&doc.items);
        assert_eq!(second.end, 27);
        let [plain_list] = exactly(&doc.plain_lists);
        assert_eq!(plain_list.end, 28);
        assert_eq!(plain_list.post_blank, 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_in_item() {
        let doc = parse("- a");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.end, 3);
        assert_eq!(paragraph.parent, Kind::Item);
    }

    #[test]
    #[ignore = "parser pending"]
    fn list_in_nested_block() {
        let doc = parse("- outer\n  #+begin_center\n  - inner\n  #+end_center");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.parent, Kind::Item);
        let [first, second] = exactly(&doc.plain_lists);
        assert_eq!(first.parent, Kind::Section);
        assert_eq!(second.parent, Kind::CenterBlock);
    }

    #[test]
    #[ignore = "parser pending"]
    fn final_newline() {
        let doc = parse("* H\n");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.end, 4);
    }

    #[test]
    #[ignore = "parser pending"]
    fn drawer_offsets() {
        let doc = parse(":DRAWER:\ntest\n:END:\n");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.begin, 0);
        assert_eq!(drawer.contents_begin, Some(9));
        assert_eq!(drawer.contents_end, Some(14));
        assert_eq!(drawer.end, 20);
    }
}

// context
mod context {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn underline_in_bold() {
        let doc = parse("Some *text with _underline_ text*");
        let [underline] = exactly(&doc.underline_spans);
        assert_eq!(underline.parent, Kind::Bold);
    }

    #[test]
    #[ignore = "parser pending"]
    fn underline_in_title() {
        let doc = parse("* Headline _with_ underlining");
        let [underline] = exactly(&doc.underline_spans);
        assert_eq!(underline.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn timestamp_before_tags() {
        let doc = parse("* Headline <2020-04-01>        :tag1:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag1"]);
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.end, 23);
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_in_cell() {
        let doc = parse("| a | {{{macro}}} |");
        let [macro_call] = exactly(&doc.macro_calls);
        assert_eq!(macro_call.parent, Kind::TableCell);
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_after_cell_text() {
        let doc = parse("| a | b {{{macro}}} |");
        let [_, second] = exactly(&doc.table_cells);
        assert_eq!(second.children, [Kind::PlainText, Kind::Macro]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_item_tag_at_eof() {
        let doc = parse("- *bold* ::");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.end, 8);
        let [item] = exactly(&doc.items);
        assert_eq!(item.tag, [Inline::Object(Kind::Bold)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_item_tag_before_newline() {
        let doc = parse("- *bold* ::\n");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.end, 8);
        let [item] = exactly(&doc.items);
        assert_eq!(item.tag, [Inline::Object(Kind::Bold)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rule_row_has_no_cells() {
        let doc = parse("| a | b |\n|---|---|\n| c | d |");
        let [_, second, _] = exactly(&doc.table_rows);
        assert!(second.children.is_empty());
        assert_eq!(second.kind, "rule");
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_in_table_caption() {
        let doc = parse("#+CAPTION: {{{macro}}}\n| a | b |");
        let [table] = exactly(&doc.tables);
        assert_eq!(
            table.captions,
            [(vec![Inline::Object(Kind::Macro)], vec![])]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_paragraph_caption() {
        let doc = parse("#+caption: *bold*\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(vec![Inline::Object(Kind::Bold)], vec![])]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_at_eof() {
        let doc = parse("*bold*");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.end, 6);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_paragraph() {
        let doc = parse("Some *bold* text");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn macro_touches_target() {
        let doc = parse("<<target>>{{{test}}}");
        let [macro_call] = exactly(&doc.macro_calls);
        assert_eq!(macro_call.begin, 10);
        let [target] = exactly(&doc.targets);
        assert_eq!(target.end, 10);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_title() {
        let doc = parse("* *bold*");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn open_table_cell() {
        let doc = parse("|a|b|c");
        let [_, _, third] = exactly(&doc.table_cells);
        assert_eq!(third.end, 6);
    }

    #[test]
    #[ignore = "parser pending"]
    fn link_in_inline_footnote() {
        let doc = parse("[fn::[[https://orgmode.org]]]");
        let [link] = exactly(&doc.links);
        assert_eq!(link.parent, Kind::FootnoteReference);
    }

    #[test]
    #[ignore = "parser pending"]
    fn tags_are_not_file_links() {
        let doc = parse("* Headline :file:tags:");
        assert!(doc.links.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_link_before_tags() {
        let doc = parse("* Headline :file:tags: :real:tag:");
        let [link] = exactly(&doc.links);
        assert_eq!(link.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_splits_export_snippet() {
        let doc = parse("@@latex:\n\nparagraph\n\n@@");
        assert!(doc.export_snippets.is_empty());
    }
}

// lineage
mod lineage {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn nested_bold_ancestors() {
        let doc = parse("* H1\n** H2\n#+BEGIN_CENTER\n*bold*\n#+END_CENTER");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.parent, Kind::Paragraph);
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.parent, Kind::Section);
        assert!(doc.example_blocks.is_empty());
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.parent, Kind::OrgData);
        assert_eq!(second.parent, Kind::Headline);
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.parent, Kind::CenterBlock);
        let [section] = exactly(&doc.sections);
        assert_eq!(section.parent, Kind::Headline);
    }
}

// lineage-map
mod lineage_map {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn nested_bold_children() {
        let doc = parse("* H1\n** H2\n#+BEGIN_CENTER\n*bold*\n#+END_CENTER");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.children, [Kind::Paragraph]);
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Headline]);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.children, [Kind::Section]);
        assert_eq!(second.raw_value, "H2");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::Bold, Kind::PlainText]);
        let [section] = exactly(&doc.sections);
        assert_eq!(section.children, [Kind::CenterBlock]);
    }
}
