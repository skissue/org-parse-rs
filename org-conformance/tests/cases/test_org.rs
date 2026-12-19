// SPDX-License-Identifier: GPL-3.0-or-later

// test-org/at-property-p
mod at_property_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:PROP: t\n:END:\n");
        let [node_property] = exactly(&doc.node_properties);
        assert_eq!(node_property.key, "PROP");
        assert_eq!(node_property.parent, Kind::PropertyDrawer);
        assert_eq!(node_property.value, "t");
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse(":PROPERTIES:\n:PROP: t\n:END:\n");
        let [node_property] = exactly(&doc.node_properties);
        assert_eq!(node_property.key, "PROP");
        assert_eq!(node_property.parent, Kind::PropertyDrawer);
        assert_eq!(node_property.value, "t");
    }
}

// test-org/at-property-drawer-p
mod at_property_drawer_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:PROP: t\n:END:\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 4);
        assert_eq!(property_drawer.children, [Kind::NodeProperty]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse(":PROPERTIES:\n:PROP: t\n:END:\n");
        let [node_property] = exactly(&doc.node_properties);
        assert_eq!(node_property.begin, 13);
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 0);
        assert_eq!(property_drawer.contents_begin, Some(13));
    }

    #[test]
    #[ignore = "parser pending"]
    fn unclosed_drawer() {
        let doc = parse(":PROPERTIES:\n:PROP: t\n");
        assert!(doc.node_properties.is_empty());
        assert!(doc.property_drawers.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn tab_before_value() {
        let doc = parse(":PROPERTIES:\n:PROP:\tt\n:END:\n");
        let [node_property] = exactly(&doc.node_properties);
        assert_eq!(node_property.value, "t");
        assert_eq!(doc.property_drawers.len(), 1);
    }
}

// test-org/get-property-block
mod get_property_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_before_heading() {
        let doc = parse(":PROPERTIES:\n:END:\n* H\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 0);
        assert!(property_drawer.children.is_empty());
        assert_eq!(property_drawer.contents_begin, None);
        assert_eq!(property_drawer.contents_end, None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_at_document_start() {
        let doc = parse(":PROPERTIES:\n:END:\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 0);
        assert!(property_drawer.children.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_comment() {
        let doc = parse("# C\n:PROPERTIES:\n:END:\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 4);
        assert!(property_drawer.children.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_two_comments() {
        let doc = parse("# C\n# C\n:PROPERTIES:\n:END:\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 8);
        assert!(property_drawer.children.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_colon_in_value() {
        let doc = parse("# C\n:PROPERTIES:\n:KEY: V:\n:END:\n");
        let [node_property] = exactly(&doc.node_properties);
        assert_eq!(node_property.key, "KEY");
        assert_eq!(node_property.value, "V:");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.contents_begin, Some(17));
        assert_eq!(property_drawer.contents_end, Some(26));
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_blank() {
        let doc = parse("\n:PROPERTIES:\n:END:\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 1);
        assert!(property_drawer.children.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:END:\n");
        let [property_drawer] = exactly(&doc.property_drawers);
        assert_eq!(property_drawer.begin, 4);
        assert!(property_drawer.children.is_empty());
    }
}

// test-org/get-heading
mod get_heading {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn simple() {
        let doc = parse("* H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "H");
        assert_eq!(headline.title, [Inline::Text("H".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn with_body() {
        let doc = parse("* H\nText");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.children, [Kind::Section]);
        assert_eq!(headline.raw_value, "H");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_todo() {
        let doc = parse("#+TODO: TODO | DONE\n* TODO H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "H");
        assert_eq!(headline.todo_keyword.as_deref(), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn priority() {
        let doc = parse("* [#A] H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(65));
        assert_eq!(headline.raw_value, "H");
    }

    #[test]
    #[ignore = "parser pending"]
    fn commented() {
        let doc = parse("* COMMENT H");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
        assert_eq!(headline.raw_value, "H");
    }

    #[test]
    #[ignore = "parser pending"]
    fn tagged() {
        let doc = parse("* H :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "H");
        assert_eq!(headline.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_case_mismatch() {
        let doc = parse("#+TODO: TODO | DONE\n* Todo H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "Todo H");
        assert_eq!(headline.todo_keyword.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_and_priority() {
        let doc = parse("* TODO [#A] H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(65));
        assert_eq!(headline.raw_value, "H");
        assert_eq!(headline.todo_keyword.as_deref(), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_priority_and_comment() {
        let doc = parse("* TODO [#A] COMMENT H");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
        assert_eq!(headline.priority, Some(65));
        assert_eq!(headline.raw_value, "H");
        assert_eq!(headline.todo_keyword.as_deref(), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_heading_has_empty_text() {
        let doc = parse("* ");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "");
        assert_eq!(headline.title, [Inline::Text("".into())]);
    }
}

// test-org/in-commented-heading-p
mod in_commented_heading_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn commented_heading() {
        let doc = parse("* COMMENT Headline\nBody");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse("* COMMENT Headline\n** Level 2\nBody");
        let [first, second] = exactly(&doc.headlines);
        assert!(first.commented);
        assert!(!second.commented);
        assert_eq!(second.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn mixed_case() {
        let doc = parse("* Comment Headline\nBody");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_separator() {
        let doc = parse("* COMMENTHeadline\nBody");
        let [headline] = exactly(&doc.headlines);
        assert!(!headline.commented);
    }
}

// test-org/in-archived-heading-p
mod in_archived_heading_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn archive_tag() {
        let doc = parse("* Headline :ARCHIVE:\nBody");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.archived);
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse("* Headline :ARCHIVE:\n** Level 2\nBody");
        let [first, second] = exactly(&doc.headlines);
        assert!(first.archived);
        assert!(!second.archived);
        assert_eq!(second.parent, Kind::Headline);
    }

    #[test]
    #[ignore = "parser pending"]
    fn longer_tag() {
        let doc = parse("* Headline :NOARCHIVE:\n** Level 2\nBody");
        let [first, second] = exactly(&doc.headlines);
        assert!(!first.archived);
        assert!(!second.archived);
    }
}

// test-org/map-entries
mod map_entries {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn offsets_and_levels() {
        let doc = parse("* Level 1\n** Level 2");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.begin, 0);
        assert_eq!(first.level, 1);
        assert_eq!(second.begin, 10);
        assert_eq!(second.level, 2);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_titles() {
        let doc = parse("* H1\n** H1.1\n** H1.2\n");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.children, [Kind::Headline, Kind::Headline]);
        assert_eq!(first.end, 21);
        assert_eq!(first.title, [Inline::Text("H1".into())]);
        assert_eq!(second.title, [Inline::Text("H1.1".into())]);
        assert_eq!(third.title, [Inline::Text("H1.2".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn siblings_with_todo() {
        let doc = parse("* one\n* TODO two\n* three\n* four\n");
        let [first, second, third, fourth] = exactly(&doc.headlines);
        assert_eq!(first.title, [Inline::Text("one".into())]);
        assert_eq!(second.title, [Inline::Text("two".into())]);
        assert_eq!(second.todo_keyword.as_deref(), Some("TODO"));
        assert_eq!(third.title, [Inline::Text("three".into())]);
        assert_eq!(fourth.title, [Inline::Text("four".into())]);
    }
}

// test-org/set-regexps-and-options
mod set_regexps_and_options {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn todo_sequence() {
        let doc = parse("#+TODO: A B | C\n* A\n* B\n* C");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.todo_type.as_deref(), Some("todo"));
        assert_eq!(second.todo_type.as_deref(), Some("todo"));
        assert_eq!(third.todo_type.as_deref(), Some("done"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_sequences() {
        let doc = parse("#+TODO: A | B\n#+TODO: C | D\n* A\n* B\n* C\n* D");
        let [first, second, third, fourth] = exactly(&doc.headlines);
        assert_eq!(first.todo_type.as_deref(), Some("todo"));
        assert_eq!(second.todo_type.as_deref(), Some("done"));
        assert_eq!(third.todo_type.as_deref(), Some("todo"));
        assert_eq!(fourth.todo_type.as_deref(), Some("done"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn typed_keywords() {
        let doc = parse("#+TYP_TODO: A B | C\n* A\n* B\n* C");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.todo_type.as_deref(), Some("todo"));
        assert_eq!(second.todo_type.as_deref(), Some("todo"));
        assert_eq!(third.todo_type.as_deref(), Some("done"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn shortcut() {
        let doc = parse("#+TODO: A(a)\n* A");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.todo_keyword.as_deref(), Some("A"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn logging_and_shortcuts() {
        let doc = parse("#+TODO: A(a) B(b@/!) | C(c!) D(d@)\n* A\n* B\n* C\n* D");
        let [first, second, third, fourth] = exactly(&doc.headlines);
        assert_eq!(first.todo_keyword.as_deref(), Some("A"));
        assert_eq!(first.todo_type.as_deref(), Some("todo"));
        assert_eq!(second.todo_keyword.as_deref(), Some("B"));
        assert_eq!(second.todo_type.as_deref(), Some("todo"));
        assert_eq!(third.todo_keyword.as_deref(), Some("C"));
        assert_eq!(third.todo_type.as_deref(), Some("done"));
        assert_eq!(fourth.todo_keyword.as_deref(), Some("D"));
        assert_eq!(fourth.todo_type.as_deref(), Some("done"));
    }
}

// test-org/collect-keywords
mod collect_keywords {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn example_block_is_literal() {
        let doc = parse("#+begin_example\n#+foo: bar\n#+end_example");
        let [example_block] = exactly(&doc.example_blocks);
        assert_eq!(example_block.value, "#+foo: bar\n");
        assert!(doc.keywords.is_empty());
    }
}

// test-org/priority-parsing
mod priority_parsing {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn one_digit() {
        let doc = parse("* [#7] H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(7));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_digits() {
        let doc = parse("* [#42] H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(42));
    }

    #[test]
    #[ignore = "parser pending"]
    fn letter() {
        let doc = parse("* [#G] H");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(71));
    }
}

// test-org/org-heading-components
mod org_heading_components {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn letter_priority() {
        let doc = parse("* [#A] H1\n Body");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(65));
        assert_eq!(headline.raw_value, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_digit_priority() {
        let doc = parse("* [#2] H1\n Body");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(2));
        assert_eq!(headline.raw_value, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_digit_priority() {
        let doc = parse("* [#10] H1\n Body");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.priority, Some(10));
        assert_eq!(headline.raw_value, "H1");
    }
}

// test-org/open-at-point/radio-target
mod open_at_point_radio_target {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn link_after_target() {
        let doc = parse_with("<<<target>>> target", Setup::Radio);
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, "target");
        assert_eq!(link.kind, "radio");
        let [radio_target] = exactly(&doc.radio_targets);
        assert_eq!(radio_target.value, "target");
    }
}

// test-org/open-at-point/radio-target-shadowed
mod open_at_point_radio_target_shadowed {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn longer_target_wins() {
        let doc = parse_with(
            "<<<target shadowed>>> <<<target>>> target shadowed",
            Setup::Radio,
        );
        let [link] = exactly(&doc.links);
        assert_eq!(link.path, "target shadowed");
        assert_eq!(link.kind, "radio");
        let [first, second] = exactly(&doc.radio_targets);
        assert_eq!(first.value, "target shadowed");
        assert_eq!(second.value, "target");
    }
}

// test-org/get-tags
mod get_tags {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("* Test :foo:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["foo"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple() {
        let doc = parse("* Test :foo:bar:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["foo", "bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task() {
        let doc = parse("*************** Test :foo:bar:");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.tags, ["foo", "bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_tags() {
        let doc = parse("* Test");
        let [headline] = exactly(&doc.headlines);
        assert!(headline.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_inherited_tags() {
        let doc = parse("* H0 :foo:\n* H1 :tag:\n** H2");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.tags, ["foo"]);
        assert_eq!(second.children, [Kind::Headline]);
        assert_eq!(second.tags, ["tag"]);
        assert!(third.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn child_has_own_tag() {
        let doc = parse("* H1 :foo:\n** H2 :bar:");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.tags, ["foo"]);
        assert_eq!(second.parent, Kind::Headline);
        assert_eq!(second.tags, ["bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_parent_tags() {
        let doc = parse("* H1 :foo:bar:\n** H2 :baz:");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.tags, ["foo", "bar"]);
        assert_eq!(second.parent, Kind::Headline);
        assert_eq!(second.tags, ["baz"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn sibling_tags() {
        let doc = parse("* H1 :foo:\n* H2 :bar:");
        let [first, second] = exactly(&doc.headlines);
        assert_eq!(first.tags, ["foo"]);
        assert_eq!(second.parent, Kind::OrgData);
        assert_eq!(second.tags, ["bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_tags_stay_separate() {
        let doc = parse("#+filetags: a\n* Level 1 :b:\n** Level 2 :c:\n*** Level 3 :d:\n");
        let [first, second, third] = exactly(&doc.headlines);
        assert_eq!(first.tags, ["b"]);
        assert_eq!(second.tags, ["c"]);
        assert_eq!(third.tags, ["d"]);
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "FILETAGS");
        assert_eq!(keyword.value, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn tag_only_has_empty_text() {
        let doc = parse("* :tag:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.raw_value, "");
        assert_eq!(headline.tags, ["tag"]);
        assert_eq!(headline.title, [Inline::Text("".into())]);
    }
}

// test-org/timestamp-has-time-p
mod timestamp_has_time_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn with_time() {
        let doc = parse("<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_start, Some(16));
        assert_eq!(timestamp.minute_start, Some(40));
    }

    #[test]
    #[ignore = "parser pending"]
    fn without_time() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_start, None);
        assert_eq!(timestamp.minute_start, None);
    }
}

// test-org/get-repeat
mod get_repeat {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n<2012-03-29 Thu 16:40 +2y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), Some("cumulate"));
        assert_eq!(timestamp.repeater_unit.as_deref(), Some("year"));
        assert_eq!(timestamp.repeater_value, Some(2));
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_repeater() {
        let doc = parse("* H\n<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn later_date() {
        let doc = parse("* H\n<2014-03-04 Tue 16:40 +2y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), Some("cumulate"));
        assert_eq!(timestamp.repeater_unit.as_deref(), Some("year"));
        assert_eq!(timestamp.repeater_value, Some(2));
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_comment() {
        let doc = parse("* H\n# <2012-03-29 Thu 16:40>");
        assert_eq!(doc.comments.len(), 1);
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_example() {
        let doc = parse("* H\n#+BEGIN_EXAMPLE\n<2012-03-29 Thu 16:40>\n#+END_EXAMPLE");
        assert_eq!(doc.example_blocks.len(), 1);
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn preamble() {
        let doc = parse("<2012-03-29 Thu 16:40 +2y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), Some("cumulate"));
        assert_eq!(timestamp.repeater_unit.as_deref(), Some("year"));
        assert_eq!(timestamp.repeater_value, Some(2));
    }

    #[test]
    #[ignore = "parser pending"]
    fn preamble_without_repeater() {
        let doc = parse("<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), None);
    }
}

// test-org/timestamp-split-range
mod timestamp_split_range {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn active_range() {
        let doc = parse("<2012-03-29 Thu>--<2012-03-30 Fri>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_end, 30);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.month_end, 3);
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.kind, "active-range");
        assert_eq!(timestamp.year_end, 2012);
        assert_eq!(timestamp.year_start, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive_range() {
        let doc = parse("[2012-03-29 Thu]--[2012-03-30 Fri]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_end, 30);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.month_end, 3);
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.kind, "inactive-range");
        assert_eq!(timestamp.year_end, 2012);
        assert_eq!(timestamp.year_start, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_date() {
        let doc = parse("[2012-03-29 Thu]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), None);
        assert_eq!(timestamp.kind, "inactive");
    }

    #[test]
    #[ignore = "parser pending"]
    fn diary_expression() {
        let doc = parse("<%%(org-float t 4 2)>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), None);
        assert_eq!(timestamp.kind, "diary");
    }
}
