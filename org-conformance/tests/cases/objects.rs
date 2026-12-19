// SPDX-License-Identifier: GPL-3.0-or-later

// bold-parser
mod bold_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("*bold*");
        assert_eq!(doc.bold_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("*first line\nsecond line*");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(
            bold.contents,
            [Inline::Text("first line\nsecond line".into())]
        );
    }
}

// code-parser
mod code_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("~code~");
        assert_eq!(doc.code_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("~first line\nsecond line~");
        let [code] = exactly(&doc.code_spans);
        assert_eq!(code.value, "first line\nsecond line");
    }
}

// italic-parser
mod italic_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("/italic/");
        assert_eq!(doc.italic_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("/first line\nsecond line/");
        let [italic] = exactly(&doc.italic_spans);
        assert_eq!(
            italic.contents,
            [Inline::Text("first line\nsecond line".into())]
        );
    }
}

// strike-through-parser
mod strike_through_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("+strike-through+");
        assert_eq!(doc.strike_through_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("+first line\nsecond line+");
        let [strike_through] = exactly(&doc.strike_through_spans);
        assert_eq!(
            strike_through.contents,
            [Inline::Text("first line\nsecond line".into())]
        );
    }
}

// underline-parser
mod underline_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("_underline_");
        assert_eq!(doc.underline_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("_first line\nsecond line_");
        let [underline] = exactly(&doc.underline_spans);
        assert_eq!(
            underline.contents,
            [Inline::Text("first line\nsecond line".into())]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested() {
        let doc = parse("__test__");
        let [_, second] = exactly(&doc.underline_spans);
        assert_eq!(second.parent, Kind::Underline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_open_paren() {
        let doc = parse("(_underline_)");
        assert_eq!(doc.underline_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_word_prefix() {
        let doc = parse("x_underline_)");
        assert!(doc.underline_spans.is_empty());
    }
}

// verbatim-parser
mod verbatim_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("=verbatim=");
        assert_eq!(doc.verbatim_spans.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline() {
        let doc = parse("=first line\nsecond line=");
        let [verbatim] = exactly(&doc.verbatim_spans);
        assert_eq!(verbatim.value, "first line\nsecond line");
    }
}

// subscript-parser
mod subscript_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_character() {
        let doc = parse("a_b");
        assert_eq!(doc.subscripts.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn braced() {
        let doc = parse("a_{b}");
        assert_eq!(doc.subscripts.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_subscripts() {
        let doc = parse("a_b and c_d");
        assert_eq!(doc.subscripts.len(), 2);
    }
}

// superscript-parser
mod superscript_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single_character() {
        let doc = parse("a^b");
        assert_eq!(doc.superscripts.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn braced() {
        let doc = parse("a^{b}");
        assert_eq!(doc.superscripts.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_superscripts() {
        let doc = parse("a^b and c^d");
        assert_eq!(doc.superscripts.len(), 2);
    }
}

// line-break-parser
mod line_break_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_backslashes() {
        let doc = parse(r"Text \\");
        assert_eq!(doc.line_breaks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_spaces() {
        let doc = parse(r"Text \\  ");
        assert_eq!(doc.line_breaks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_three_backslashes() {
        let doc = parse(r"Text \\\");
        assert!(doc.line_breaks.is_empty());
    }
}

// statistics-cookie
mod statistics_cookie {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn fraction() {
        let doc = parse("[1/2]");
        assert_eq!(doc.statistics_cookies.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn percentage() {
        let doc = parse("[33%]");
        assert_eq!(doc.statistics_cookies.len(), 1);
    }
}

// macro-parser
mod macro_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare_name() {
        let doc = parse("{{{macro}}}");
        assert_eq!(doc.macro_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn arguments() {
        let doc = parse("{{{macro(arg1,arg2)}}}");
        assert_eq!(doc.macro_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_comma() {
        let doc = parse(r"{{{macro(arg1\,arg1,arg2)}}}");
        let [macro_call] = exactly(&doc.macro_calls);
        assert_eq!(macro_call.args, ["arg1,arg1", "arg2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_final_comma() {
        let doc = parse(r"{{{macro(C-\,)}}}");
        let [macro_call] = exactly(&doc.macro_calls);
        assert_eq!(macro_call.args, ["C-,"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_backslash_before_comma() {
        let doc = parse(r"{{{macro(C-\\,)}}}");
        let [macro_call] = exactly(&doc.macro_calls);
        assert_eq!(macro_call.args, [r"C-\", ""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_backslash() {
        let doc = parse(r"{{{macro(\)}}}");
        let [macro_call] = exactly(&doc.macro_calls);
        assert_eq!(macro_call.args, [r"\"]);
    }
}

// export-snippet-parser
mod export_snippet_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn backend_and_contents() {
        let doc = parse("@@backend:contents@@");
        let [export_snippet] = exactly(&doc.export_snippets);
        assert_eq!(export_snippet.backend, "backend");
        assert_eq!(export_snippet.value, "contents");
    }
}

// entity-parser
mod entity_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn builtin() {
        let doc = parse(r"\sin");
        assert_eq!(doc.entities.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn spaces_after_underscore() {
        let doc = parse(r"\_   Foo");
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.name, "_   ");
    }

    #[test]
    #[ignore = "parser pending"]
    fn spaces_before_braces() {
        let doc = parse(r"\_   {}Foo");
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.name, "_   ");
        assert!(!entity.use_brackets);
    }

    #[test]
    #[ignore = "parser pending"]
    fn braced_entity_before_text() {
        let doc = parse(r"\alpha{}text");
        let [entity] = exactly(&doc.entities);
        assert!(entity.use_brackets);
    }

    #[test]
    #[ignore = "parser pending"]
    fn user_defined() {
        let doc = parse_with(r"\test", Setup::UserEntity);
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.name, "test");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_entities_in_bold() {
        let doc = parse(r"*\alpha \beta*");
        let [first, second] = exactly(&doc.entities);
        assert_eq!(first.name, "alpha");
        assert_eq!(second.name, "beta");
        assert_eq!(second.parent, Kind::Bold);
    }
}
