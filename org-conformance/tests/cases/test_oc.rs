// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-cite/inside-footnote-p
mod inside_footnote_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn definition() {
        let doc = parse("[fn:1] [cite:@key]");
        let [label] = exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(label, "1");
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(contents, [O::Citation { .. }]);
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::FootnoteDefinition { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_reference() {
        let doc = parse("[fn::[cite:@key]]");
        let [definition] =
            exactly(objects!(&doc, O::FootnoteReference { definition, .. } => definition));
        assert_objects!(
            definition.as_deref().unwrap_or_default(),
            [O::Citation { .. }]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn outside_footnote() {
        let doc = parse("[cite:@key]");
        assert!(elements!(&doc, E::FootnoteDefinition { .. }).is_empty());
        assert!(objects!(&doc, O::FootnoteReference { .. }).is_empty());
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(contents, [O::Citation { .. }]);
        assert!(matches!(parent, Node::Section(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn follows_text() {
        let doc = parse("[fn:1] Text.[cite:@key]");
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(contents, [O::Text("Text."), O::Citation { .. }]);
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::FootnoteDefinition { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_fixed_width() {
        let doc = parse("[fn:1] [cite:@key]\n: fixed width");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Citation { .. }, .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
        let [body] = exactly(elements!(&doc, E::FootnoteDefinition { body, .. } => body));
        assert_elements!(body.elements, [E::Paragraph(_), E::FixedWidth(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_spaces() {
        let doc = parse("[fn:1] [cite:@key]  ");
        let [citation] = exactly(objects!(&doc, O::Citation { .. }));
        assert_eq!(citation.post_blank, 2);
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(contents, [O::Citation { .. }]);
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::FootnoteDefinition { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn text_on_both_sides() {
        let doc = parse("[fn:1] See [cite:@key].");
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(contents), .. }), parent) => (contents, parent)),
        );
        assert_objects!(
            contents,
            [O::Text("See "), O::Citation { .. }, O::Text(".")]
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::FootnoteDefinition { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_with_surrounding_text() {
        let doc = parse("[fn::See [cite:@key].]");
        let [definition] =
            exactly(objects!(&doc, O::FootnoteReference { definition, .. } => definition));
        assert_objects!(
            definition.as_deref().unwrap_or_default(),
            [O::Text("See "), O::Citation { .. }, O::Text(".")]
        );
    }
}

// test-org-cite/list-keys
mod list_keys {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("Test [cite:@a]");
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_occurrences() {
        let doc = parse("Test [cite:@a] [cite:@b]");
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_key() {
        let doc = parse("Test [cite:@a] [cite:@a]");
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nonconsecutive_duplicate() {
        let doc = parse("Test [cite:@a] [cite:@b] [cite:@a]");
        let [first_key, second_key, third_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        assert_eq!(third_key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn footnote_in_source_order() {
        let doc = parse("Test [cite:@a][fn:1] [cite:@c] [cite:@a]\n[fn:1] [cite:@b]");
        let [first_key, second_key, third_key, fourth_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "c");
        assert_eq!(third_key, "a");
        assert_eq!(fourth_key, "b");
        let [label] = exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(label, "1");
    }
}

// test-org-cite/key-number
mod key_number {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("[cite:@key]");
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn keeps_repeated_occurrences() {
        let doc = parse("[cite:@key] [cite:@key2] [cite:@key]");
        let [first_key, second_key, third_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "key");
        assert_eq!(second_key, "key2");
        assert_eq!(third_key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn footnote_after_body() {
        let doc = parse("[cite:@a][fn:1] [cite:@b]\n[fn:1] [cite:@c]");
        let [first_key, second_key, third_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        assert_eq!(third_key, "c");
        let [label] = exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(label, "1");
        let [label] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(label, Some("1"));
    }
}

// test-org-cite/get-references
mod get_references {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn parent_is_citation() {
        let doc = parse("[cite:@a]");
        let [(key, parent)] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::CitationReference { key, .. }, .. }), parent) => (*key, parent)),
        );
        assert_eq!(key, "a");
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::Citation { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_references() {
        let doc = parse("[cite:@a;@b]");
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_affixes() {
        let doc = parse("[cite:prefix @a suffix;@b]");
        let [
            (first_key, first_prefix, first_suffix),
            (second_key, second_prefix, second_suffix),
        ] = exactly(
            objects!(&doc, O::CitationReference { key, prefix, suffix } => (*key, prefix, suffix)),
        );
        assert_eq!(first_key, "a");
        assert_objects!(first_prefix, [O::Text("prefix ")]);
        assert_objects!(first_suffix, [O::Text(" suffix")]);
        assert_eq!(second_key, "b");
        assert!(second_prefix.is_empty());
        assert!(second_suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn global_affixes() {
        let doc = parse("[cite:common prefix; @a ; common suffix]");
        let [(prefix, suffix)] =
            exactly(objects!(&doc, O::Citation { prefix, suffix, .. } => (prefix, suffix)));
        assert_objects!(prefix, [O::Text("common prefix")]);
        assert_objects!(suffix, [O::Text(" common suffix")]);
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_citation_offset() {
        let doc = parse("[cite:@a] [cite:@b]");
        let [(first_key, _), (second_key, second)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::CitationReference { key, .. }, .. }), _) => (*key, node)),
        );
        assert_eq!(first_key, "a");
        assert_eq!(second.span.start, 16);
        assert_eq!(second_key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn separate_citation_children() {
        let doc = parse("[cite:@a] [cite:@a;@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(
            second_contents,
            [O::CitationReference { .. }, O::CitationReference { .. }]
        );
    }
}

// test-org-cite/key-boundaries
mod key_boundaries {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare() {
        let doc = parse("[cite:@key]");
        let [(key, citation_reference)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::CitationReference { key, .. }, .. }), _) => (*key, node)),
        );
        assert_eq!(citation_reference.span.start, 6);
        assert_eq!(citation_reference.span.end, 10);
        assert_eq!(key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn includes_local_prefix() {
        let doc = parse("[cite:prefix @key]");
        let [(key, citation_reference, prefix)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::CitationReference { key, prefix, .. }, .. }), _) => (*key, node, prefix)),
        );
        assert_eq!(citation_reference.span.start, 6);
        assert_eq!(citation_reference.span.end, 17);
        assert_eq!(key, "key");
        assert_objects!(prefix, [O::Text("prefix ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn includes_local_suffix() {
        let doc = parse("[cite:@key suffix]");
        let [(key, citation_reference, suffix)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::CitationReference { key, suffix, .. }, .. }), _) => (*key, node, suffix)),
        );
        assert_eq!(citation_reference.span.start, 6);
        assert_eq!(citation_reference.span.end, 17);
        assert_eq!(key, "key");
        assert_objects!(suffix, [O::Text(" suffix")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn excludes_global_prefix() {
        let doc = parse("[cite:global ;@key]");
        let [(key, citation_reference)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::CitationReference { key, .. }, .. }), _) => (*key, node)),
        );
        assert_eq!(citation_reference.span.start, 14);
        assert_eq!(citation_reference.span.end, 18);
        assert_eq!(key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn ends_at_separator() {
        let doc = parse("[cite:@key; global]");
        let [(key, citation_reference)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::CitationReference { key, .. }, .. }), _) => (*key, node)),
        );
        assert_eq!(citation_reference.span.start, 6);
        assert_eq!(citation_reference.span.end, 11);
        assert_eq!(key, "key");
    }
}

// test-org-cite/main-affixes
mod main_affixes {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare_reference() {
        let doc = parse("[cite:@key]");
        let [(prefix, suffix)] = exactly(
            objects!(&doc, O::CitationReference { prefix, suffix, .. } => (prefix, suffix)),
        );
        assert!(prefix.is_empty());
        assert!(suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_keys() {
        let doc = parse("[cite:@key1;@key2]");
        let [(prefix, suffix)] =
            exactly(objects!(&doc, O::Citation { prefix, suffix, .. } => (prefix, suffix)));
        assert!(prefix.is_empty());
        assert!(suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_prefix() {
        let doc = parse("[cite:pre @key]");
        let [(prefix, suffix)] = exactly(
            objects!(&doc, O::CitationReference { prefix, suffix, .. } => (prefix, suffix)),
        );
        assert_objects!(prefix, [O::Text("pre ")]);
        assert!(suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn both_local_affixes() {
        let doc = parse("[cite:pre @key post]");
        let [(prefix, suffix)] = exactly(
            objects!(&doc, O::CitationReference { prefix, suffix, .. } => (prefix, suffix)),
        );
        assert_objects!(prefix, [O::Text("pre ")]);
        assert_objects!(suffix, [O::Text(" post")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn global_and_local_prefix() {
        let doc = parse("[cite:global pre;pre @key]");
        let [prefix] = exactly(objects!(&doc, O::Citation { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("global pre")]);
        let [(prefix, suffix)] = exactly(
            objects!(&doc, O::CitationReference { prefix, suffix, .. } => (prefix, suffix)),
        );
        assert_objects!(prefix, [O::Text("pre ")]);
        assert!(suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn global_and_local_suffix() {
        let doc = parse("[cite:@key post;global post]");
        let [suffix] = exactly(objects!(&doc, O::Citation { suffix, .. } => suffix));
        assert_objects!(suffix, [O::Text("global post")]);
        let [(prefix, suffix)] = exactly(
            objects!(&doc, O::CitationReference { prefix, suffix, .. } => (prefix, suffix)),
        );
        assert!(prefix.is_empty());
        assert_objects!(suffix, [O::Text(" post")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn both_global_affixes() {
        let doc = parse("[cite:global pre;@key1;@key2;global post]");
        let [(prefix, suffix)] =
            exactly(objects!(&doc, O::Citation { prefix, suffix, .. } => (prefix, suffix)));
        assert_objects!(prefix, [O::Text("global pre")]);
        assert_objects!(suffix, [O::Text("global post")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_prefixes() {
        let doc = parse("[cite:global pre;pre1 @key1;pre2 @key2]");
        let [(prefix, suffix)] =
            exactly(objects!(&doc, O::Citation { prefix, suffix, .. } => (prefix, suffix)));
        assert_objects!(prefix, [O::Text("global pre")]);
        assert!(suffix.is_empty());
        let [first_prefix, second_prefix] =
            exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(first_prefix, [O::Text("pre1 ")]);
        assert_objects!(second_prefix, [O::Text("pre2 ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_suffixes() {
        let doc = parse("[cite:@key1 post1;@key2 post2; global post]");
        let [(prefix, suffix)] =
            exactly(objects!(&doc, O::Citation { prefix, suffix, .. } => (prefix, suffix)));
        assert!(prefix.is_empty());
        assert_objects!(suffix, [O::Text(" global post")]);
        let [first_suffix, second_suffix] =
            exactly(objects!(&doc, O::CitationReference { suffix, .. } => suffix));
        assert_objects!(first_suffix, [O::Text(" post1")]);
        assert_objects!(second_suffix, [O::Text(" post2")]);
    }
}

// test-org-cite/list-citations
mod list_citations {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("Test [cite:@a]");
        let [contents] = exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(contents, [O::CitationReference { .. }]);
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_in_paragraph() {
        let doc = parse("Test [cite:@a] [cite:@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(second_contents, [O::CitationReference { .. }]);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_footnote() {
        let doc = parse("Test[fn:1]\n[fn:1] [cite:@a]");
        let [contents] = exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(contents, [O::CitationReference { .. }]);
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "a");
        let [label] = exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
        assert_eq!(label, "1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_citation() {
        let doc = parse("First[cite:@a] Second[fn:1]\n[fn:1] [cite:@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(second_contents, [O::CitationReference { .. }]);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        let [label] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(label, Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_citation() {
        let doc = parse("First[fn:1] Second[cite:@a]\n[fn:1] [cite:@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(second_contents, [O::CitationReference { .. }]);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        let [label] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(label, Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_footnotes() {
        let doc = parse("Text[fn:1][fn:2]\n[fn:1] [cite:@a]\n\n[fn:2] [cite:@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(second_contents, [O::CitationReference { .. }]);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        let [first_label, second_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_footnote_before_citation() {
        let doc = parse("Text[fn:1]\n[fn:1] [fn:2][cite:@a]\n\n[fn:2] [cite:@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(second_contents, [O::CitationReference { .. }]);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        let [first_label, second_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_footnote_after_citation() {
        let doc = parse("Text[fn:1]\n[fn:1] [cite:@a][fn:2]\n\n[fn:2] [cite:@b]");
        let [first_contents, second_contents] =
            exactly(objects!(&doc, O::Citation { contents, .. } => contents));
        assert_objects!(first_contents, [O::CitationReference { .. }]);
        assert_objects!(second_contents, [O::CitationReference { .. }]);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        let [first_label, second_label] =
            exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
        assert_eq!(first_label, Some("1"));
        assert_eq!(second_label, Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_footnote() {
        let doc = parse("Text[fn::[cite:@a]]");
        let [(contents, parent)] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Citation { contents, .. }, .. }), parent) => (contents, parent)),
        );
        assert_objects!(contents, [O::CitationReference { .. }]);
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::FootnoteReference { .. },
                ..
            })
        ));
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "a");
    }
}

// test-org-cite/parse-elements
mod parse_elements {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn heading_only() {
        let doc = parse("* H");
        assert!(doc.preamble.is_none());
        assert_eq!(doc.headings.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_before_heading() {
        let doc = parse("Paragraph\n* H");
        assert!(doc.preamble.is_some());
        assert_eq!(doc.headings.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn one_paragraph() {
        let doc = parse("s");
        let [section] = exactly(sections(&doc));
        assert_elements!(section.elements, [E::Paragraph(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_paragraphs() {
        let doc = parse("Text\n\nText");
        let [section] = exactly(sections(&doc));
        assert_elements!(section.elements, [E::Paragraph(_), E::Paragraph(_)]);
    }
}

// test-org-cite/parse-objects
mod parse_objects {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn plain_text() {
        let doc = parse("s");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Text(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_after_text() {
        let doc = parse("s *b*");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Text(_), O::Bold(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn link() {
        let doc = parse("[[link]]");
        let [contents] = exactly(elements!(&doc, E::Paragraph(contents) => contents));
        assert_objects!(contents, [O::Link(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn link_in_prefix_is_literal() {
        let doc = parse("[cite:[[link]] @key]");
        let [prefix] = exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("[[link]] ")]);
        assert!(objects!(&doc, O::Link(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_prefix() {
        let doc = parse("[cite:*b* @key]");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::CitationReference { .. },
                ..
            })
        ));
        let [prefix] = exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Bold(_)]);
    }
}
