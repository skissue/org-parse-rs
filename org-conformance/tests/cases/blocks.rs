// SPDX-License-Identifier: GPL-3.0-or-later

// center-block-parser
mod center_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+BEGIN_CENTER\nText\n#+END_CENTER");
        assert_eq!(elements!(&doc, E::CenterBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_center\nText\n#+end_center");
        assert_eq!(elements!(&doc, E::CenterBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_CENTER");
        assert!(elements!(&doc, E::CenterBlock(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_CENTER\nC\n#+END_CENTER\n ");
        let [center_block] = exactly(elements!(&doc, E::CenterBlock(_)));
        assert_eq!(center_block.span.end, 31);
    }
}

// comment-block-parser
mod comment_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+BEGIN_COMMENT\nText\n#+END_COMMENT");
        assert_eq!(elements!(&doc, E::CommentBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_comment\nText\n#+end_comment");
        assert_eq!(elements!(&doc, E::CommentBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_COMMENT");
        assert!(elements!(&doc, E::CommentBlock(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_COMMENT\nC\n#+END_COMMENT\n ");
        let [comment_block] = exactly(elements!(&doc, E::CommentBlock(_)));
        assert_eq!(comment_block.span.end, 33);
    }
}

// dynamic-block-parser
mod dynamic_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn named_parameters() {
        let doc = parse("#+BEGIN: myblock :param1 val1 :param2 val2\nText\n#+END:");
        assert_eq!(elements!(&doc, E::DynamicBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn dashes_in_name() {
        let doc = parse("#+BEGIN: block-with-dashes :param1 val1 :param2 val2\nText\n#+END:");
        let [name] = exactly(elements!(&doc, E::DynamicBlock { name, .. } => *name));
        assert_eq!(name, "block-with-dashes");
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin: myblock :param1 val1 :param2 val2\nText\n#+end:");
        assert_eq!(elements!(&doc, E::DynamicBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN: myblock :param1 val1 :param2 val2");
        assert!(elements!(&doc, E::DynamicBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN: myblock :param val1\nC\n#+END:\n  ");
        let [dynamic_block] = exactly(elements!(&doc, E::DynamicBlock { .. }));
        assert_eq!(dynamic_block.span.end, 40);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_name() {
        let doc = parse("#+BEGIN:\n\n#+END:\n");
        assert!(elements!(&doc, E::DynamicBlock { .. }).is_empty());
    }
}

// example-block-parser
mod example_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+BEGIN_EXAMPLE\nText\n#+END_EXAMPLE");
        assert_eq!(elements!(&doc, E::ExampleBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_EXAMPLE");
        assert!(elements!(&doc, E::ExampleBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn removes_escape_commas() {
        let doc = parse("#+BEGIN_EXAMPLE\n,* Headline\n ,#+keyword:\nText\n#+END_EXAMPLE");
        let [value] = exactly(elements!(&doc, E::ExampleBlock { value, .. } => value.as_ref()));
        assert_eq!(value, "* Headline\n #+keyword:\nText\n");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_EXAMPLE\nC\n#+END_EXAMPLE\n ");
        let [example_block] = exactly(elements!(&doc, E::ExampleBlock { .. }));
        assert_eq!(example_block.span.end, 33);
    }
}

// block-switches
mod block_switches {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn source_defaults() {
        let doc = parse("#+BEGIN_SRC emacs-lisp\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(switches.numbering.is_none());
        assert!(!switches.preserve_indent);
        assert!(switches.retain_labels);
        assert!(switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_preserves_indent() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -i\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(switches.preserve_indent);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_defaults() {
        let doc = parse("#+BEGIN_EXAMPLE\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(switches.numbering.is_none());
        assert!(!switches.preserve_indent);
        assert!(switches.retain_labels);
        assert!(switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_preserves_indent() {
        let doc = parse("#+BEGIN_EXAMPLE -i\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(switches.preserve_indent);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_keeps_labels_without_using_them() {
        let doc = parse("#+BEGIN_EXAMPLE -n -r -k\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::New(0))));
        assert!(switches.retain_labels);
        assert!(!switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_keeps_labels_without_using_them() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -n -r -k\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::New(0))));
        assert!(switches.retain_labels);
        assert!(!switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_removes_labels_with_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE -n -r\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::New(0))));
        assert!(!switches.retain_labels);
        assert!(!switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_removes_labels_with_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -n -r\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::New(0))));
        assert!(!switches.retain_labels);
        assert!(!switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_starts_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE -n\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::New(0))));
        assert!(switches.retain_labels);
        assert!(switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_starts_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -n\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::New(0))));
        assert!(switches.retain_labels);
        assert!(switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_continues_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE +n\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::Continued(0))));
        assert!(switches.retain_labels);
        assert!(switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_continues_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp +n\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(matches!(switches.numbering, Some(Numbering::Continued(0))));
        assert!(switches.retain_labels);
        assert!(switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_removes_labels_without_numbering() {
        let doc = parse("#+BEGIN_EXAMPLE -r\nText.\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert!(switches.numbering.is_none());
        assert!(!switches.retain_labels);
        assert!(!switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_removes_labels_without_numbering() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -r\n(+ 1 1)\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert!(switches.numbering.is_none());
        assert!(!switches.retain_labels);
        assert!(!switches.use_labels);
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_custom_label_format() {
        let doc = parse("#+BEGIN_EXAMPLE -l \"[ref:%s]\"\nText [ref:text]\n#+END_EXAMPLE");
        let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
        assert_eq!(switches.label_format, Some("[ref:%s]"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn source_custom_label_format() {
        let doc = parse("#+BEGIN_SRC emacs-lisp -l \"[ref:%s]\"\n(+ 1 1) [ref:text]\n#+END_SRC");
        let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
        assert_eq!(switches.label_format, Some("[ref:%s]"));
    }
}

// export-block-parser
mod export_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase_backend() {
        let doc = parse("#+BEGIN_EXPORT LATEX\nText\n#+END_EXPORT");
        let [backend] =
            exactly(elements!(&doc, E::ExportBlock { backend, .. } => backend.as_deref()));
        assert_eq!(backend, Some("LATEX"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_export latex\nText\n#+end_export");
        assert_eq!(elements!(&doc, E::ExportBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_EXPORT");
        assert!(elements!(&doc, E::ExportBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_EXPORT latex\nC\n#+END_EXPORT\n ");
        let [export_block] = exactly(elements!(&doc, E::ExportBlock { .. }));
        assert_eq!(export_block.span.end, 37);
    }

    #[test]
    #[ignore = "parser pending"]
    fn removes_escape_comma() {
        let doc = parse("#+BEGIN_EXPORT org\n,* H\n#+END_EXPORT\n ");
        let [value] = exactly(elements!(&doc, E::ExportBlock { value, .. } => value.as_ref()));
        assert_eq!(value, "* H\n");
    }
}

// quote-block-parser
mod quote_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+BEGIN_QUOTE\nText\n#+END_QUOTE");
        assert_eq!(elements!(&doc, E::QuoteBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_QUOTE");
        assert!(elements!(&doc, E::QuoteBlock(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_QUOTE\nC\n#+END_QUOTE\n  ");
        let [quote_block] = exactly(elements!(&doc, E::QuoteBlock(_)));
        assert_eq!(quote_block.span.end, 30);
    }
}

// special-block-parser
mod special_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn contains_paragraph() {
        let doc = parse("#+BEGIN_SPECIAL\nText\n#+END_SPECIAL");
        let [(body, name)] =
            exactly(elements!(&doc, E::SpecialBlock { name, body, .. } => (body, *name)));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        assert_eq!(name, "SPECIAL");
    }

    #[test]
    #[ignore = "parser pending"]
    fn preserves_case() {
        let doc = parse("#+BEGIN_CaSe\nText\n#+END_CaSe");
        let [name] = exactly(elements!(&doc, E::SpecialBlock { name, .. } => *name));
        assert_eq!(name, "CaSe");
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_SPECIAL");
        assert!(elements!(&doc, E::SpecialBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn star_in_name() {
        let doc = parse("#+BEGIN_SPECIAL*\nContents\n#+END_SPECIAL*");
        let [name] = exactly(elements!(&doc, E::SpecialBlock { name, .. } => *name));
        assert_eq!(name, "SPECIAL*");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_SPECIAL\nC\n#+END_SPECIAL\n ");
        let [special_block] = exactly(elements!(&doc, E::SpecialBlock { .. }));
        assert_eq!(special_block.span.end, 33);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_body() {
        let doc = parse("#+BEGIN_SPECIAL\n#+END_SPECIAL");
        let [body] = exactly(elements!(&doc, E::SpecialBlock { body, .. } => body));
        assert!(body.elements.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trims_parameters() {
        let doc = parse("#+BEGIN_SPECIAL* s  p   :w 3   \nContent.\n#+END_SPECIAL*");
        let [parameters] =
            exactly(elements!(&doc, E::SpecialBlock { parameters, .. } => *parameters));
        assert_eq!(parameters, Some("s  p   :w 3"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_parameters() {
        let doc = parse("#+BEGIN_SPECIAL*     \t   \nContent.\n#+END_SPECIAL*");
        let [parameters] =
            exactly(elements!(&doc, E::SpecialBlock { parameters, .. } => *parameters));
        assert_eq!(parameters, None);
    }
}

// src-block-parser
mod src_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+BEGIN_SRC org\nText\n#+END_SRC");
        assert_eq!(elements!(&doc, E::SrcBlock { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_SRC");
        assert!(elements!(&doc, E::SrcBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn removes_escape_commas() {
        let doc = parse("#+BEGIN_SRC org\n,* Headline\n ,#+keyword\nText\n#+END_SRC");
        let [value] = exactly(elements!(&doc, E::SrcBlock { value, .. } => value.as_ref()));
        assert_eq!(value, "* Headline\n #+keyword\nText\n");
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_SRC emacs-lisp\nC\n#+END_SRC\n ");
        let [src_block] = exactly(elements!(&doc, E::SrcBlock { .. }));
        assert_eq!(src_block.span.end, 36);
    }
}

// verse-block-parser
mod verse_block_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("#+BEGIN_VERSE\nVerse block\n#+END_VERSE");
        assert_eq!(elements!(&doc, E::VerseBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn lowercase() {
        let doc = parse("#+begin_verse\nVerse block\n#+end_verse");
        assert_eq!(elements!(&doc, E::VerseBlock(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn contains_entity() {
        let doc = parse("#+BEGIN_VERSE\nVerse \\alpha\n#+END_VERSE");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Entity { .. }, .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::VerseBlock(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+BEGIN_VERSE");
        assert!(elements!(&doc, E::VerseBlock(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("#+BEGIN_VERSE\nC\n#+END_VERSE\n ");
        let [verse_block] = exactly(elements!(&doc, E::VerseBlock(_)));
        assert_eq!(verse_block.span.end, 29);
    }
}
