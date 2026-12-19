// SPDX-License-Identifier: GPL-3.0-or-later

// bold-parser
mod bold_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("*bold*");
        assert_eq!(objects!(&doc, O::Bold(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("*first line\nsecond line*");
        let [contents] = exactly(objects!(&doc, O::Bold(contents) => contents));
        assert_objects!(contents, [O::Text("first line\nsecond line")]);
    }
}

// code-parser
mod code_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("~code~");
        assert_eq!(objects!(&doc, O::Code(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("~first line\nsecond line~");
        let [value] = exactly(objects!(&doc, O::Code(value) => *value));
        assert_eq!(value, "first line\nsecond line");
    }
}

// italic-parser
mod italic_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("/italic/");
        assert_eq!(objects!(&doc, O::Italic(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("/first line\nsecond line/");
        let [contents] = exactly(objects!(&doc, O::Italic(contents) => contents));
        assert_objects!(contents, [O::Text("first line\nsecond line")]);
    }
}

// strike-through-parser
mod strike_through_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("+strike-through+");
        assert_eq!(objects!(&doc, O::StrikeThrough(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("+first line\nsecond line+");
        let [contents] = exactly(objects!(&doc, O::StrikeThrough(contents) => contents));
        assert_objects!(contents, [O::Text("first line\nsecond line")]);
    }
}

// underline-parser
mod underline_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("_underline_");
        assert_eq!(objects!(&doc, O::Underline(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("_first line\nsecond line_");
        let [contents] = exactly(objects!(&doc, O::Underline(contents) => contents));
        assert_objects!(contents, [O::Text("first line\nsecond line")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested() {
        let doc = parse("__test__");
        let [_, second_parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Underline(_), .. }), parent) => parent),
        );
        assert!(matches!(
            second_parent,
            Node::Object(Object {
                kind: O::Underline(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_open_paren() {
        let doc = parse("(_underline_)");
        assert_eq!(objects!(&doc, O::Underline(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_word_prefix() {
        let doc = parse("x_underline_)");
        assert!(objects!(&doc, O::Underline(_)).is_empty());
    }
}

// verbatim-parser
mod verbatim_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("=verbatim=");
        assert_eq!(objects!(&doc, O::Verbatim(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("=first line\nsecond line=");
        let [value] = exactly(objects!(&doc, O::Verbatim(value) => *value));
        assert_eq!(value, "first line\nsecond line");
    }
}

// subscript-parser
mod subscript_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_character() {
        let doc = parse("a_b");
        assert_eq!(objects!(&doc, O::Subscript(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn braced() {
        let doc = parse("a_{b}");
        assert_eq!(objects!(&doc, O::Subscript(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_subscripts() {
        let doc = parse("a_b and c_d");
        assert_eq!(objects!(&doc, O::Subscript(_)).len(), 2);
    }
}

// superscript-parser
mod superscript_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_character() {
        let doc = parse("a^b");
        assert_eq!(objects!(&doc, O::Superscript(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn braced() {
        let doc = parse("a^{b}");
        assert_eq!(objects!(&doc, O::Superscript(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_superscripts() {
        let doc = parse("a^b and c^d");
        assert_eq!(objects!(&doc, O::Superscript(_)).len(), 2);
    }
}

// line-break-parser
mod line_break_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_backslashes() {
        let doc = parse(r"Text \\");
        assert_eq!(objects!(&doc, O::LineBreak).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_spaces() {
        let doc = parse(r"Text \\  ");
        assert_eq!(objects!(&doc, O::LineBreak).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_three_backslashes() {
        let doc = parse(r"Text \\\");
        assert!(objects!(&doc, O::LineBreak).is_empty());
    }
}

// statistics-cookie
mod statistics_cookie {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn fraction() {
        let doc = parse("[1/2]");
        assert_eq!(objects!(&doc, O::StatisticsCookie(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn percentage() {
        let doc = parse("[33%]");
        assert_eq!(objects!(&doc, O::StatisticsCookie(_)).len(), 1);
    }
}

// macro-parser
mod macro_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare_name() {
        let doc = parse("{{{macro}}}");
        assert_eq!(objects!(&doc, O::Macro { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn arguments() {
        let doc = parse("{{{macro(arg1,arg2)}}}");
        assert_eq!(objects!(&doc, O::Macro { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_comma() {
        let doc = parse(r"{{{macro(arg1\,arg1,arg2)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["arg1,arg1", "arg2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_final_comma() {
        let doc = parse(r"{{{macro(C-\,)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["C-,"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_backslash_before_comma() {
        let doc = parse(r"{{{macro(C-\\,)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, [r"C-\", ""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_backslash() {
        let doc = parse(r"{{{macro(\)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, [r"\"]);
    }
}

// export-snippet-parser
mod export_snippet_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn backend_and_contents() {
        let doc = parse("@@backend:contents@@");
        let [(backend, value)] =
            exactly(objects!(&doc, O::ExportSnippet { backend, value } => (*backend, *value)));
        assert_eq!(backend, "backend");
        assert_eq!(value, "contents");
    }
}

// entity-parser
mod entity_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn builtin() {
        let doc = parse(r"\sin");
        assert_eq!(objects!(&doc, O::Entity { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn spaces_after_underscore() {
        let doc = parse(r"\_   Foo");
        let [name] = exactly(objects!(&doc, O::Entity { name, .. } => *name));
        assert_eq!(name, "_   ");
    }

    #[test]
    #[ignore = "parser pending"]
    fn spaces_before_braces() {
        let doc = parse(r"\_   {}Foo");
        let [(braces, name)] =
            exactly(objects!(&doc, O::Entity { name, braces } => (*braces, *name)));
        assert_eq!(name, "_   ");
        assert!(!braces);
    }

    #[test]
    #[ignore = "parser pending"]
    fn braced_entity_before_text() {
        let doc = parse(r"\alpha{}text");
        let [braces] = exactly(objects!(&doc, O::Entity { braces, .. } => *braces));
        assert!(braces);
    }

    #[test]
    #[ignore = "parser pending"]
    fn user_defined() {
        let doc = parse_with(r"\test", Setup::UserEntity);
        let [name] = exactly(objects!(&doc, O::Entity { name, .. } => *name));
        assert_eq!(name, "test");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_entities_in_bold() {
        let doc = parse(r"*\alpha \beta*");
        let [(first_name, _), (second_name, second_parent)] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Entity { name, .. }, .. }), parent) => (*name, parent)),
        );
        assert_eq!(first_name, "alpha");
        assert_eq!(second_name, "beta");
        assert!(matches!(
            second_parent,
            Node::Object(Object {
                kind: O::Bold(_),
                ..
            })
        ));
    }
}
