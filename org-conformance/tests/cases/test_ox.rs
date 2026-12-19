// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-export/export-block
mod export_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn backend_and_body() {
        let doc = parse("#+BEGIN_EXPORT backend\nSuccess!\n#+END_EXPORT");
        let [(backend, value)] = exactly(
            elements!(&doc, E::ExportBlock { backend, value } => (backend.as_deref(), value.as_ref())),
        );
        assert_eq!(backend, Some("BACKEND"));
        assert_eq!(value, "Success!\n");
    }
}

// test-org-export/export-snippet
mod export_snippet {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_snippets() {
        let doc = parse("@@test:A@@@@t:B@@");
        let [(first_backend, first_value), (second_backend, second_value)] =
            exactly(objects!(&doc, O::ExportSnippet { backend, value } => (*backend, *value)));
        assert_eq!(first_backend, "test");
        assert_eq!(first_value, "A");
        assert_eq!(second_backend, "t");
        assert_eq!(second_value, "B");
    }

    #[test]
    #[ignore = "parser pending"]
    fn consumes_trailing_space() {
        let doc = parse("begin@@test:A@@ end");
        let [(export_snippet, value)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::ExportSnippet { value, .. }, .. }), _) => (node, *value)),
        );
        assert_eq!(export_snippet.post_blank, 1);
        assert_eq!(value, "A");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(
            contents,
            [O::Text("begin"), O::ExportSnippet { .. }, O::Text("end")]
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
        let [first_label, second_label] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(first_label, "1");
        assert_eq!(second_label, "2");
        let [first_label, second_label, third_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
        assert_eq!(third_label, Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_references() {
        let doc = parse("Text[fn::anon1][fn::anon2]");
        let [
            (first_definition, first_label),
            (second_definition, second_label),
        ] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert_objects!(
            first_definition.as_deref().unwrap_or_default(),
            [O::Text("anon1")]
        );
        assert_eq!(first_label, None);
        assert_objects!(
            second_definition.as_deref().unwrap_or_default(),
            [O::Text("anon2")]
        );
        assert_eq!(second_label, None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_references() {
        let doc = parse("Text[fn:1:A[fn:2]] [fn:3].\n\n[fn:2] B [fn:3] [fn::D].\n\n[fn:3] C.");
        let [first_label, second_label] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(first_label, "2");
        assert_eq!(second_label, "3");
        let [
            (first_definition, first_label, _),
            (_, second_label, second_parent),
            (_, third_label, _),
            (_, fourth_label, _),
            (fifth_definition, fifth_label, _),
        ] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::FootnoteReference { label, definition }, .. }), parent) => (definition, *label, parent)),
        );
        assert_objects!(
            first_definition.as_deref().unwrap_or_default(),
            [O::Text("A"), O::FootnoteReference { .. }]
        );
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
        assert!(matches!(
            second_parent,
            Node::Object(Object {
                kind: O::FootnoteReference { .. },
                ..
            })
        ));
        assert_eq!(third_label, Some("3"));
        assert_eq!(fourth_label, Some("3"));
        assert_objects!(
            fifth_definition.as_deref().unwrap_or_default(),
            [O::Text("D")]
        );
        assert_eq!(fifth_label, None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn across_sections() {
        let doc = parse("Text[fn:1]\n* H\nText[fn:2]\n\n[fn:1] D1\n[fn:2] D2");
        let [first_label, second_label] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(first_label, "1");
        assert_eq!(second_label, "2");
        let [first_label, second_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
        let [first_parent, second_parent] =
            exactly(nodes!(&doc, (Node::Section(_), parent) => parent));
        assert!(matches!(first_parent, Node::Document(_)));
        assert!(matches!(second_parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_second_definition() {
        let doc = parse("Text[fn:1]\n* H\nText[fn:2]\n\n[fn:1] D1\n[fn:2]");
        let [(_, first_label), (second_body, second_label)] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, body } => (body, *label)));
        assert_eq!(first_label, "1");
        assert!(second_body.elements.is_empty());
        assert_eq!(second_label, "2");
        let [first_label, second_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn reference_in_definition() {
        let doc = parse("Text[fn:1][fn:2][fn:3]\n\n[fn:1] Def[fn:3]\n[fn:2] Def\n[fn:3] Def");
        let [first_label, second_label, third_label] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(first_label, "1");
        assert_eq!(second_label, "2");
        assert_eq!(third_label, "3");
        let [first_label, second_label, third_label, fourth_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
        assert_eq!(third_label, Some("3"));
        assert_eq!(fourth_label, Some("3"));
    }
}

// test-org-export/get-footnote-definition
mod get_footnote_definition {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn named() {
        let doc = parse("Text[fn:1]\n\n[fn:1] A");
        let [label] = exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(label, "1");
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert_eq!(label, Some("1"));
        assert!(definition.is_none());
        let [_, (second_contents, second_parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(second_contents, [O::Text("A")]);
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::FootnoteDefinition { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_definition() {
        let doc = parse("Text[fn:1]");
        assert!(elements!(&doc, E::FootnoteDefinition { .. }).is_empty());
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert_eq!(label, Some("1"));
        assert!(definition.is_none());
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_inline() {
        let doc = parse("Text[fn:1:A]");
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert_objects!(definition.as_deref().unwrap_or_default(), [O::Text("A")]);
        assert_eq!(label, Some("1"));
        assert!(definition.is_some());
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_inline() {
        let doc = parse("Text[fn::A]");
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert_objects!(definition.as_deref().unwrap_or_default(), [O::Text("A")]);
        assert_eq!(label, None);
        assert!(definition.is_some());
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_definition() {
        let doc = parse("Text[fn:1]\n\n[fn:1]");
        let [(body, label)] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, body } => (body, *label)));
        assert!(body.elements.is_empty());
        assert_eq!(label, "1");
        let [label] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(label, Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_named_inline() {
        let doc = parse("Text[fn:1:]");
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert!(definition.as_deref().unwrap_or_default().is_empty());
        assert_eq!(label, Some("1"));
        assert!(definition.is_some());
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_anonymous_inline() {
        let doc = parse("Text[fn::]");
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert!(definition.as_deref().unwrap_or_default().is_empty());
        assert_eq!(label, None);
        assert!(definition.is_some());
    }
}

// test-org-export/footnotes
mod footnotes {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn mixed_reference_kinds() {
        let doc = parse("Text[fn:1] [fn:label:C] [fn::D]\n\n[fn:1] A\n");
        let [(body, label)] =
            exactly(elements!(&doc, E::FootnoteDefinition { label, body } => (body, *label)));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        assert_eq!(label, "1");
        let [
            (first_definition, first_label),
            (second_definition, second_label),
            (third_definition, third_label),
        ] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert_eq!(first_label, Some("1"));
        assert!(first_definition.is_none());
        assert_objects!(
            second_definition.as_deref().unwrap_or_default(),
            [O::Text("C")]
        );
        assert_eq!(second_label, Some("label"));
        assert!(second_definition.is_some());
        assert_objects!(
            third_definition.as_deref().unwrap_or_default(),
            [O::Text("D")]
        );
        assert_eq!(third_label, None);
        assert!(third_definition.is_some());
        let [_, (second_contents, second_parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(second_contents, [O::Text("A\n")]);
        assert!(matches!(
            second_parent,
            Node::Element(Element {
                kind: E::FootnoteDefinition { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn undefined_reference() {
        let doc = parse("Text[fn:1]");
        assert!(elements!(&doc, E::FootnoteDefinition { .. }).is_empty());
        let [(definition, label)] = exactly(
            objects!(&doc, O::FootnoteReference { label, definition } => (definition, *label)),
        );
        assert!(definition.as_deref().unwrap_or_default().is_empty());
        assert_eq!(label, Some("1"));
    }
}

// test-org-export/inline-image-p
mod inline_image_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn custom_id_without_description() {
        let doc = parse("[[#id]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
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
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_objects!(link.contents, [O::Text("file:image.png")]);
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
        let [first, second, third] = exactly(nodes!(&doc, Node::Row));
        assert!(matches!(first.kind, RowKind::Standard(_)));
        assert!(matches!(second.kind, RowKind::Rule));
        assert!(matches!(third.kind, RowKind::Standard(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn alignment_row() {
        let doc = parse("\n| / | < | > |\n|---|---+---|\n|   | 1 | 2 |");
        let [first, second, third] = exactly(nodes!(&doc, Node::Row));
        assert!(matches!(first.kind, RowKind::Standard(_)));
        assert!(matches!(second.kind, RowKind::Rule));
        assert!(matches!(third.kind, RowKind::Standard(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn consecutive_rules() {
        let doc = parse("\n| a | b |\n|---+---|\n|---+---|\n| 1 | 2 |");
        let [first, second, third, fourth] = exactly(nodes!(&doc, Node::Row));
        assert!(matches!(first.kind, RowKind::Standard(_)));
        assert!(matches!(second.kind, RowKind::Rule));
        assert!(matches!(third.kind, RowKind::Rule));
        assert!(matches!(fourth.kind, RowKind::Standard(_)));
    }
}

// test-org-export/get-table-cell-at
mod get_table_cell_at {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn alignment_and_empty_cells() {
        let doc = parse("\n| / | <> |\n|   | a  |\n|---+----|\n|   | b  |");
        let [first, second, third, fourth, fifth, sixth] = exactly(nodes!(&doc, Node::Cell));
        assert_objects!(first.contents, [O::Text("/")]);
        assert_objects!(second.contents, [O::Text("<>")]);
        assert!(third.contents.is_empty());
        assert_objects!(fourth.contents, [O::Text("a")]);
        assert!(fifth.contents.is_empty());
        assert_objects!(sixth.contents, [O::Text("b")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_cell() {
        let doc = parse("| a |");
        let [table_cell] = exactly(nodes!(&doc, Node::Cell));
        assert_objects!(table_cell.contents, [O::Text("a")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn slash_cell() {
        let doc = parse("| / |");
        let [table_cell] = exactly(nodes!(&doc, Node::Cell));
        assert_objects!(table_cell.contents, [O::Text("/")]);
    }
}

// test-org-export/get-optional-title
mod get_optional_title {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn alternative_title_property() {
        let doc = parse("* Headline\n:PROPERTIES:\n:ALT_TITLE: opt\n:END:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "ALT_TITLE"),
            Some("opt")
        );
        assert_objects!(headline.heading.title, [O::Text("Headline")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn absent_property() {
        let doc = parse("* Headline");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "ALT_TITLE"),
            None
        );
        assert_objects!(headline.heading.title, [O::Text("Headline")]);
    }
}

// test-org-export/get-tags
mod get_tags {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("* Headline :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn ignore_tag() {
        let doc = parse("* Headline :ignore:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["ignore"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse("* Headline :tag:\n** Sub-heading");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(first.heading.tags, ["tag"]);
        assert!(matches!(second_parent, Node::Headline(_)));
        assert!(second.heading.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_tags_separate() {
        let doc = parse("#+FILETAGS: :a:b:\n* Headline :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag"]);
        let [(key, value)] =
            exactly(elements!(&doc, E::Keyword { key, value } => (key.as_str(), *value)));
        assert_eq!(key, "FILETAGS");
        assert_eq!(value, ":a:b:");
    }
}

// test-org-export/get-node-property
mod get_node_property {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn trims_value() {
        let doc = parse("* Headline\n  :PROPERTIES:\n  :prop:     value\n  :END:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "PROP"),
            Some("value")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse(
            "* Parent\n  :PROPERTIES:\n  :prop:     value\n  :END:\n** Headline\n   Paragraph",
        );
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(
            property(section_elements(first.section.as_ref()), "PROP"),
            Some("value")
        );
        assert_eq!(
            property(section_elements(second.section.as_ref()), "PROP"),
            None
        );
        assert!(matches!(second_parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_and_heading_are_distinct() {
        let doc = parse("Paragraph\n* Headline\n  :PROPERTIES:\n  :prop:     value\n  :END:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "PROP"),
            Some("value")
        );
        assert_eq!(
            property(section_elements(doc.preamble.as_ref()), "PROP"),
            None
        );
        assert!(doc.preamble.is_some());
        assert_eq!(doc.headings.len(), 1);
    }
}

// test-org-export/read-attribute
mod read_attribute {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn key_value_pairs() {
        let doc = parse("#+ATTR_HTML: :a 1 :b 2\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "html"), [":a 1 :b 2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn absent() {
        let doc = parse("Paragraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert!(attributes(paragraph, "html").is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn literal_nil() {
        let doc = parse("#+ATTR_HTML: :a nil :b nil\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "html"), [":a nil :b nil"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn keys_without_values() {
        let doc = parse("#+ATTR_HTML: :a :b\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "html"), [":a :b"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_quoted_string() {
        let doc = parse("#+ATTR_HTML: :a \"\"\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "html"), [":a \"\""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_quotes() {
        let doc = parse("#+ATTR_HTML: :a \"\"\"\"\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "html"), [":a \"\"\"\""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_word() {
        let doc = parse("#+ATTR_HTML: ignore :a 1\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "html"), ["ignore :a 1"]);
    }
}

// test-org-export/get-caption
mod get_caption {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn long_and_short() {
        let doc = parse("#+CAPTION[s]: l\nPara");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Text("l")]);
        assert_objects!(short, [O::Text("s")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_captions() {
        let doc = parse("#+CAPTION: a\n#+CAPTION: b\nPara");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long_1, short_1), (long_2, short_2)] = exactly(captions(paragraph));
        assert_objects!(long_1, [O::Text("a")]);
        assert!(short_1.is_empty());
        assert_objects!(long_2, [O::Text("b")]);
        assert!(short_2.is_empty());
    }
}

// test-org-export/resolve-radio-link
mod resolve_radio_link {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn literal() {
        let doc = parse_with("<<<radio>>> radio", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn case_insensitive() {
        let doc = parse_with("<<<RADIO>>> radio", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "RADIO");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_entity() {
        let doc = parse_with(r"<<<radio \alpha>>> radio \alpha", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"radio \alpha");
        assert_eq!(link.kind, "radio");
        let [contents] = exactly(objects!(&doc, O::RadioTarget { contents, .. } => contents));
        assert_objects!(contents, [O::Text(_), O::Entity { .. }]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_entity() {
        let doc = parse_with(r"<<<\alpha radio>>> \alpha radio", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"\alpha radio");
        assert_eq!(link.kind, "radio");
        let [contents] = exactly(objects!(&doc, O::RadioTarget { contents, .. } => contents));
        assert_objects!(contents, [O::Entity { .. }, O::Text(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_apostrophe() {
        let doc = parse_with("<<<radio>>> radio's", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_targets() {
        let doc = parse_with("<<<radio1>>> <<<radio2>>> radio1 radio2", Setup::Radio);
        let [first_link, second_link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(first_link.path, "radio1");
        assert_eq!(first_link.kind, "radio");
        assert_eq!(second_link.path, "radio2");
        assert_eq!(second_link.kind, "radio");
        let [first_value, second_value] =
            exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(first_value, "radio1");
        assert_eq!(second_value, "radio2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn spans_line_break() {
        let doc = parse_with("<<<a radio>>> a\n  radio", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "a\n  radio");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "a radio");
    }
}

// test-org-export/collect-headlines
mod collect_headlines {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn nested_heading() {
        let doc = parse("* H1\n** H2");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(first.heading.raw_title, "H1");
        assert!(matches!(second_parent, Node::Headline(_)));
        assert_eq!(second.heading.raw_title, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn export_depth_does_not_limit_parsing() {
        let doc = parse("#+OPTIONS: H:1\n* H1\n** H2");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(second.heading.level.get(), 2);
        assert_eq!(second.heading.raw_title, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn footnotes_heading() {
        let doc = parse("* H1\n** Footnotes");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(first.heading.raw_title, "H1");
        assert!(matches!(second_parent, Node::Headline(_)));
        assert_eq!(second.heading.raw_title, "Footnotes");
    }

    #[test]
    #[ignore = "parser pending"]
    fn notoc_property() {
        let doc = parse("* H1\n* H2\n:PROPERTIES:\n:UNNUMBERED: notoc\n:END:");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(
            property(section_elements(second.section.as_ref()), "UNNUMBERED"),
            Some("notoc")
        );
        assert_eq!(second.heading.raw_title, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn notoc_not_inherited() {
        let doc = parse("* H1\n:PROPERTIES:\n:UNNUMBERED: notoc\n:END:\n** H2");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(
            property(section_elements(first.section.as_ref()), "UNNUMBERED"),
            Some("notoc")
        );
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(
            property(section_elements(second.section.as_ref()), "UNNUMBERED"),
            None
        );
        assert!(matches!(second_parent, Node::Headline(_)));
        assert_eq!(second.heading.raw_title, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unnumbered_property() {
        let doc = parse("* H1\n* H2\n:PROPERTIES:\n:UNNUMBERED: t\n:END:");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(
            property(section_elements(second.section.as_ref()), "UNNUMBERED"),
            Some("t")
        );
        assert_eq!(second.heading.raw_title, "H2");
    }

    #[test]
    #[ignore = "parser pending"]
    fn siblings() {
        let doc = parse("* H1\n** H2\n** H3");
        let [first, second, third] = exactly(headlines(&doc));
        assert!(first.section.is_none());
        assert_eq!(first.children.len(), 2);
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(second.heading.raw_title, "H2");
        assert_eq!(third.heading.raw_title, "H3");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_id_subtree() {
        let doc = parse(
            "* HA\n** H1\n** H2\n* Target\n  :PROPERTIES:\n  :CUSTOM_ID: TargetSection\n  :END:\n** H3\n** H4\n* HB\n** H5\n",
        );
        let [first, second, third, fourth, fifth, sixth, seventh, eighth] =
            exactly(headlines(&doc));
        assert_eq!(first.heading.raw_title, "HA");
        assert_eq!(second.heading.raw_title, "H1");
        assert_eq!(third.heading.raw_title, "H2");
        assert_eq!(
            property(section_elements(fourth.section.as_ref()), "CUSTOM_ID"),
            Some("TargetSection")
        );
        assert!(fourth.section.is_some());
        assert_eq!(fourth.children.len(), 2);
        assert_eq!(fourth.heading.raw_title, "Target");
        assert_eq!(fifth.heading.raw_title, "H3");
        assert_eq!(sixth.heading.raw_title, "H4");
        assert_eq!(seventh.heading.raw_title, "HB");
        assert_eq!(eighth.heading.raw_title, "H5");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_id_between_named_sections() {
        let doc = parse(
            "* Not this section\n** H1\n** H2\n* Target\n  :PROPERTIES:\n  :CUSTOM_ID: TargetSection\n  :END:\n** H3\n** H4\n* Another\n** H5\n",
        );
        let [first, second, third, fourth, fifth, sixth, seventh, eighth] =
            exactly(headlines(&doc));
        assert_eq!(first.heading.raw_title, "Not this section");
        assert_eq!(second.heading.raw_title, "H1");
        assert_eq!(third.heading.raw_title, "H2");
        assert_eq!(
            property(section_elements(fourth.section.as_ref()), "CUSTOM_ID"),
            Some("TargetSection")
        );
        assert!(fourth.section.is_some());
        assert_eq!(fourth.children.len(), 2);
        assert_eq!(fourth.heading.raw_title, "Target");
        assert_eq!(fifth.heading.raw_title, "H3");
        assert_eq!(sixth.heading.raw_title, "H4");
        assert_eq!(seventh.heading.raw_title, "Another");
        assert_eq!(eighth.heading.raw_title, "H5");
    }

    #[test]
    #[ignore = "parser pending"]
    fn three_levels() {
        let doc = parse("* H1\n** H2\n*** H3");
        let [first, second, third] = exactly(headlines(&doc));
        assert_eq!(first.heading.level.get(), 1);
        assert_eq!(first.heading.raw_title, "H1");
        assert_eq!(second.heading.level.get(), 2);
        assert_eq!(second.heading.raw_title, "H2");
        assert_eq!(third.heading.level.get(), 3);
        assert_eq!(third.heading.raw_title, "H3");
    }
}

// test-org-export/get-next-element
mod get_next_element {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn text_after_bold() {
        let doc = parse("* Headline\n*a* b");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Bold(_), O::Text("b")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_after_text() {
        let doc = parse("* Headline\na *b*");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Text("a "), O::Bold(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn timestamp_after_bell() {
        let doc = parse("\u{7}lpha <2012-03-29 Thu>");
        assert!(objects!(&doc, O::Entity { .. }).is_empty());
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Text(_), O::Timestamp(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_after_title_text() {
        let doc = parse("* a =verb=");
        let [headline] = exactly(headlines(&doc));
        assert_objects!(headline.heading.title, [O::Text("a "), O::Verbatim(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_after_italic() {
        let doc = parse("* /italic/ =verb=");
        let [headline] = exactly(headlines(&doc));
        assert_objects!(headline.heading.title, [O::Italic(_), O::Verbatim(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_keyword_is_literal() {
        let doc = parse("#+TITLE: a =verb=");
        let [(key, value)] =
            exactly(elements!(&doc, E::Keyword { key, value } => (key.as_str(), *value)));
        assert_eq!(key, "TITLE");
        assert_eq!(value, "a =verb=");
        assert!(objects!(&doc, O::Verbatim(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_in_caption() {
        let doc = parse("#+CAPTION: a =verb=\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Text("a "), O::Verbatim(_)]);
        assert!(short.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_objects() {
        let doc = parse("_a_ /b/ *c* ~d~ _e_");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(
            contents,
            [
                O::Underline(_),
                O::Italic(_),
                O::Bold(_),
                O::Code(_),
                O::Underline(_)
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
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Text("a "), O::Bold(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_before_text() {
        let doc = parse("* Headline\n*a* b");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Bold(_), O::Text("b")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn timestamp_before_bell() {
        let doc = parse("<2012-03-29 Thu> \u{7}lpha");
        assert!(objects!(&doc, O::Entity { .. }).is_empty());
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Timestamp(_), O::Text(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_before_title_text() {
        let doc = parse("* =verb= a");
        let [headline] = exactly(headlines(&doc));
        assert_objects!(headline.heading.title, [O::Verbatim(_), O::Text("a")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_before_italic() {
        let doc = parse("* =verb= /italic/");
        let [headline] = exactly(headlines(&doc));
        assert_objects!(headline.heading.title, [O::Verbatim(_), O::Italic(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_keyword_is_literal() {
        let doc = parse("#+TITLE: =verb= a");
        let [(key, value)] =
            exactly(elements!(&doc, E::Keyword { key, value } => (key.as_str(), *value)));
        assert_eq!(key, "TITLE");
        assert_eq!(value, "=verb= a");
        assert!(objects!(&doc, O::Verbatim(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn verbatim_in_caption() {
        let doc = parse("#+CAPTION: =verb= a\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Verbatim(_), O::Text("a")]);
        assert!(short.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_objects() {
        let doc = parse("_a_ /b/ *c* ~d~");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(
            contents,
            [O::Underline(_), O::Italic(_), O::Bold(_), O::Code(_)]
        );
    }
}
