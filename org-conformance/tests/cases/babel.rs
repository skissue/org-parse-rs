// SPDX-License-Identifier: GPL-3.0-or-later

// babel-call-parser
mod babel_call_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn named_call() {
        let doc = parse("#+CALL: test()");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(call.as_ref().map(|c| c.name), Some("test"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase_keyword() {
        let doc = parse("#+call: test()");
        assert_eq!(elements!(&doc, E::BabelCall { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+CALL: test()\n ");
        let [babel_call] = exactly(elements!(&doc, E::BabelCall { .. }));
        assert_eq!(babel_call.span.end, 16);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_header() {
        let doc = parse("#+CALL: test[:results output]()");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(
            call.as_ref().and_then(|c| c.inside_header),
            Some(":results output")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn header_with_table_slice() {
        let doc = parse("#+CALL: test[:results output, a=table[1:2], b=2]()");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(
            call.as_ref().and_then(|c| c.inside_header),
            Some(":results output, a=table[1:2], b=2")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_argument() {
        let doc = parse("#+CALL: test(n=4)");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(call.as_ref().map_or("", |c| c.arguments), "n=4");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_call() {
        let doc = parse("#+CALL: test(test())");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(call.as_ref().map_or("", |c| c.arguments), "test()");
    }

    #[test]
    #[ignore = "parser pending"]
    fn post_call_is_not_an_argument() {
        let doc = parse("#+CALL: test(a=1) :post another-call()");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(call.as_ref().map_or("", |c| c.arguments), "a=1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn end_header() {
        let doc = parse("#+CALL: test() :results html");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(
            call.as_ref().and_then(|c| c.end_header),
            Some(":results html")
        );
    }
}

// inline-babel-call-parser
mod inline_babel_call_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_arguments() {
        let doc = parse("call_test()");
        assert_eq!(objects!(&doc, O::InlineBabelCall(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn headers_and_arguments() {
        let doc = parse("call_test[:results output](x=2)[:results html]");
        let [call] = exactly(objects!(&doc, O::InlineBabelCall(call) => call));
        assert_eq!(call.arguments, "x=2");
        assert_eq!(call.name, "test");
        assert_eq!(call.end_header, Some(":results html"));
        assert_eq!(call.inside_header, Some(":results output"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_inside_header() {
        let doc = parse("call_test[:results\noutput](x=2)[:results html]");
        assert_eq!(objects!(&doc, O::InlineBabelCall(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_arguments() {
        let doc = parse("call_test[:results output](x=2\ny=3)[:results html]");
        assert_eq!(objects!(&doc, O::InlineBabelCall(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_end_header() {
        let doc = parse("call_test[:results output](x=2)[:results\nhtml]");
        assert_eq!(objects!(&doc, O::InlineBabelCall(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn quoted_list_in_header() {
        let doc = parse("call_test[:var x='(1)](x=2)");
        assert_eq!(objects!(&doc, O::InlineBabelCall(_)).len(), 1);
    }
}

// inline-src-block-parser
mod inline_src_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn language_and_body() {
        let doc = parse("src_emacs-lisp{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn header() {
        let doc = parse("src_emacs-lisp[:foo bar]{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_space_in_header() {
        let doc = parse("src_emacs-lisp[ :foo bar]{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_header() {
        let doc = parse("src_emacs-lisp[]{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_text_before_body() {
        let doc = parse("src_emacs-lisp[]foo{(+ 1 1)}");
        assert!(objects!(&doc, O::InlineSrcBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_word_prefix() {
        let doc = parse("foosrc_emacs-lisp[]{(+ 1 1)}");
        assert!(objects!(&doc, O::InlineSrcBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_tab_in_language() {
        let doc = parse("src_emacs-\tlisp{(+ 1 1)}");
        assert!(objects!(&doc, O::InlineSrcBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_list_item() {
        let doc = parse("- src_emacs-lisp{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_body() {
        let doc = parse("src_emacs-lisp{(+ 1\n  1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn header_starts_on_next_line() {
        let doc = parse("src_emacs-lisp[\n:foo bar]{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_header() {
        let doc = parse("src_emacs-lisp[:foo\nbar]{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_open_bracket() {
        let doc = parse("src_emacs-lisp{[foo}");
        let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
        assert_eq!(value, "[foo");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_close_bracket() {
        let doc = parse("src_emacs-lisp{foo]}");
        let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
        assert_eq!(value, "foo]");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_open_paren() {
        let doc = parse("src_emacs-lisp{(foo}");
        let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
        assert_eq!(value, "(foo");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_close_paren() {
        let doc = parse("src_emacs-lisp{foo)}");
        let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
        assert_eq!(value, "foo)");
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_index_in_header() {
        let doc = parse("src_emacs-lisp[:var table=t[1,1]]{(+ 1 1)}");
        assert_eq!(objects!(&doc, O::InlineSrcBlock { .. }).len(), 1);
    }
}
