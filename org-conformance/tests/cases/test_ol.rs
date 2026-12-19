// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-link/unescape
mod unescape {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn plain() {
        let doc = parse("[[foo]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "foo");
    }

    #[test]
    #[ignore = "parser pending"]
    fn literal_backslash() {
        let doc = parse(r"[[foo\bar]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"foo\bar");
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_close_bracket() {
        let doc = parse(r"[[foo\]bar]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "foo]bar");
    }

    #[test]
    #[ignore = "parser pending"]
    fn backslash_then_close_bracket() {
        let doc = parse(r"[[foo\\\]]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"foo\]");
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_description_separator() {
        let doc = parse(r"[[foo\\\][]]");
        assert!(objects!(&doc, O::Link(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn consecutive_closing_brackets() {
        let doc = parse(r"[[foo\\\]\]bar]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"foo\]]bar");
    }

    #[test]
    #[ignore = "parser pending"]
    fn consecutive_opening_brackets() {
        let doc = parse(r"[[foo\\\[\[bar]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"foo\[[bar");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_bracket_pair() {
        let doc = parse(r"[[foo\\\[\]bar]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"foo\[]bar");
    }

    #[test]
    #[ignore = "parser pending"]
    fn final_backslash() {
        let doc = parse(r"[[foo\\]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, r"foo\");
    }

    #[test]
    #[ignore = "parser pending"]
    fn bracketed_path() {
        let doc = parse(r"[[\[foo\]]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "[foo]");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_brackets() {
        let doc = parse(r"[[\[\[\[foo\]\]\]]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "[[[foo]]]");
    }

    #[test]
    #[ignore = "parser pending"]
    fn embedded_bracket_link() {
        let doc = parse(r"[[\[\[foo\]\] bar]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "[[foo]] bar");
    }
}

// test-org-link/update-radio-target-regexp
mod update_radio_target_regexp {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn initial_target() {
        let doc = parse_with("<<<radio>>>\n\nParagraph\n\nradio", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "radio");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn replacement_target() {
        let doc = parse_with("<<<new>>>\n\nParagraph\n\nnew", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "new");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "new");
    }
}

// test-org-link/plain-link-re
mod plain_link_re {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn parenthesized_url() {
        let doc = parse("(https://example.com)");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//example.com");
        assert_eq!(link.kind, "https");
    }

    #[test]
    #[ignore = "parser pending"]
    fn balanced_pair_at_end() {
        let doc = parse("(Some text https://example.com/qwe())");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//example.com/qwe()");
        assert_eq!(link.kind, "https");
    }

    #[test]
    #[ignore = "parser pending"]
    fn doi_with_parentheses() {
        let doc = parse("https://doi.org/10.1016/0160-791x(79)90023-x");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//doi.org/10.1016/0160-791x(79)90023-x");
        assert_eq!(link.kind, "https");
    }

    #[test]
    #[ignore = "parser pending"]
    fn relative_file() {
        let doc = parse("The file:aa link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "aa");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn parenthesized_file() {
        let doc = parse("The file:a(b)c link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "a(b)c");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_pair() {
        let doc = parse("The file:a() link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "a()");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_pairs() {
        let doc = parse("The file:aa((a)) link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "aa((a))");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_empty_pairs() {
        let doc = parse("The file:aa(()) link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "aa(())");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn absolute_file() {
        let doc = parse("The file:/a link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "/a");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_slash() {
        let doc = parse("The file:/a/ link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "/a/");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn scheme_and_slashes() {
        let doc = parse("The http:// link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//");
        assert_eq!(link.kind, "http");
    }

    #[test]
    #[ignore = "parser pending"]
    fn parenthesized_file_sentence() {
        let doc = parse("The (some file:ab) link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "ab");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_close_paren() {
        let doc = parse("The file:aa) link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "aa");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_open_paren() {
        let doc = parse("The file:aa( link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "aa");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_pairs() {
        let doc = parse("The http://foo.com/more_(than)_one_(parens) link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//foo.com/more_(than)_one_(parens)");
        assert_eq!(link.kind, "http");
    }

    #[test]
    #[ignore = "parser pending"]
    fn fragment_after_parens() {
        let doc = parse("The http://foo.com/blah_(wikipedia)#cite-1 link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//foo.com/blah_(wikipedia)#cite-1");
        assert_eq!(link.kind, "http");
    }

    #[test]
    #[ignore = "parser pending"]
    fn fragment_after_text() {
        let doc = parse("The http://foo.com/blah_(wikipedia)_blah#cite-1 link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//foo.com/blah_(wikipedia)_blah#cite-1");
        assert_eq!(link.kind, "http");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unicode_in_parens() {
        let doc = parse("The http://foo.com/unicode_(✪)_in_parens link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//foo.com/unicode_(✪)_in_parens");
        assert_eq!(link.kind, "http");
    }

    #[test]
    #[ignore = "parser pending"]
    fn query_after_parens() {
        let doc = parse("The http://foo.com/(something)?after=parens link");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//foo.com/(something)?after=parens");
        assert_eq!(link.kind, "http");
    }
}
