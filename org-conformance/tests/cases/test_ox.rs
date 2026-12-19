// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-export/export-block
mod export_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn backend_and_body() {
        let doc = parse("#+BEGIN_EXPORT backend\nSuccess!\n#+END_EXPORT");
        let [export_block] = exactly(&doc.export_blocks);
        assert_eq!(export_block.kind.as_deref(), Some("BACKEND"));
        assert_eq!(export_block.value, "Success!\n");
    }
}

// test-org-export/export-snippet
mod export_snippet {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_snippets() {
        let doc = parse("@@test:A@@@@t:B@@");
        let [first, second] = exactly(&doc.export_snippets);
        assert_eq!(first.backend, "test");
        assert_eq!(first.value, "A");
        assert_eq!(second.backend, "t");
        assert_eq!(second.value, "B");
    }

    #[test]
    #[ignore = "parser pending"]
    fn consumes_trailing_space() {
        let doc = parse("begin@@test:A@@ end");
        let [export_snippet] = exactly(&doc.export_snippets);
        assert_eq!(export_snippet.post_blank, 1);
        assert_eq!(export_snippet.value, "A");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [
                Inline::Text("begin".into()),
                Inline::Object(Kind::ExportSnippet),
                Inline::Text("end".into())
            ]
        );
    }
}

// test-org-export/get-footnote-number
mod get_footnote_number {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn repeated_reference() {
        let doc = parse("Text[fn:1][fn:2][fn:1]\n\n[fn:1] Def\n[fn:2] Def");
        let [first, second] = exactly(&doc.footnote_definitions);
        assert_eq!(first.label, "1");
        assert_eq!(second.label, "2");
        let [first, second, third] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
        assert_eq!(third.label.as_deref(), Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_references() {
        let doc = parse("Text[fn::anon1][fn::anon2]");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.contents, [Inline::Text("anon1".into())]);
        assert_eq!(first.label.as_deref(), None);
        assert_eq!(second.contents, [Inline::Text("anon2".into())]);
        assert_eq!(second.label.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_references() {
        let doc = parse("Text[fn:1:A[fn:2]] [fn:3].\n\n[fn:2] B [fn:3] [fn::D].\n\n[fn:3] C.");
        let [first, second] = exactly(&doc.footnote_definitions);
        assert_eq!(first.label, "2");
        assert_eq!(second.label, "3");
        let [first, second, third, fourth, fifth] = exactly(&doc.footnote_references);
        assert_eq!(
            first.contents,
            [
                Inline::Text("A".into()),
                Inline::Object(Kind::FootnoteReference)
            ]
        );
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
        assert_eq!(second.parent, Kind::FootnoteReference);
        assert_eq!(third.label.as_deref(), Some("3"));
        assert_eq!(fourth.label.as_deref(), Some("3"));
        assert_eq!(fifth.contents, [Inline::Text("D".into())]);
        assert_eq!(fifth.label.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn across_sections() {
        let doc = parse("Text[fn:1]\n* H\nText[fn:2]\n\n[fn:1] D1\n[fn:2] D2");
        let [first, second] = exactly(&doc.footnote_definitions);
        assert_eq!(first.label, "1");
        assert_eq!(second.label, "2");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
        let [first, second] = exactly(&doc.sections);
        assert_eq!(first.parent, Kind::OrgData);
        assert_eq!(second.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_second_definition() {
        let doc = parse("Text[fn:1]\n* H\nText[fn:2]\n\n[fn:1] D1\n[fn:2]");
        let [first, second] = exactly(&doc.footnote_definitions);
        assert_eq!(first.label, "1");
        assert!(second.children.is_empty());
        assert_eq!(second.label, "2");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn reference_in_definition() {
        let doc = parse("Text[fn:1][fn:2][fn:3]\n\n[fn:1] Def[fn:3]\n[fn:2] Def\n[fn:3] Def");
        let [first, second, third] = exactly(&doc.footnote_definitions);
        assert_eq!(first.label, "1");
        assert_eq!(second.label, "2");
        assert_eq!(third.label, "3");
        let [first, second, third, fourth] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
        assert_eq!(third.label.as_deref(), Some("3"));
        assert_eq!(fourth.label.as_deref(), Some("3"));
    }
}

// test-org-export/get-footnote-definition
mod get_footnote_definition {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn named() {
        let doc = parse("Text[fn:1]\n\n[fn:1] A");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.label, "1");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
        assert_eq!(footnote_reference.kind, "standard");
        let [_, second] = exactly(&doc.paragraphs);
        assert_eq!(second.contents, [Inline::Text("A".into())]);
        assert_eq!(second.parent, Kind::FootnoteDefinition);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_definition() {
        let doc = parse("Text[fn:1]");
        assert!(doc.footnote_definitions.is_empty());
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
        assert_eq!(footnote_reference.kind, "standard");
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_inline() {
        let doc = parse("Text[fn:1:A]");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.contents, [Inline::Text("A".into())]);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
        assert_eq!(footnote_reference.kind, "inline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_inline() {
        let doc = parse("Text[fn::A]");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.contents, [Inline::Text("A".into())]);
        assert_eq!(footnote_reference.label.as_deref(), None);
        assert_eq!(footnote_reference.kind, "inline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_definition() {
        let doc = parse("Text[fn:1]\n\n[fn:1]");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert!(footnote_definition.children.is_empty());
        assert_eq!(footnote_definition.label, "1");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_named_inline() {
        let doc = parse("Text[fn:1:]");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert!(footnote_reference.contents.is_empty());
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
        assert_eq!(footnote_reference.kind, "inline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_anonymous_inline() {
        let doc = parse("Text[fn::]");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert!(footnote_reference.contents.is_empty());
        assert_eq!(footnote_reference.label.as_deref(), None);
        assert_eq!(footnote_reference.kind, "inline");
    }
}

// test-org-export/footnotes
mod footnotes {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn mixed_reference_kinds() {
        let doc = parse("Text[fn:1] [fn:label:C] [fn::D]\n\n[fn:1] A\n");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.children, [Kind::Paragraph]);
        assert_eq!(footnote_definition.label, "1");
        let [first, second, third] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(first.kind, "standard");
        assert_eq!(second.contents, [Inline::Text("C".into())]);
        assert_eq!(second.label.as_deref(), Some("label"));
        assert_eq!(second.kind, "inline");
        assert_eq!(third.contents, [Inline::Text("D".into())]);
        assert_eq!(third.label.as_deref(), None);
        assert_eq!(third.kind, "inline");
        let [_, second] = exactly(&doc.paragraphs);
        assert_eq!(second.contents, [Inline::Text("A\n".into())]);
        assert_eq!(second.parent, Kind::FootnoteDefinition);
    }

    #[test]
    #[ignore = "parser pending"]
    fn undefined_reference() {
        let doc = parse("Text[fn:1]");
        assert!(doc.footnote_definitions.is_empty());
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert!(footnote_reference.contents.is_empty());
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
    }
}

// test-org-export/inline-image-p
mod inline_image_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn custom_id_without_description() {
        let doc = parse("[[#id]]");
        let [link] = exactly(&doc.links);
        assert!(link.contents.is_empty());
        assert_eq!(link.path, "id");
        assert_eq!(link.kind, "custom-id");
    }
}

// test-org-export/insert-image-links
mod insert_image_links {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn file_path_is_description_text() {
        let doc = parse("[[https://orgmode.org][file:image.png]]");
        let [link] = exactly(&doc.links);
        assert_eq!(link.contents, [Inline::Text("file:image.png".into())]);
        assert_eq!(link.kind, "https");
    }
}

// test-org-export/table-row-group
mod table_row_group {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn header_rule() {
        let doc = parse("\n| a | b |\n|---+---|\n| 1 | 2 |");
        let [first, second, third] = exactly(&doc.table_rows);
        assert_eq!(first.kind, "standard");
        assert_eq!(second.kind, "rule");
        assert_eq!(third.kind, "standard");
    }

    #[test]
    #[ignore = "parser pending"]
    fn alignment_row() {
        let doc = parse("\n| / | < | > |\n|---|---+---|\n|   | 1 | 2 |");
        let [first, second, third] = exactly(&doc.table_rows);
        assert_eq!(first.kind, "standard");
        assert_eq!(second.kind, "rule");
        assert_eq!(third.kind, "standard");
    }

    #[test]
    #[ignore = "parser pending"]
    fn consecutive_rules() {
        let doc = parse("\n| a | b |\n|---+---|\n|---+---|\n| 1 | 2 |");
        let [first, second, third, fourth] = exactly(&doc.table_rows);
        assert_eq!(first.kind, "standard");
        assert_eq!(second.kind, "rule");
        assert_eq!(third.kind, "rule");
        assert_eq!(fourth.kind, "standard");
    }
}

// test-org-export/get-table-cell-at
mod get_table_cell_at {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn alignment_and_empty_cells() {
        let doc = parse("\n| / | <> |\n|   | a  |\n|---+----|\n|   | b  |");
        let [first, second, third, fourth, fifth, sixth] = exactly(&doc.table_cells);
        assert_eq!(first.contents, [Inline::Text("/".into())]);
        assert_eq!(second.contents, [Inline::Text("<>".into())]);
        assert!(third.contents.is_empty());
        assert_eq!(fourth.contents, [Inline::Text("a".into())]);
        assert!(fifth.contents.is_empty());
        assert_eq!(sixth.contents, [Inline::Text("b".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_cell() {
        let doc = parse("| a |");
        let [table_cell] = exactly(&doc.table_cells);
        assert_eq!(table_cell.contents, [Inline::Text("a".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn slash_cell() {
        let doc = parse("| / |");
        let [table_cell] = exactly(&doc.table_cells);
        assert_eq!(table_cell.contents, [Inline::Text("/".into())]);
    }
}

// test-org-export/get-optional-title
mod get_optional_title {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn alternative_title_property() {
        let doc = parse("* Headline\n:PROPERTIES:\n:ALT_TITLE: opt\n:END:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("ALT_TITLE").map(String::as_str),
            Some("opt")
        );
        assert_eq!(headline.title, [Inline::Text("Headline".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn absent_property() {
        let doc = parse("* Headline");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("ALT_TITLE").map(String::as_str),
            None
        );
        assert_eq!(headline.title, [Inline::Text("Headline".into())]);
    }
}

// test-org-export/get-tags
mod get_tags {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("* Headline :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn ignore_tag() {
        let doc = parse("* Headline :ignore:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["ignore"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse("* Headline :tag:\n** Sub-heading");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.tags, ["tag"]);
        assert_eq!(second.parent, Kind::Headline);
        assert!(second.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_tags_separate() {
        let doc = parse("#+FILETAGS: :a:b:\n* Headline :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag"]);
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "FILETAGS");
        assert_eq!(keyword.value, ":a:b:");
    }
}

// test-org-export/get-node-property
mod get_node_property {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn trims_value() {
        let doc = parse("* Headline\n  :PROPERTIES:\n  :prop:     value\n  :END:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("PROP").map(String::as_str),
            Some("value")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse(
            "* Parent\n  :PROPERTIES:\n  :prop:     value\n  :END:\n** Headline\n   Paragraph",
        );
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(
            first.properties.get("PROP").map(String::as_str),
            Some("value")
        );
        assert_eq!(second.properties.get("PROP").map(String::as_str), None);
        assert_eq!(second.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_and_heading_are_distinct() {
        let doc = parse("Paragraph\n* Headline\n  :PROPERTIES:\n  :prop:     value\n  :END:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("PROP").map(String::as_str),
            Some("value")
        );
        let [root] = exactly(&doc.roots);
        assert_eq!(root.properties.get("PROP").map(String::as_str), None);
        assert_eq!(root.children, [Kind::Section, Kind::Headline]);
    }
}

// test-org-export/read-attribute
mod read_attribute {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn key_value_pairs() {
        let doc = parse("#+ATTR_HTML: :a 1 :b 2\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_html, [":a 1 :b 2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn absent() {
        let doc = parse("Paragraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert!(paragraph.attr_html.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn literal_nil() {
        let doc = parse("#+ATTR_HTML: :a nil :b nil\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_html, [":a nil :b nil"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn keys_without_values() {
        let doc = parse("#+ATTR_HTML: :a :b\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_html, [":a :b"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_quoted_string() {
        let doc = parse("#+ATTR_HTML: :a \"\"\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_html, [":a \"\""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_quotes() {
        let doc = parse("#+ATTR_HTML: :a \"\"\"\"\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_html, [":a \"\"\"\""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_word() {
        let doc = parse("#+ATTR_HTML: ignore :a 1\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_html, ["ignore :a 1"]);
    }
}

// test-org-export/get-caption
mod get_caption {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn long_and_short() {
        let doc = parse("#+CAPTION[s]: l\nPara");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(
                vec![Inline::Text("l".into())],
                vec![Inline::Text("s".into())]
            )]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_captions() {
        let doc = parse("#+CAPTION: a\n#+CAPTION: b\nPara");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [
                (vec![Inline::Text("a".into())], vec![]),
                (vec![Inline::Text("b".into())], vec![])
            ]
        );
    }
}

// test-org-export/resolve-radio-link
mod resolve_radio_link {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn literal() {
        let doc = parse_with("<<<radio>>> radio", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.value, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn case_insensitive() {
        let doc = parse_with("<<<RADIO>>> radio", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.value, "RADIO");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_entity() {
        let doc = parse_with(r"<<<radio \alpha>>> radio \alpha", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, r"radio \alpha");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.children, [Kind::PlainText, Kind::Entity]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_entity() {
        let doc = parse_with(r"<<<\alpha radio>>> \alpha radio", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, r"\alpha radio");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.children, [Kind::Entity, Kind::PlainText]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_apostrophe() {
        let doc = parse_with("<<<radio>>> radio's", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.value, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_targets() {
        let doc = parse_with("<<<radio1>>> <<<radio2>>> radio1 radio2", Setup::Radio);
        let [first, second] = exactly(&doc.links);
        assert_eq!(first.path, "radio1");
        assert_eq!(first.kind, "radio");
        assert_eq!(second.path, "radio2");
        assert_eq!(second.kind, "radio");
        let [first, second] = exactly(&doc.radio_targets);
        assert_eq!(first.value, "radio1");
        assert_eq!(second.value, "radio2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn spans_line_break() {
        let doc = parse_with("<<<a radio>>> a\n  radio", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, "a\n  radio");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.value, "a radio");
    }
}

// test-org-export/collect-headlines
mod collect_headlines {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn nested_heading() {
        let doc = parse("* H1\n** H2");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.parent, Kind::Headline);
        assert_eq!(second.raw_value, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn export_depth_does_not_limit_parsing() {
        let doc = parse("#+OPTIONS: H:1\n* H1\n** H2");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.level, 2);
        assert_eq!(second.raw_value, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn footnotes_heading() {
        let doc = parse("* H1\n** Footnotes");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.parent, Kind::Headline);
        assert_eq!(second.raw_value, "Footnotes");
    }

    #[test]
    #[ignore = "parser pending"]
    fn notoc_property() {
        let doc = parse("* H1\n* H2\n:PROPERTIES:\n:UNNUMBERED: notoc\n:END:");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(
            second.properties.get("UNNUMBERED").map(String::as_str),
            Some("notoc")
        );
        assert_eq!(second.raw_value, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn notoc_not_inherited() {
        let doc = parse("* H1\n:PROPERTIES:\n:UNNUMBERED: notoc\n:END:\n** H2");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(
            first.properties.get("UNNUMBERED").map(String::as_str),
            Some("notoc")
        );
        assert_eq!(first.raw_value, "H1");
        assert_eq!(
            second.properties.get("UNNUMBERED").map(String::as_str),
            None
        );
        assert_eq!(second.parent, Kind::Headline);
        assert_eq!(second.raw_value, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unnumbered_property() {
        let doc = parse("* H1\n* H2\n:PROPERTIES:\n:UNNUMBERED: t\n:END:");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(
            second.properties.get("UNNUMBERED").map(String::as_str),
            Some("t")
        );
        assert_eq!(second.raw_value, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn siblings() {
        let doc = parse("* H1\n** H2\n** H3");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Headline, Kind::Headline]);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.raw_value, "H2");
        assert_eq!(third.raw_value, "H3");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_id_subtree() {
        let doc = parse(
            "* HA\n** H1\n** H2\n* Target\n  :PROPERTIES:\n  :CUSTOM_ID: TargetSection\n  :END:\n** H3\n** H4\n* HB\n** H5\n",
        );
        let [first, second, third, fourth, fifth, sixth, seventh, eighth] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "HA");
        assert_eq!(second.raw_value, "H1");
        assert_eq!(third.raw_value, "H2");
        assert_eq!(
            fourth.properties.get("CUSTOM_ID").map(String::as_str),
            Some("TargetSection")
        );
        assert_eq!(
            fourth.children,
            [Kind::Section, Kind::Headline, Kind::Headline]
        );
        assert_eq!(fourth.raw_value, "Target");
        assert_eq!(fifth.raw_value, "H3");
        assert_eq!(sixth.raw_value, "H4");
        assert_eq!(seventh.raw_value, "HB");
        assert_eq!(eighth.raw_value, "H5");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_id_between_named_sections() {
        let doc = parse(
            "* Not this section\n** H1\n** H2\n* Target\n  :PROPERTIES:\n  :CUSTOM_ID: TargetSection\n  :END:\n** H3\n** H4\n* Another\n** H5\n",
        );
        let [first, second, third, fourth, fifth, sixth, seventh, eighth] = exactly(&doc.headlines);
        assert_eq!(first.raw_value, "Not this section");
        assert_eq!(second.raw_value, "H1");
        assert_eq!(third.raw_value, "H2");
        assert_eq!(
            fourth.properties.get("CUSTOM_ID").map(String::as_str),
            Some("TargetSection")
        );
        assert_eq!(
            fourth.children,
            [Kind::Section, Kind::Headline, Kind::Headline]
        );
        assert_eq!(fourth.raw_value, "Target");
        assert_eq!(fifth.raw_value, "H3");
        assert_eq!(sixth.raw_value, "H4");
        assert_eq!(seventh.raw_value, "Another");
        assert_eq!(eighth.raw_value, "H5");
    }

    #[test]
    #[ignore = "parser pending"]
    fn three_levels() {
        let doc = parse("* H1\n** H2\n*** H3");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.level, 1);
        assert_eq!(first.raw_value, "H1");
        assert_eq!(second.level, 2);
        assert_eq!(second.raw_value, "H2");
        assert_eq!(third.level, 3);
        assert_eq!(third.raw_value, "H3");
    }
}

// test-org-export/get-next-element
mod get_next_element {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn text_after_bold() {
        let doc = parse("* Headline\n*a* b");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [Inline::Object(Kind::Bold), Inline::Text("b".into())]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_after_text() {
        let doc = parse("* Headline\na *b*");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [Inline::Text("a ".into()), Inline::Object(Kind::Bold)]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn timestamp_after_bell() {
        let doc = parse("\u{7}lpha <2012-03-29 Thu>");
        assert!(doc.entities.is_empty());
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::PlainText, Kind::Timestamp]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_after_title_text() {
        let doc = parse("* a =verb=");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.title,
            [Inline::Text("a ".into()), Inline::Object(Kind::Verbatim)]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_after_italic() {
        let doc = parse("* /italic/ =verb=");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.title,
            [Inline::Object(Kind::Italic), Inline::Object(Kind::Verbatim)]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_keyword_is_literal() {
        let doc = parse("#+TITLE: a =verb=");
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "TITLE");
        assert_eq!(keyword.value, "a =verb=");
        assert!(doc.verbatim_spans.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_in_caption() {
        let doc = parse("#+CAPTION: a =verb=\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(
                vec![Inline::Text("a ".into()), Inline::Object(Kind::Verbatim)],
                vec![]
            )]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_objects() {
        let doc = parse("_a_ /b/ *c* ~d~ _e_");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.children,
            [
                Kind::Underline,
                Kind::Italic,
                Kind::Bold,
                Kind::Code,
                Kind::Underline
            ]
        );
    }
}

// test-org-export/get-previous-element
mod get_previous_element {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn text_before_bold() {
        let doc = parse("* Headline\na *b*");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [Inline::Text("a ".into()), Inline::Object(Kind::Bold)]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_before_text() {
        let doc = parse("* Headline\n*a* b");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [Inline::Object(Kind::Bold), Inline::Text("b".into())]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn timestamp_before_bell() {
        let doc = parse("<2012-03-29 Thu> \u{7}lpha");
        assert!(doc.entities.is_empty());
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::Timestamp, Kind::PlainText]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_before_title_text() {
        let doc = parse("* =verb= a");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.title,
            [Inline::Object(Kind::Verbatim), Inline::Text("a".into())]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_before_italic() {
        let doc = parse("* =verb= /italic/");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.title,
            [Inline::Object(Kind::Verbatim), Inline::Object(Kind::Italic)]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_keyword_is_literal() {
        let doc = parse("#+TITLE: =verb= a");
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "TITLE");
        assert_eq!(keyword.value, "=verb= a");
        assert!(doc.verbatim_spans.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_in_caption() {
        let doc = parse("#+CAPTION: =verb= a\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(
                vec![Inline::Object(Kind::Verbatim), Inline::Text("a".into())],
                vec![]
            )]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_objects() {
        let doc = parse("_a_ /b/ *c* ~d~");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.children,
            [Kind::Underline, Kind::Italic, Kind::Bold, Kind::Code]
        );
    }
}
