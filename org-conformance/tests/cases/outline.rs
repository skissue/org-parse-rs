// SPDX-License-Identifier: GPL-3.0-or-later

// section-parser
mod section_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn body_belongs_to_headline() {
        let doc = parse("* Headline\nText");
        let [section] = exactly(&doc.sections);
        assert_eq!(section.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn preamble_belongs_to_document() {
        let doc = parse("Text");
        let [section] = exactly(&doc.sections);
        assert_eq!(section.parent, Kind::OrgData);
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_headlines_have_no_section() {
        let doc = parse("* Headline 1\n* Headline 2");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.level, 1);
        assert_eq!(second.level, 1);
        assert!(doc.sections.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn section_ends_before_subheading() {
        let doc = parse("* Head\nText\n** Sub-Head");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Section, Kind::Headline]);
        assert_eq!(first.level, 1);
        assert_eq!(second.level, 2);
        assert_eq!(second.parent, Kind::Headline);
        let [section] = exactly(&doc.sections);
        assert_eq!(section.end, 12);
        assert_eq!(section.parent, Kind::Headline);
    }
}

// org-data-parser
mod org_data_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn full_document_range() {
        let doc = parse("This is test.");
        let [root] = exactly(&doc.roots);
        assert_eq!(root.begin, 0);
        assert_eq!(root.end, 13);
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_property() {
        let doc = parse(":PROPERTIES:\n:FOO: bar\n:END:");
        let [root] = exactly(&doc.roots);
        assert_eq!(root.properties.get("FOO").map(String::as_str), Some("bar"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn property_after_comment() {
        let doc = parse("# comment\n:PROPERTIES:\n:FOO: bar\n:END:");
        let [root] = exactly(&doc.roots);
        assert_eq!(root.properties.get("FOO").map(String::as_str), Some("bar"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn property_after_blank() {
        let doc = parse("\n:PROPERTIES:\n:FOO: bar\n:END:");
        let [root] = exactly(&doc.roots);
        assert_eq!(root.properties.get("FOO").map(String::as_str), Some("bar"));
    }
}

// headline-todo-keyword
mod headline_todo_keyword {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn todo_before_title() {
        let doc = parse("* TODO Headline");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.todo_keyword.as_deref(), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_word_boundary() {
        let doc = parse("* TODOHeadline");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.todo_keyword.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_only_has_no_title_objects() {
        let doc = parse("* TODO");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "");
        assert!(headline.title.is_empty());
        assert_eq!(headline.todo_keyword.as_deref(), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn tag_only() {
        let doc = parse("* :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_only() {
        let doc = parse("* COMMENT");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_before_title() {
        let doc = parse("* COMMENT title");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "title");
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_attached_to_tag() {
        let doc = parse("* COMMENT:tag:");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.commented);
    }
}

// headline-tags
mod headline_tags {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn none() {
        let doc = parse("* Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_space_before_tags() {
        let doc = parse("* Headline:notatag:");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("* Headline :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple() {
        let doc = parse("* Headline :tag:tag2:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag", "tag2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn underscore() {
        let doc = parse("* Headline :tag_valid:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag_valid"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn hash_and_percent() {
        let doc = parse("* Headline :tag_valid#1%%:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag_valid#1%%"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn rejects_caret() {
        let doc = parse("* Headline :tag^:");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_last_tag() {
        let doc = parse("* Headline :tag::");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag", ""]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn only_last_group() {
        let doc = parse("* Headline :notatag: :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn tag_before_title_is_text() {
        let doc = parse("* :notatag: Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.tags.is_empty());
    }
}

// headline-comment-keyword
mod headline_comment_keyword {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn ordinary_title() {
        let doc = parse("* Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn uppercase() {
        let doc = parse("* COMMENT Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
        assert_eq!(headline.raw_value, "Headline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn mixed_case() {
        let doc = parse("* Comment Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.commented);
        assert_eq!(headline.raw_value, "Comment Headline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_todo() {
        let doc = parse("* TODO COMMENT Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
        assert_eq!(headline.raw_value, "Headline");
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_only() {
        let doc = parse("* COMMENT");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
        assert_eq!(headline.raw_value, "");
    }
}

// headline-archive-tag
mod headline_archive_tag {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn untagged() {
        let doc = parse("* Headline");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.archived);
    }

    #[test]
    #[ignore = "parser pending"]
    fn archive() {
        let doc = parse("* Headline :ARCHIVE:");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.archived);
    }

    #[test]
    #[ignore = "parser pending"]
    fn among_other_tags() {
        let doc = parse("* Headline :test:ARCHIVE:");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.archived);
    }

    #[test]
    #[ignore = "parser pending"]
    fn case_sensitive() {
        let doc = parse("* Headline :Archive:");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.archived);
    }
}

// headline-properties
mod headline_properties {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn uppercase_keys() {
        let doc = parse("* Headline\n:PROPERTIES:\n:foo: bar\n:END:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("FOO").map(String::as_str),
            Some("bar")
        );
        assert_eq!(headline.properties.get("foo").map(String::as_str), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task_properties() {
        let doc = parse(
            "*************** Inlinetask\n:PROPERTIES:\n:foo: bar\n:END:\n*************** END",
        );
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(
            inline_task.properties.get("FOO").map(String::as_str),
            Some("bar")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn example_is_literal() {
        let doc =
            parse("* Headline\n#+BEGIN_EXAMPLE\n:PROPERTIES:\n:foo: bar\n:END:\n#+END_EXAMPLE");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.properties.get("FOO").map(String::as_str), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task_keeps_own_properties() {
        let doc = parse(
            "* Headline\n*************** Inlinetask\n:PROPERTIES:\n:foo: bar\n:END:\n*************** END",
        );
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.properties.get("FOO").map(String::as_str), None);
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(
            inline_task.properties.get("FOO").map(String::as_str),
            Some("bar")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn incomplete_drawer() {
        let doc = parse("* Headline\n:PROPERTIES:\n:foo: bar");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.properties.get("FOO").map(String::as_str), None);
    }
}

// inlinetask-parser
mod inline_task_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn with_body() {
        let doc = parse("*************** Task\nTest\n*************** END");
        assert_eq!(doc.inline_tasks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn extra_space_before_end() {
        let doc = parse("*************** Task\nTest\n***************   END");
        assert_eq!(doc.inline_tasks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_line() {
        let doc = parse("*************** Task");
        assert_eq!(doc.inline_tasks.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn adjacent_tasks() {
        let doc =
            parse("\n*************** Task\n*************** Task2\nContents\n*************** END");
        let [first, second] = exactly(&doc.inline_tasks);
        assert_eq!(first.end, 22);
        assert_eq!(second.begin, 22);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_keyword() {
        let doc = parse("*************** TODO Task");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.todo_keyword.as_deref(), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn deadline_in_body() {
        let doc = parse("\n*************** Task\nDEADLINE: <2012-03-29 thu.>\n*************** END");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.deadline.as_deref(), Some("<2012-03-29 thu.>"));
        assert_eq!(doc.planning_lines.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_deadline_without_end() {
        let doc = parse("\n*************** Task\nDEADLINE: <2012-03-29 thu.>");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.deadline.as_deref(), None);
        assert!(doc.planning_lines.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn priority() {
        let doc = parse("\n*************** [#A] Task");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.priority, Some(65));
    }

    #[test]
    #[ignore = "parser pending"]
    fn tags() {
        let doc = parse("\n*************** Task :test:");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.tags, ["test"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn properties() {
        let doc =
            parse("\n*************** Task\n:PROPERTIES:\n:foo: bar\n:END:\n*************** END");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(
            inline_task.properties.get("FOO").map(String::as_str),
            Some("bar")
        );
        assert_eq!(inline_task.properties.get("foo").map(String::as_str), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_blank() {
        let doc = parse("*************** Task\n*************** END\n ");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.end, 42);
    }
}

// parent-property
mod parent_property {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn paragraph_in_center_block() {
        let doc = parse("#+BEGIN_CENTER\nText\n#+END_CENTER");
        let [center_block] = exactly(&doc.center_blocks);
        assert_eq!(center_block.children, [Kind::Paragraph]);
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.parent, Kind::CenterBlock);
    }

    #[test]
    #[ignore = "parser pending"]
    fn italic_in_subscript() {
        let doc = parse("a_{/b/}");
        let [italic] = exactly(&doc.italic_spans);
        assert_eq!(italic.parent, Kind::Subscript);
        let [subscript] = exactly(&doc.subscripts);
        assert_eq!(subscript.children, [Kind::Italic]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn title_object_is_not_a_body_child() {
        let doc = parse("* /italic/");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.children.is_empty());
        let [italic] = exactly(&doc.italic_spans);
        assert_eq!(italic.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn utf8_byte_offsets() {
        let doc = parse("* /é/\nBody\n");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.children, [Kind::Section]);
        assert_eq!(headline.end, 12);
        let [italic] = exactly(&doc.italic_spans);
        assert_eq!(italic.begin, 2);
        assert_eq!(italic.end, 6);
        assert_eq!(italic.parent, Kind::Headline);
        let [section] = exactly(&doc.sections);
        assert_eq!(section.begin, 7);
        assert_eq!(section.end, 12);
        assert_eq!(section.parent, Kind::Headline);
    }
}
