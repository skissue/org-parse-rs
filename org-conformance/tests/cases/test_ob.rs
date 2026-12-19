// SPDX-License-Identifier: GPL-3.0-or-later

// test-ob/multi-line-header-regexp
mod multi_line_header_regexp {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn trims_header_value() {
        let doc = parse("   \t #+headers: blah1 blah2 blah3 \t\n\t\n blah4 blah5 blah6 \n");
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "HEADERS");
        assert_eq!(keyword.value, "blah1 blah2 blah3");
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_space_before_colon() {
        let doc = parse("   \t #+headers : blah1 blah2 blah3 \t\n\t\n blah4 blah5 blah6 \n");
        assert!(doc.keywords.is_empty());
    }
}

// test-ob/src-block-regexp
mod src_block_regexp {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn separates_first_switch_from_parameters() {
        let doc = parse(
            "#+begin_src language -n-r-a-b -c :argument-1 yes :argument-2 no\necho this is a test\necho Currently in ' $PWD\n#+end_src",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.language.as_deref(), Some("language"));
        assert_eq!(
            src_block.parameters.as_deref(),
            Some("-r-a-b -c :argument-1 yes :argument-2 no")
        );
        assert_eq!(src_block.switches.as_deref(), Some("-n"));
        assert_eq!(
            src_block.value,
            "echo this is a test\necho Currently in ' $PWD\n"
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_language_case() {
        let doc = parse(
            "#+BEGIN_SRC LANGUAGE -N-R-A-B -C :ARGUMENT-1 YES :ARGUMENT-2 NO\nECHO THIS IS A TEST\nECHO CURRENTLY IN ' $PWD\n#+END_SRC",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.language.as_deref(), Some("LANGUAGE"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_switches() {
        let doc = parse(
            "#+begin_src language :argument-1 yes :argument-2 no\necho this is a test\necho Currently in ' $PWD\n#+end_src",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(
            src_block.parameters.as_deref(),
            Some(":argument-1 yes :argument-2 no")
        );
        assert_eq!(src_block.switches.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn switches_without_header_arguments() {
        let doc = parse(
            "#+begin_src language -n-r-a-b -c \necho this is a test\necho Currently in ' $PWD\n#+end_src",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.parameters.as_deref(), Some("-r-a-b -c"));
        assert_eq!(src_block.switches.as_deref(), Some("-n"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_body() {
        let doc =
            parse("#+begin_src language -n-r-a-b -c :argument-1 yes :argument-2 no\n#+end_src");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.value, "");
    }
}

// test-ob/get-src-block-info-language
mod get_src_block_info_language {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn emacs_lisp() {
        let doc = parse(
            "#+begin_src emacs-lisp :tangle no\n  ;; 94839181-184f-4ff4-a72f-94214df6f5ba\n  (message \"I am code\")\n#+end_src\n",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.language.as_deref(), Some("emacs-lisp"));
    }
}

// test-ob/get-src-block-info-body
mod get_src_block_info_body {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn keeps_indentation() {
        let doc = parse(
            "#+begin_src emacs-lisp :tangle no\n  ;; 94839181-184f-4ff4-a72f-94214df6f5ba\n  (message \"I am code\")\n#+end_src\n",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(
            src_block.value,
            "  ;; 94839181-184f-4ff4-a72f-94214df6f5ba\n  (message \"I am code\")\n"
        );
    }
}

// test-ob/get-src-block-info-tangle
mod get_src_block_info_tangle {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn tangle_parameter() {
        let doc = parse(
            "#+begin_src emacs-lisp :tangle no\n  ;; 94839181-184f-4ff4-a72f-94214df6f5ba\n  (message \"I am code\")\n#+end_src\n",
        );
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.parameters.as_deref(), Some(":tangle no"));
    }
}

// test-ob/org-babel-examplify-region-block
mod org_babel_examplify_region_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn separates_text_and_example() {
        let doc = parse("text to \n#+begin_example\nmake an example of\n#+end_example");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.value, "make an example of\n");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.contents, [Inline::Text("text to \n".into())]);
    }
}
