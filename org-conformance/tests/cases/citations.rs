// SPDX-License-Identifier: GPL-3.0-or-later

// citation-parser
mod citation_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_key() {
        let doc = parse("[cite:@key]");
        assert_eq!(doc.citations.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_reference() {
        let doc = parse("[cite:text]");
        assert!(doc.citations.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn style() {
        let doc = parse("[cite/style:@key]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.style.as_deref(), Some("style"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn three_references() {
        let doc = parse("[cite:@a;@b;@c]");
        assert_eq!(doc.citations.len(), 1);
        let [first, second, third] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
        assert_eq!(third.key, "c");
    }

    #[test]
    #[ignore = "parser pending"]
    fn prefixed_second_reference() {
        let doc = parse("[cite:@a;-@b]");
        assert_eq!(doc.citations.len(), 1);
        let [first, second] = exactly(&doc.citation_references);
        assert_eq!(first.key, "a");
        assert_eq!(second.key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn common_prefix() {
        let doc = parse("[cite:common-prefix;@a]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.prefix, [Inline::Text("common-prefix".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn common_suffix() {
        let doc = parse("[cite:@a;common-suffix]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.suffix, [Inline::Text("common-suffix".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_space_before_separator() {
        let doc = parse("[cite: common-prefix ;@a]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.prefix, [Inline::Text("common-prefix ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_space_after_separator() {
        let doc = parse("[cite: @a; common-suffix ]");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.suffix, [Inline::Text(" common-suffix".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_table_cell() {
        let doc = parse("| [cite:@key] |");
        let [citation] = exactly(&doc.citations);
        assert_eq!(citation.parent, Kind::TableCell);
    }
}

// citation-reference-parser
mod citation_reference_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn simple_key() {
        let doc = parse("[cite:@key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_underscore() {
        let doc = parse("[cite:@_key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "_key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_letter() {
        let doc = parse("[cite:@a]");
        assert_eq!(doc.citation_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unicode_letter() {
        let doc = parse("[cite:@ö]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "ö");
    }

    #[test]
    #[ignore = "parser pending"]
    fn underscore_only() {
        let doc = parse("[cite:@_]");
        assert_eq!(doc.citation_references.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn key_punctuation() {
        let doc = parse("[cite:@a:.#$%&-+?<>~/1]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "a:.#$%&-+?<>~/1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_key() {
        let doc = parse("[cite:@;]");
        assert!(doc.citation_references.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_brackets() {
        let doc = parse("[cite:@[]]");
        assert!(doc.citation_references.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn prefix() {
        let doc = parse("[cite:pre @key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Text("pre ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn suffix() {
        let doc = parse("[cite:@key post]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.suffix, [Inline::Text(" post".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trims_leading_space() {
        let doc = parse("[cite: pre @key]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Text("pre ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_prefix() {
        let doc = parse("[cite:@key1;pre @key2]");
        let [_, second] = exactly(&doc.citation_references);
        assert_eq!(second.prefix, [Inline::Text("pre ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn first_suffix() {
        let doc = parse("[cite:@key1 post;@key2]");
        let [first, _] = exactly(&doc.citation_references);
        assert_eq!(first.suffix, [Inline::Text(" post".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_and_global_prefix() {
        let doc = parse("[cite:global prefix;pre @key1]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.prefix, [Inline::Text("pre ".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_and_global_suffix() {
        let doc = parse("[cite:@key1 post; global suffix]");
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.suffix, [Inline::Text(" post".into())]);
    }
}
