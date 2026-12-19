// SPDX-License-Identifier: GPL-3.0-or-later

// section-parser
mod section_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn body_belongs_to_headline() {
        let doc = parse("* Headline\nText");
        let [parent] = exactly(nodes!(&doc, (Node::Section(_), parent) => parent));
        assert!(matches!(parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn preamble_belongs_to_document() {
        let doc = parse("Text");
        let [parent] = exactly(nodes!(&doc, (Node::Section(_), parent) => parent));
        assert!(matches!(parent, Node::Document(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_headlines_have_no_section() {
        let doc = parse("* Headline 1\n* Headline 2");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.heading.level.get(), 1);
        assert_eq!(second.heading.level.get(), 1);
        assert!(sections(&doc).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn section_ends_before_subheading() {
        let doc = parse("* Head\nText\n** Sub-Head");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert!(first.section.is_some());
        assert_eq!(first.children.len(), 1);
        assert_eq!(first.heading.level.get(), 1);
        assert_eq!(second.heading.level.get(), 2);
        assert!(matches!(second_parent, Node::Headline(_)));
        let [(section, parent)] =
            exactly(nodes!(&doc, (Node::Section(node), parent) => (node, parent)));
        assert_eq!(section.span.end, 12);
        assert!(matches!(parent, Node::Headline(_)));
    }
}

// org-data-parser
mod org_data_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn full_document_range() {
        let input = "This is test.";
        let doc = parse(input);
        let span = input.substr_range(doc.source).unwrap();
        assert_eq!(span.start, 0);
        assert_eq!(span.end, 13);
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_property() {
        let doc = parse(":PROPERTIES:\n:FOO: bar\n:END:");
        assert_eq!(
            property(section_elements(doc.preamble.as_ref()), "FOO"),
            Some("bar")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn property_after_comment() {
        let doc = parse("# comment\n:PROPERTIES:\n:FOO: bar\n:END:");
        assert_eq!(
            property(section_elements(doc.preamble.as_ref()), "FOO"),
            Some("bar")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn property_after_blank() {
        let doc = parse("\n:PROPERTIES:\n:FOO: bar\n:END:");
        assert_eq!(
            property(section_elements(doc.preamble.as_ref()), "FOO"),
            Some("bar")
        );
    }
}

// headline-todo-keyword
mod headline_todo_keyword {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn todo_before_title() {
        let doc = parse("* TODO Headline");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.todo.map(|t| t.keyword), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_word_boundary() {
        let doc = parse("* TODOHeadline");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.todo.map(|t| t.keyword), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_only_has_no_title_objects() {
        let doc = parse("* TODO");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "");
        assert!(headline.heading.title.is_empty());
        assert_eq!(headline.heading.todo.map(|t| t.keyword), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn tag_only() {
        let doc = parse("* :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_only() {
        let doc = parse("* COMMENT");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_before_title() {
        let doc = parse("* COMMENT title");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "title");
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_attached_to_tag() {
        let doc = parse("* COMMENT:tag:");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.commented);
    }
}

// headline-tags
mod headline_tags {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn none() {
        let doc = parse("* Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_space_before_tags() {
        let doc = parse("* Headline:notatag:");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("* Headline :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple() {
        let doc = parse("* Headline :tag:tag2:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag", "tag2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn underscore() {
        let doc = parse("* Headline :tag_valid:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag_valid"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn hash_and_percent() {
        let doc = parse("* Headline :tag_valid#1%%:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag_valid#1%%"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_caret() {
        let doc = parse("* Headline :tag^:");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_last_tag() {
        let doc = parse("* Headline :tag::");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag", ""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn only_last_group() {
        let doc = parse("* Headline :notatag: :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn tag_before_title_is_text() {
        let doc = parse("* :notatag: Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.tags.is_empty());
    }
}

// headline-comment-keyword
mod headline_comment_keyword {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn ordinary_title() {
        let doc = parse("* Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("* COMMENT Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
        assert_eq!(headline.heading.raw_title, "Headline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn mixed_case() {
        let doc = parse("* Comment Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.commented);
        assert_eq!(headline.heading.raw_title, "Comment Headline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_todo() {
        let doc = parse("* TODO COMMENT Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
        assert_eq!(headline.heading.raw_title, "Headline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_only() {
        let doc = parse("* COMMENT");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
        assert_eq!(headline.heading.raw_title, "");
    }
}

// headline-archive-tag
mod headline_archive_tag {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn untagged() {
        let doc = parse("* Headline");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.archived());
    }

    #[test]
    #[ignore = "parser pending"]
    fn archive() {
        let doc = parse("* Headline :ARCHIVE:");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.archived());
    }

    #[test]
    #[ignore = "parser pending"]
    fn among_other_tags() {
        let doc = parse("* Headline :test:ARCHIVE:");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.archived());
    }

    #[test]
    #[ignore = "parser pending"]
    fn case_sensitive() {
        let doc = parse("* Headline :Archive:");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.archived());
    }
}

// headline-properties
mod headline_properties {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase_keys() {
        let doc = parse("* Headline\n:PROPERTIES:\n:foo: bar\n:END:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "FOO"),
            Some("bar")
        );
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "foo"),
            None
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task_properties() {
        let doc = parse(
            "*************** Inlinetask\n:PROPERTIES:\n:foo: bar\n:END:\n*************** END",
        );
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            property(body.as_ref().map_or(&[][..], |b| &b.elements), "FOO"),
            Some("bar")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_is_literal() {
        let doc =
            parse("* Headline\n#+BEGIN_EXAMPLE\n:PROPERTIES:\n:foo: bar\n:END:\n#+END_EXAMPLE");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "FOO"),
            None
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task_keeps_own_properties() {
        let doc = parse(
            "* Headline\n*************** Inlinetask\n:PROPERTIES:\n:foo: bar\n:END:\n*************** END",
        );
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "FOO"),
            None
        );
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            property(body.as_ref().map_or(&[][..], |b| &b.elements), "FOO"),
            Some("bar")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn incomplete_drawer() {
        let doc = parse("* Headline\n:PROPERTIES:\n:foo: bar");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "FOO"),
            None
        );
    }
}

// inlinetask-parser
mod inline_task_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn with_body() {
        let doc = parse("*************** Task\nTest\n*************** END");
        assert_eq!(elements!(&doc, E::InlineTask { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn extra_space_before_end() {
        let doc = parse("*************** Task\nTest\n***************   END");
        assert_eq!(elements!(&doc, E::InlineTask { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("*************** Task");
        assert_eq!(elements!(&doc, E::InlineTask { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_tasks() {
        let doc =
            parse("\n*************** Task\n*************** Task2\nContents\n*************** END");
        let [first, second] = exactly(elements!(&doc, E::InlineTask { .. }));
        assert_eq!(first.span.end, 22);
        assert_eq!(second.span.start, 22);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_keyword() {
        let doc = parse("*************** TODO Task");
        let [heading] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
        assert_eq!(heading.todo.map(|t| t.keyword), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn deadline_in_body() {
        let doc = parse("\n*************** Task\nDEADLINE: <2012-03-29 thu.>\n*************** END");
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            first_planning(body.as_ref().map_or(&[][..], |b| &b.elements))
                .and_then(|p| p.deadline.as_ref())
                .map(|t| t.raw),
            Some("<2012-03-29 thu.>")
        );
        assert_eq!(elements!(&doc, E::Planning(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_deadline_without_end() {
        let doc = parse("\n*************** Task\nDEADLINE: <2012-03-29 thu.>");
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            first_planning(body.as_ref().map_or(&[][..], |b| &b.elements))
                .and_then(|p| p.deadline.as_ref())
                .map(|t| t.raw),
            None
        );
        assert!(elements!(&doc, E::Planning(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn priority() {
        let doc = parse("\n*************** [#A] Task");
        let [heading] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
        assert_eq!(heading.priority, Some(65));
    }

    #[test]
    #[ignore = "parser pending"]
    fn tags() {
        let doc = parse("\n*************** Task :test:");
        let [heading] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
        assert_eq!(heading.tags, ["test"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn properties() {
        let doc =
            parse("\n*************** Task\n:PROPERTIES:\n:foo: bar\n:END:\n*************** END");
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            property(body.as_ref().map_or(&[][..], |b| &b.elements), "FOO"),
            Some("bar")
        );
        assert_eq!(
            property(body.as_ref().map_or(&[][..], |b| &b.elements), "foo"),
            None
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("*************** Task\n*************** END\n ");
        let [inline_task] = exactly(elements!(&doc, E::InlineTask { .. }));
        assert_eq!(inline_task.span.end, 42);
    }
}

// parent-property
mod parent_property {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_in_center_block() {
        let doc = parse("#+BEGIN_CENTER\nText\n#+END_CENTER");
        let [body] = exactly(elements!(&doc, E::CenterBlock(body) => body));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Paragraph(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::CenterBlock(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn italic_in_subscript() {
        let doc = parse("a_{/b/}");
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Italic(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Object(Object {
                kind: O::Subscript(_),
                ..
            })
        ));
        let [contents] = exactly(objects!(&doc, O::Subscript(contents) => contents));
        assert_objects!(contents, [O::Italic(_)]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_object_is_not_a_body_child() {
        let doc = parse("* /italic/");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.section.is_none());
        assert!(headline.children.is_empty());
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Italic(_), .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn utf8_byte_offsets() {
        let doc = parse("* /é/\nBody\n");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.section.is_some());
        assert!(headline.children.is_empty());
        assert_eq!(headline.span.end, 12);
        let [(italic, parent)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::Italic(_), .. }), parent) => (node, parent)),
        );
        assert_eq!(italic.span.start, 2);
        assert_eq!(italic.span.end, 6);
        assert!(matches!(parent, Node::Headline(_)));
        let [(section, parent)] =
            exactly(nodes!(&doc, (Node::Section(node), parent) => (node, parent)));
        assert_eq!(section.span.start, 7);
        assert_eq!(section.span.end, 12);
        assert!(matches!(parent, Node::Headline(_)));
    }
}
