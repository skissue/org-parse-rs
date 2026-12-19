// SPDX-License-Identifier: GPL-3.0-or-later

// citation-parser
mod citation_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_key() {
        let doc = parse("[cite:@key]");
        assert_eq!(objects!(&doc, O::Citation { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_reference() {
        let doc = parse("[cite:text]");
        assert!(objects!(&doc, O::Citation { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn style() {
        let doc = parse("[cite/style:@key]");
        let [style] = exactly(objects!(&doc, O::Citation { style, .. } => *style));
        assert_eq!(style, Some("style"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn three_references() {
        let doc = parse("[cite:@a;@b;@c]");
        assert_eq!(objects!(&doc, O::Citation { .. }).len(), 1);
        let [first_key, second_key, third_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
        assert_eq!(third_key, "c");
    }

    #[test]
    #[ignore = "parser pending"]
    fn prefixed_second_reference() {
        let doc = parse("[cite:@a;-@b]");
        assert_eq!(objects!(&doc, O::Citation { .. }).len(), 1);
        let [first_key, second_key] =
            exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(first_key, "a");
        assert_eq!(second_key, "b");
    }

    #[test]
    #[ignore = "parser pending"]
    fn common_prefix() {
        let doc = parse("[cite:common-prefix;@a]");
        let [prefix] = exactly(objects!(&doc, O::Citation { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("common-prefix")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn common_suffix() {
        let doc = parse("[cite:@a;common-suffix]");
        let [suffix] = exactly(objects!(&doc, O::Citation { suffix, .. } => suffix));
        assert_objects!(suffix, [O::Text("common-suffix")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_space_before_separator() {
        let doc = parse("[cite: common-prefix ;@a]");
        let [prefix] = exactly(objects!(&doc, O::Citation { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("common-prefix ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_space_after_separator() {
        let doc = parse("[cite: @a; common-suffix ]");
        let [suffix] = exactly(objects!(&doc, O::Citation { suffix, .. } => suffix));
        assert_objects!(suffix, [O::Text(" common-suffix")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_table_cell() {
        let doc = parse("| [cite:@key] |");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Citation { .. }, .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Cell(_)));
    }
}

// citation-reference-parser
mod citation_reference_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn simple_key() {
        let doc = parse("[cite:@key]");
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_underscore() {
        let doc = parse("[cite:@_key]");
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "_key");
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_letter() {
        let doc = parse("[cite:@a]");
        assert_eq!(objects!(&doc, O::CitationReference { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unicode_letter() {
        let doc = parse("[cite:@ö]");
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "ö");
    }

    #[test]
    #[ignore = "parser pending"]
    fn underscore_only() {
        let doc = parse("[cite:@_]");
        assert_eq!(objects!(&doc, O::CitationReference { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn key_punctuation() {
        let doc = parse("[cite:@a:.#$%&-+?<>~/1]");
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "a:.#$%&-+?<>~/1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_key() {
        let doc = parse("[cite:@;]");
        assert!(objects!(&doc, O::CitationReference { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_brackets() {
        let doc = parse("[cite:@[]]");
        assert!(objects!(&doc, O::CitationReference { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn prefix() {
        let doc = parse("[cite:pre @key]");
        let [prefix] = exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("pre ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn suffix() {
        let doc = parse("[cite:@key post]");
        let [suffix] = exactly(objects!(&doc, O::CitationReference { suffix, .. } => suffix));
        assert_objects!(suffix, [O::Text(" post")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trims_leading_space() {
        let doc = parse("[cite: pre @key]");
        let [prefix] = exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("pre ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn second_prefix() {
        let doc = parse("[cite:@key1;pre @key2]");
        let [_, second_prefix] =
            exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(second_prefix, [O::Text("pre ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn first_suffix() {
        let doc = parse("[cite:@key1 post;@key2]");
        let [first_suffix, _] =
            exactly(objects!(&doc, O::CitationReference { suffix, .. } => suffix));
        assert_objects!(first_suffix, [O::Text(" post")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_and_global_prefix() {
        let doc = parse("[cite:global prefix;pre @key1]");
        let [prefix] = exactly(objects!(&doc, O::CitationReference { prefix, .. } => prefix));
        assert_objects!(prefix, [O::Text("pre ")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn local_and_global_suffix() {
        let doc = parse("[cite:@key1 post; global suffix]");
        let [suffix] = exactly(objects!(&doc, O::CitationReference { suffix, .. } => suffix));
        assert_objects!(suffix, [O::Text(" post")]);
    }
}
