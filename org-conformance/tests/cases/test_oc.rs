// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-cite/inside-footnote-p
mod inside_footnote_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn definition() {
        let doc = parse("[fn:1] [cite:@key]");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.label, "1");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::Citation]);
        assert_eq!(paragraph.parent, Kind::FootnoteDefinition);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_reference() {
        let doc = parse("[fn::[cite:@key]]");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.children, [Kind::Citation]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn outside_footnote() {
        let doc = parse("[cite:@key]");
        assert!(doc.footnote_definitions.is_empty());
        assert!(doc.footnote_references.is_empty());
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::Citation]);
        assert_eq!(paragraph.parent, Kind::Section);
    }

    #[test]
    #[ignore = "parser pending"]
    fn follows_text() {
        let doc = parse("[fn:1] Text.[cite:@key]");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [Inline::Text("Text.".into()), Inline::Object(Kind::Citation)]
        );
        assert_eq!(paragraph.parent, Kind::FootnoteDefinition);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_fixed_width() {
        let doc = parse("[fn:1] [cite:@key]\n: fixed width");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.parent, Kind::Paragraph);
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(
            footnote_definition.children,
            [Kind::Paragraph, Kind::FixedWidth]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_spaces() {
        let doc = parse("[fn:1] [cite:@key]  ");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.post_blank, 2);
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::Citation]);
        assert_eq!(paragraph.parent, Kind::FootnoteDefinition);
    }

    #[test]
    #[ignore = "parser pending"]
    fn text_on_both_sides() {
        let doc = parse("[fn:1] See [cite:@key].");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.contents,
            [
                Inline::Text("See ".into()),
                Inline::Object(Kind::Citation),
                Inline::Text(".".into())
            ]
        );
        assert_eq!(paragraph.parent, Kind::FootnoteDefinition);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_with_surrounding_text() {
        let doc = parse("[fn::See [cite:@key].]");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(
            footnote_reference.contents,
            [
                Inline::Text("See ".into()),
                Inline::Object(Kind::Citation),
                Inline::Text(".".into())
            ]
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
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_occurrences() {
        let doc = parse("Test [cite:@a] [cite:@b]");
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_key() {
        let doc = parse("Test [cite:@a] [cite:@a]");
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nonconsecutive_duplicate() {
        let doc = parse("Test [cite:@a] [cite:@b] [cite:@a]");
        let [first, second, third] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        assert_eq!(third.key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn footnote_in_source_order() {
        let doc = parse("Test [cite:@a][fn:1] [cite:@c] [cite:@a]\n[fn:1] [cite:@b]");
        let [first, second, third, fourth] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "c");
        assert_eq!(third.key, "a");
        assert_eq!(fourth.key, "b");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.label, "1");
    }
}

// test-org-cite/key-number
mod key_number {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("[cite:@key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn keeps_repeated_occurrences() {
        let doc = parse("[cite:@key] [cite:@key2] [cite:@key]");
        let [first, second, third] = exactly(&doc.citation_references);
        assert_eq!(first.key, "key");
        assert_eq!(second.key, "key2");
        assert_eq!(third.key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn footnote_after_body() {
        let doc = parse("[cite:@a][fn:1] [cite:@b]\n[fn:1] [cite:@c]");
        let [first, second, third] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        assert_eq!(third.key, "c");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.label, "1");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
    }
}

// test-org-cite/get-references
mod get_references {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn parent_is_citation() {
        let doc = parse("[cite:@a]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a");
        assert_eq!(citation_reference.parent, Kind::Citation);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_references() {
        let doc = parse("[cite:@a;@b]");
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_affixes() {
        let doc = parse("[cite:prefix @a suffix;@b]");
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(first.prefix, [Inline::Text("prefix ".into())]);
        assert_eq!(first.suffix, [Inline::Text(" suffix".into())]);
        assert_eq!(second.key, "b");
        assert!(second.prefix.is_empty());
        assert!(second.suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn global_affixes() {
        let doc = parse("[cite:common prefix; @a ; common suffix]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.prefix, [Inline::Text("common prefix".into())]);
        assert_eq!(citation.suffix, [Inline::Text(" common suffix".into())]);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_citation_offset() {
        let doc = parse("[cite:@a] [cite:@b]");
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.begin, 16);
        assert_eq!(second.key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn separate_citation_children() {
        let doc = parse("[cite:@a] [cite:@a;@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(
            second.children,
            [Kind::CitationReference, Kind::CitationReference]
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
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.begin, 6);
        assert_eq!(citation_reference.end, 10);
        assert_eq!(citation_reference.key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn includes_local_prefix() {
        let doc = parse("[cite:prefix @key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.begin, 6);
        assert_eq!(citation_reference.end, 17);
        assert_eq!(citation_reference.key, "key");
        assert_eq!(citation_reference.prefix, [Inline::Text("prefix ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn includes_local_suffix() {
        let doc = parse("[cite:@key suffix]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.begin, 6);
        assert_eq!(citation_reference.end, 17);
        assert_eq!(citation_reference.key, "key");
        assert_eq!(citation_reference.suffix, [Inline::Text(" suffix".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn excludes_global_prefix() {
        let doc = parse("[cite:global ;@key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.begin, 14);
        assert_eq!(citation_reference.end, 18);
        assert_eq!(citation_reference.key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn ends_at_separator() {
        let doc = parse("[cite:@key; global]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.begin, 6);
        assert_eq!(citation_reference.end, 11);
        assert_eq!(citation_reference.key, "key");
    }
}

// test-org-cite/main-affixes
mod main_affixes {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare_reference() {
        let doc = parse("[cite:@key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert!(citation_reference.prefix.is_empty());
        assert!(citation_reference.suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_keys() {
        let doc = parse("[cite:@key1;@key2]");
        let [citation] = exactly(&doc.citations);
        assert!(citation.prefix.is_empty());
        assert!(citation.suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_prefix() {
        let doc = parse("[cite:pre @key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Text("pre ".into())]);
        assert!(citation_reference.suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn both_local_affixes() {
        let doc = parse("[cite:pre @key post]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Text("pre ".into())]);
        assert_eq!(citation_reference.suffix, [Inline::Text(" post".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn global_and_local_prefix() {
        let doc = parse("[cite:global pre;pre @key]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.prefix, [Inline::Text("global pre".into())]);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Text("pre ".into())]);
        assert!(citation_reference.suffix.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn global_and_local_suffix() {
        let doc = parse("[cite:@key post;global post]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.suffix, [Inline::Text("global post".into())]);
        let [citation_reference] = exactly(&doc.citation_references);
        assert!(citation_reference.prefix.is_empty());
        assert_eq!(citation_reference.suffix, [Inline::Text(" post".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn both_global_affixes() {
        let doc = parse("[cite:global pre;@key1;@key2;global post]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.prefix, [Inline::Text("global pre".into())]);
        assert_eq!(citation.suffix, [Inline::Text("global post".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_prefixes() {
        let doc = parse("[cite:global pre;pre1 @key1;pre2 @key2]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.prefix, [Inline::Text("global pre".into())]);
        assert!(citation.suffix.is_empty());
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.prefix, [Inline::Text("pre1 ".into())]);
        assert_eq!(second.prefix, [Inline::Text("pre2 ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_suffixes() {
        let doc = parse("[cite:@key1 post1;@key2 post2; global post]");
        let [citation] = exactly(&doc.citations);
        assert!(citation.prefix.is_empty());
        assert_eq!(citation.suffix, [Inline::Text(" global post".into())]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.suffix, [Inline::Text(" post1".into())]);
        assert_eq!(second.suffix, [Inline::Text(" post2".into())]);
    }
}

// test-org-cite/list-citations
mod list_citations {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("Test [cite:@a]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.children, [Kind::CitationReference]);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_in_paragraph() {
        let doc = parse("Test [cite:@a] [cite:@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(second.children, [Kind::CitationReference]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_footnote() {
        let doc = parse("Test[fn:1]\n[fn:1] [cite:@a]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.children, [Kind::CitationReference]);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a");
        let [footnote_definition] = exactly(&doc.footnote_definitions);
        assert_eq!(footnote_definition.label, "1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_citation() {
        let doc = parse("First[cite:@a] Second[fn:1]\n[fn:1] [cite:@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(second.children, [Kind::CitationReference]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_citation() {
        let doc = parse("First[fn:1] Second[cite:@a]\n[fn:1] [cite:@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(second.children, [Kind::CitationReference]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        let [footnote_reference] = exactly(&doc.footnote_references);
        assert_eq!(footnote_reference.label.as_deref(), Some("1"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_footnotes() {
        let doc = parse("Text[fn:1][fn:2]\n[fn:1] [cite:@a]\n\n[fn:2] [cite:@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(second.children, [Kind::CitationReference]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_footnote_before_citation() {
        let doc = parse("Text[fn:1]\n[fn:1] [fn:2][cite:@a]\n\n[fn:2] [cite:@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(second.children, [Kind::CitationReference]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_footnote_after_citation() {
        let doc = parse("Text[fn:1]\n[fn:1] [cite:@a][fn:2]\n\n[fn:2] [cite:@b]");
        let [first, second] = exactly(&doc.citations);
        assert_eq!(first.children, [Kind::CitationReference]);
        assert_eq!(second.children, [Kind::CitationReference]);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        let [first, second] = exactly(&doc.footnote_references);
        assert_eq!(first.label.as_deref(), Some("1"));
        assert_eq!(second.label.as_deref(), Some("2"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn anonymous_footnote() {
        let doc = parse("Text[fn::[cite:@a]]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.children, [Kind::CitationReference]);
        assert_eq!(citation.parent, Kind::FootnoteReference);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a");
    }
}

// test-org-cite/parse-elements
mod parse_elements {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn heading_only() {
        let doc = parse("* H");
        let [root] = exactly(&doc.roots);
        assert_eq!(root.children, [Kind::Headline]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_before_heading() {
        let doc = parse("Paragraph\n* H");
        let [root] = exactly(&doc.roots);
        assert_eq!(root.children, [Kind::Section, Kind::Headline]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn one_paragraph() {
        let doc = parse("s");
        let [section] = exactly(&doc.sections);
        assert_eq!(section.children, [Kind::Paragraph]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_paragraphs() {
        let doc = parse("Text\n\nText");
        let [section] = exactly(&doc.sections);
        assert_eq!(section.children, [Kind::Paragraph, Kind::Paragraph]);
    }
}

// test-org-cite/parse-objects
mod parse_objects {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn plain_text() {
        let doc = parse("s");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::PlainText]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_after_text() {
        let doc = parse("s *b*");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::PlainText, Kind::Bold]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn link() {
        let doc = parse("[[link]]");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.children, [Kind::Link]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn link_in_prefix_is_literal() {
        let doc = parse("[cite:[[link]] @key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(
            citation_reference.prefix,
            [Inline::Text("[[link]] ".into())]
        );
        assert!(doc.links.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_in_prefix() {
        let doc = parse("[cite:*b* @key]");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.parent, Kind::CitationReference);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Object(Kind::Bold)]);
    }
}
