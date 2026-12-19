// SPDX-License-Identifier: GPL-3.0-or-later

// babel-call-parser
mod babel_call_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn named_call() {
        let doc = parse("#+CALL: test()");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.call.as_deref(), Some("test"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase_keyword() {
        let doc = parse("#+call: test()");
        assert_eq!(doc.babel_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+CALL: test()\n ");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.end, 16);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_header() {
        let doc = parse("#+CALL: test[:results output]()");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.inside_header.as_deref(), Some(":results output"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn header_with_table_slice() {
        let doc = parse("#+CALL: test[:results output, a=table[1:2], b=2]()");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(
            babel_call.inside_header.as_deref(),
            Some(":results output, a=table[1:2], b=2")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn named_argument() {
        let doc = parse("#+CALL: test(n=4)");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.arguments, "n=4");
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_call() {
        let doc = parse("#+CALL: test(test())");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.arguments, "test()");
    }

    #[test]
    #[ignore = "parser pending"]
    fn post_call_is_not_an_argument() {
        let doc = parse("#+CALL: test(a=1) :post another-call()");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.arguments, "a=1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn end_header() {
        let doc = parse("#+CALL: test() :results html");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.end_header.as_deref(), Some(":results html"));
    }
}

// inline-babel-call-parser
mod inline_babel_call_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_arguments() {
        let doc = parse("call_test()");
        assert_eq!(doc.inline_babel_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn headers_and_arguments() {
        let doc = parse("call_test[:results output](x=2)[:results html]");
        let [inline_babel_call] = exactly(&doc.inline_babel_calls);
        assert_eq!(inline_babel_call.arguments, "x=2");
        assert_eq!(inline_babel_call.call, "test");
        assert_eq!(
            inline_babel_call.end_header.as_deref(),
            Some(":results html")
        );
        assert_eq!(
            inline_babel_call.inside_header.as_deref(),
            Some(":results output")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_inside_header() {
        let doc = parse("call_test[:results\noutput](x=2)[:results html]");
        assert_eq!(doc.inline_babel_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_arguments() {
        let doc = parse("call_test[:results output](x=2\ny=3)[:results html]");
        assert_eq!(doc.inline_babel_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_end_header() {
        let doc = parse("call_test[:results output](x=2)[:results\nhtml]");
        assert_eq!(doc.inline_babel_calls.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn quoted_list_in_header() {
        let doc = parse("call_test[:var x='(1)](x=2)");
        assert_eq!(doc.inline_babel_calls.len(), 1);
    }
}

// inline-src-block-parser
mod inline_src_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn language_and_body() {
        let doc = parse("src_emacs-lisp{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn header() {
        let doc = parse("src_emacs-lisp[:foo bar]{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn leading_space_in_header() {
        let doc = parse("src_emacs-lisp[ :foo bar]{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_header() {
        let doc = parse("src_emacs-lisp[]{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_text_before_body() {
        let doc = parse("src_emacs-lisp[]foo{(+ 1 1)}");
        assert!(doc.inline_src_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_word_prefix() {
        let doc = parse("foosrc_emacs-lisp[]{(+ 1 1)}");
        assert!(doc.inline_src_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_tab_in_language() {
        let doc = parse("src_emacs-\tlisp{(+ 1 1)}");
        assert!(doc.inline_src_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_list_item() {
        let doc = parse("- src_emacs-lisp{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_body() {
        let doc = parse("src_emacs-lisp{(+ 1\n  1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn header_starts_on_next_line() {
        let doc = parse("src_emacs-lisp[\n:foo bar]{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiline_header() {
        let doc = parse("src_emacs-lisp[:foo\nbar]{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_open_bracket() {
        let doc = parse("src_emacs-lisp{[foo}");
        let [inline_src_block] = exactly(&doc.inline_src_blocks);
        assert_eq!(inline_src_block.value, "[foo");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_close_bracket() {
        let doc = parse("src_emacs-lisp{foo]}");
        let [inline_src_block] = exactly(&doc.inline_src_blocks);
        assert_eq!(inline_src_block.value, "foo]");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_open_paren() {
        let doc = parse("src_emacs-lisp{(foo}");
        let [inline_src_block] = exactly(&doc.inline_src_blocks);
        assert_eq!(inline_src_block.value, "(foo");
    }

    #[test]
    #[ignore = "parser pending"]
    fn unmatched_close_paren() {
        let doc = parse("src_emacs-lisp{foo)}");
        let [inline_src_block] = exactly(&doc.inline_src_blocks);
        assert_eq!(inline_src_block.value, "foo)");
    }

    #[test]
    #[ignore = "parser pending"]
    fn table_index_in_header() {
        let doc = parse("src_emacs-lisp[:var table=t[1,1]]{(+ 1 1)}");
        assert_eq!(doc.inline_src_blocks.len(), 1);
    }
}
