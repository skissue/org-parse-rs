// SPDX-License-Identifier: GPL-3.0-or-later

// center-block-parser
mod center_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+BEGIN_CENTER\nText\n#+END_CENTER");
        assert_eq!(doc.center_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_center\nText\n#+end_center");
        assert_eq!(doc.center_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_CENTER");
        assert!(doc.center_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_CENTER\nC\n#+END_CENTER\n ");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.end, 31);
    }
}

// comment-block-parser
mod comment_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+BEGIN_COMMENT\nText\n#+END_COMMENT");
        assert_eq!(doc.comment_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_comment\nText\n#+end_comment");
        assert_eq!(doc.comment_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_COMMENT");
        assert!(doc.comment_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_COMMENT\nC\n#+END_COMMENT\n ");
        let [comment_block] = exactly(&doc.comment_blocks);
        assert_eq!(comment_block.end, 33);
    }
}

// dynamic-block-parser
mod dynamic_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn named_parameters() {
        let doc = parse("#+BEGIN: myblock :param1 val1 :param2 val2\nText\n#+END:");
        assert_eq!(doc.dynamic_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn dashes_in_name() {
        let doc = parse("#+BEGIN: block-with-dashes :param1 val1 :param2 val2\nText\n#+END:");
        let [dynamic_block] = exactly(&doc.dynamic_blocks);
        assert_eq!(dynamic_block.block_name, "block-with-dashes");
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin: myblock :param1 val1 :param2 val2\nText\n#+end:");
        assert_eq!(doc.dynamic_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN: myblock :param1 val1 :param2 val2");
        assert!(doc.dynamic_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN: myblock :param val1\nC\n#+END:\n  ");
        let [dynamic_block] = exactly(&doc.dynamic_blocks);
        assert_eq!(dynamic_block.end, 40);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_name() {
        let doc = parse("#+BEGIN:\n\n#+END:\n");
        assert!(doc.dynamic_blocks.is_empty());
    }
}

// example-block-parser
mod example_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+BEGIN_EXAMPLE\nText\n#+END_EXAMPLE");
        assert_eq!(doc.example_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_EXAMPLE");
        assert!(doc.example_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn removes_escape_commas() {
        let doc = parse("#+BEGIN_EXAMPLE\n,* Headline\n ,#+keyword:\nText\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.value, "* Headline\n #+keyword:\nText\n");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_EXAMPLE\nC\n#+END_EXAMPLE\n ");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.end, 33);
    }
}

// block-switches
mod block_switches {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn source_defaults() {
        let doc = parse("#+BEGIN_SRC emacs-lisp\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.number_lines, None);
        assert!(!src_block.preserve_indent);
        assert!(src_block.retain_labels);
        assert!(src_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_preserves_indent() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -i\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert!(src_block.preserve_indent);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_defaults() {
        let doc = parse("#+BEGIN_EXAMPLE\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.number_lines, None);
        assert!(!example_block.preserve_indent);
        assert!(example_block.retain_labels);
        assert!(example_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_preserves_indent() {
        let doc = parse("#+BEGIN_EXAMPLE -i\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert!(example_block.preserve_indent);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_keeps_labels_without_using_them() {
        let doc = parse("#+BEGIN_EXAMPLE -n -r -k\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.number_lines, Some(("new".into(), 0)));
        assert!(example_block.retain_labels);
        assert!(!example_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_keeps_labels_without_using_them() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -n -r -k\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.number_lines, Some(("new".into(), 0)));
        assert!(src_block.retain_labels);
        assert!(!src_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_removes_labels_with_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE -n -r\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.number_lines, Some(("new".into(), 0)));
        assert!(!example_block.retain_labels);
        assert!(!example_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_removes_labels_with_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -n -r\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.number_lines, Some(("new".into(), 0)));
        assert!(!src_block.retain_labels);
        assert!(!src_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_starts_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE -n\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.number_lines, Some(("new".into(), 0)));
        assert!(example_block.retain_labels);
        assert!(example_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_starts_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -n\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.number_lines, Some(("new".into(), 0)));
        assert!(src_block.retain_labels);
        assert!(src_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_continues_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE +n\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.number_lines, Some(("continued".into(), 0)));
        assert!(example_block.retain_labels);
        assert!(example_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_continues_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp +n\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.number_lines, Some(("continued".into(), 0)));
        assert!(src_block.retain_labels);
        assert!(src_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_removes_labels_without_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE -r\nText.\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.number_lines, None);
        assert!(!example_block.retain_labels);
        assert!(!example_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_removes_labels_without_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -r\n(+ 1 1)\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.number_lines, None);
        assert!(!src_block.retain_labels);
        assert!(!src_block.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_custom_label_format() {
        let doc = parse("#+BEGIN_EXAMPLE -l \"[ref:%s]\"\nText [ref:text]\n#+END_EXAMPLE");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.label_fmt.as_deref(), Some("[ref:%s]"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_custom_label_format() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -l \"[ref:%s]\"\n(+ 1 1) [ref:text]\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.label_fmt.as_deref(), Some("[ref:%s]"));
    }
}

// export-block-parser
mod export_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase_backend() {
        let doc = parse("#+BEGIN_EXPORT LATEX\nText\n#+END_EXPORT");
        let [export_block] = exactly(&doc.export_blocks);
        assert_eq!(export_block.kind.as_deref(), Some("LATEX"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_export latex\nText\n#+end_export");
        assert_eq!(doc.export_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_EXPORT");
        assert!(doc.export_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_EXPORT latex\nC\n#+END_EXPORT\n ");
        let [export_block] = exactly(&doc.export_blocks);
        assert_eq!(export_block.end, 37);
    }

    #[test]
    #[ignore = "parser pending"]
    fn removes_escape_comma() {
        let doc = parse("#+BEGIN_EXPORT org\n,* H\n#+END_EXPORT\n ");
        let [export_block] = exactly(&doc.export_blocks);
        assert_eq!(export_block.value, "* H\n");
    }
}

// quote-block-parser
mod quote_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+BEGIN_QUOTE\nText\n#+END_QUOTE");
        assert_eq!(doc.quote_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_QUOTE");
        assert!(doc.quote_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_QUOTE\nC\n#+END_QUOTE\n  ");
        let [quote_block] = exactly(&doc.quote_blocks);
        assert_eq!(quote_block.end, 30);
    }
}

// special-block-parser
mod special_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn contains_paragraph() {
        let doc = parse("#+BEGIN_SPECIAL\nText\n#+END_SPECIAL");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.children, [Kind::Paragraph]);
        assert_eq!(special_block.kind, "SPECIAL");
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_case() {
        let doc = parse("#+BEGIN_CaSe\nText\n#+END_CaSe");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.kind, "CaSe");
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_SPECIAL");
        assert!(doc.special_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn star_in_name() {
        let doc = parse("#+BEGIN_SPECIAL*\nContents\n#+END_SPECIAL*");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.kind, "SPECIAL*");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_SPECIAL\nC\n#+END_SPECIAL\n ");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.end, 33);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_body() {
        let doc = parse("#+BEGIN_SPECIAL\n#+END_SPECIAL");
        let [special_block] = exactly(&doc.special_blocks);
        assert!(special_block.children.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trims_parameters() {
        let doc = parse("#+BEGIN_SPECIAL* s  p   :w 3   \nContent.\n#+END_SPECIAL*");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.parameters.as_deref(), Some("s  p   :w 3"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_parameters() {
        let doc = parse("#+BEGIN_SPECIAL*     \t   \nContent.\n#+END_SPECIAL*");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.parameters.as_deref(), None);
    }
}

// src-block-parser
mod src_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+BEGIN_SRC org\nText\n#+END_SRC");
        assert_eq!(doc.src_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_SRC");
        assert!(doc.src_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn removes_escape_commas() {
        let doc = parse("#+BEGIN_SRC org\n,* Headline\n ,#+keyword\nText\n#+END_SRC");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.value, "* Headline\n #+keyword\nText\n");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_SRC emacs-lisp\nC\n#+END_SRC\n ");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.end, 36);
    }
}

// verse-block-parser
mod verse_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+BEGIN_VERSE\nVerse block\n#+END_VERSE");
        assert_eq!(doc.verse_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_verse\nVerse block\n#+end_verse");
        assert_eq!(doc.verse_blocks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn contains_entity() {
        let doc = parse("#+BEGIN_VERSE\nVerse \\alpha\n#+END_VERSE");
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.parent, Kind::VerseBlock);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_VERSE");
        assert!(doc.verse_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_VERSE\nC\n#+END_VERSE\n ");
        let [verse_block] = exactly(&doc.verse_blocks);
        assert_eq!(verse_block.end, 29);
    }
}
