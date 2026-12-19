// SPDX-License-Identifier: GPL-3.0-or-later

// target-parser
mod target_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn double_angles() {
        let doc = parse("<<target>>");
        assert_eq!(objects!(&doc, O::Target(_)).len(), 1);
    }
}

// radio-target-parser
mod radio_target_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn plain() {
        let doc = parse("<<<radio>>>");
        assert_eq!(objects!(&doc, O::RadioTarget { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_entity() {
        let doc = parse(r"<<<radio \alpha>>>");
        assert_eq!(objects!(&doc, O::RadioTarget { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_entity() {
        let doc = parse(r"<<<\alpha radio>>>");
        assert_eq!(objects!(&doc, O::RadioTarget { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_leading_space() {
        let doc = parse("<<< radio>>>");
        assert!(objects!(&doc, O::RadioTarget { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_trailing_space() {
        let doc = parse("<<<radio >>>");
        assert!(objects!(&doc, O::RadioTarget { .. }).is_empty());
    }
}

// link-parser
mod link_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn radio_link() {
        let doc = parse_with("<<<radio>>>A radio link", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_radio_targets() {
        let doc = parse_with("<<<radio>>><<<radio2>>><<<foo>>>A radio link", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn split_radio_regexp() {
        let doc = parse_with(
            "<<<radio>>><<<radio2>>><<<foo>>>A radio link",
            Setup::RadioLimit9,
        );
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn radio_target_in_heading() {
        let doc: Document = parse_with("* <<<a>>>\na-bug", Setup::Radio);
        assert_eq!(doc.source, "* <<<a>>>\na-bug");
        assert_eq!(doc.headings.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn radio_inside_bold() {
        let doc = parse_with("* <<<radio>>>\n*radio*", Setup::Radio);
        assert_eq!(objects!(&doc, O::Bold(_)).len(), 1);
        let [(link, parent)] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Link(link), .. }), parent) => (link, parent)),
        );
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::Bold(_),
                ..
            })
        ));
        assert_eq!(link.kind, "radio");
    }

    #[test]
    #[ignore = "parser pending"]
    fn bracket_description() {
        let doc = parse("[[https://orgmode.org][Orgmode.org]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_objects!(link.contents, [O::Text("Orgmode.org")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn bracket_protocol() {
        let doc = parse("[[https://orgmode.org]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "https");
    }

    #[test]
    #[ignore = "parser pending"]
    fn expands_abbreviation() {
        let doc = parse_with("[[Org:worg]]", Setup::Abbreviation);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//orgmode.org/worg");
    }

    #[test]
    #[ignore = "parser pending"]
    fn translates_path() {
        let doc = parse_with("[[https://orgmode.org]]", Setup::Translation);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "127.0.0.1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_id() {
        let doc = parse("[[#some-id]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "custom-id");
    }

    #[test]
    #[ignore = "parser pending"]
    fn code_reference() {
        let doc = parse("[[(reference)]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "coderef");
    }

    #[test]
    #[ignore = "parser pending"]
    fn fuzzy_target() {
        let doc = parse("[[target-or-title]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "fuzzy");
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_search() {
        let doc = parse("[[file:projects.org::*task title]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "projects.org");
        assert_eq!(link.search_option.as_deref(), Some("*task title"));
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_application() {
        let doc = parse("[[file+emacs:projects.org]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.application.as_deref(), Some("emacs"));
        assert_eq!(link.path, "projects.org");
        assert_eq!(link.kind, "file");
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_uri() {
        let doc = parse("[[file:///notes/projects.org]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "/notes/projects.org");
    }

    #[test]
    #[ignore = "parser pending"]
    fn absolute_file_path() {
        let doc = parse("[[file:/notes/projects.org]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "/notes/projects.org");
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_shell_path() {
        let doc = parse("[[shell:ls\n*.org]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "ls *.org");
    }

    #[test]
    #[ignore = "parser pending"]
    fn plain_url() {
        let doc = parse("A link: https://orgmode.org");
        assert_eq!(objects!(&doc, O::Link(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn angle_url() {
        let doc = parse("A link: <https://orgmode.org>");
        assert_eq!(objects!(&doc, O::Link(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_angle_url() {
        let doc = parse("A link: <https://orgmode\n.org>");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "//orgmode.org");
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_abbreviation() {
        let doc = parse("#+LINK: orgmode https://www.orgmode.org/\n[[orgmode:#docs]]");
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "https");
    }

    #[test]
    #[ignore = "parser pending"]
    fn quoted_abbreviation_name() {
        let doc = parse(
            "#+LINK: \"Nu Html Checker\" https://validator.w3.org/nu/?doc=%h\n              [[Nu Html Checker:test]]",
        );
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.kind, "https");
    }

    #[test]
    #[ignore = "parser pending"]
    fn abbreviation_in_heading() {
        let doc = parse("#+LINK: orgmode https://www.orgmode.org/\n* H [[orgmode:#docs]]");
        let [(link, parent)] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Link(link), .. }), parent) => (link, parent)),
        );
        assert!(matches!(parent, Node::Headline(_)));
        assert_eq!(link.kind, "https");
    }
}
