// SPDX-License-Identifier: GPL-3.0-or-later

// latex-environment-parser
mod latex_environment_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn equation() {
        let doc = parse("\\begin{equation}\ne^{i\\pi}+1=0\n\\end{equation}");
        assert_eq!(elements!(&doc, E::LatexEnvironment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_environments() {
        let doc =
            parse("\n\\begin{outer}\n\\begin{inner}\ne^{i\\pi}+1=0\n\\end{inner}\n\\end{outer}");
        let [value] = exactly(elements!(&doc, E::LatexEnvironment(value) => *value));
        assert_eq!(
            value,
            "\\begin{outer}\n\\begin{inner}\ne^{i\\pi}+1=0\n\\end{inner}\n\\end{outer}"
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn optional_argument() {
        let doc = parse("\\begin{theorem}[Euler]\ne^{i\\pi}+1=0\n\\end{theorem}");
        assert_eq!(elements!(&doc, E::LatexEnvironment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn required_argument() {
        let doc = parse("\\begin{env}{arg}\nvalue\n\\end{env}");
        assert_eq!(elements!(&doc, E::LatexEnvironment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn text_after_argument() {
        let doc = parse("\\begin{env}{arg}something\nvalue\n\\end{env}");
        assert_eq!(elements!(&doc, E::LatexEnvironment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse(r"\begin{env}{arg}something\end{env}");
        assert_eq!(elements!(&doc, E::LatexEnvironment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn starred_single_line() {
        let doc = parse(r"\begin{env*}{arg}something\end{env}");
        assert!(elements!(&doc, E::LatexEnvironment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_trailing_text() {
        let doc = parse(r"\begin{env} x \end{env} y");
        assert!(elements!(&doc, E::LatexEnvironment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_leading_text() {
        let doc = parse(r"y \begin{env} x \end{env}");
        assert!(elements!(&doc, E::LatexEnvironment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("\\begin{env}\n\\end{env}\n ");
        let [latex_environment] = exactly(elements!(&doc, E::LatexEnvironment(_)));
        assert_eq!(latex_environment.span.end, 23);
    }
}

// latex-fragment-parser
mod latex_fragment_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn inline_math() {
        let doc = parse("$a$");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_adjacent_letter() {
        let doc = parse("$a$a");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_exclamation() {
        let doc = parse("$a$!");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_comma() {
        let doc = parse("$a$,");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_double_quote() {
        let doc = parse("$a$\"");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_close_paren() {
        let doc = parse("$a$)");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_space() {
        let doc = parse("$a$ ");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn before_apostrophe() {
        let doc = parse("$a$'");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_leading_period() {
        let doc = parse("$.a$");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_leading_comma() {
        let doc = parse("$,a$");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_leading_semicolon() {
        let doc = parse("$;a$");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_leading_space() {
        let doc = parse("$ a$");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_trailing_period() {
        let doc = parse("$a.$");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_trailing_comma() {
        let doc = parse("$a,$");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_trailing_space() {
        let doc = parse("$a $");
        assert!(objects!(&doc, O::LatexFragment(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn double_dollar() {
        let doc = parse("$$a$$");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_parens() {
        let doc = parse(r"\(a\)");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_brackets() {
        let doc = parse(r"\[a\]");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_list_item() {
        let doc = parse("- $x$");
        assert_eq!(objects!(&doc, O::LatexFragment(_)).len(), 1);
    }
}
