// SPDX-License-Identifier: GPL-3.0-or-later

// test-org/at-property-p
mod at_property_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:PROP: t\n:END:\n");
        let [(node_property, parent)] =
            exactly(nodes!(&doc, (Node::Property(node), parent) => (node, parent)));
        assert_eq!(node_property.key, "PROP");
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::PropertyDrawer(_),
                ..
            })
        ));
        assert_eq!(node_property.value, "t");
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse(":PROPERTIES:\n:PROP: t\n:END:\n");
        let [(node_property, parent)] =
            exactly(nodes!(&doc, (Node::Property(node), parent) => (node, parent)));
        assert_eq!(node_property.key, "PROP");
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::PropertyDrawer(_),
                ..
            })
        ));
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
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 4);
        assert_eq!(props.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse(":PROPERTIES:\n:PROP: t\n:END:\n");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.span.start, 13);
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 0);
        assert_eq!(props.first().map(|p| p.span.start), Some(13));
    }

    #[test]
    #[ignore = "parser pending"]
    fn unclosed_drawer() {
        let doc = parse(":PROPERTIES:\n:PROP: t\n");
        assert!(nodes!(&doc, Node::Property).is_empty());
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn tab_before_value() {
        let doc = parse(":PROPERTIES:\n:PROP:\tt\n:END:\n");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.value, "t");
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }
}

// test-org/get-property-block
mod get_property_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_before_heading() {
        let doc = parse(":PROPERTIES:\n:END:\n* H\n");
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 0);
        assert!(props.is_empty());
        assert_eq!(props.first().map(|p| p.span.start), None);
        assert_eq!(props.last().map(|p| p.span.end), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_at_document_start() {
        let doc = parse(":PROPERTIES:\n:END:\n");
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 0);
        assert!(props.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_comment() {
        let doc = parse("# C\n:PROPERTIES:\n:END:\n");
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 4);
        assert!(props.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_two_comments() {
        let doc = parse("# C\n# C\n:PROPERTIES:\n:END:\n");
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 8);
        assert!(props.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn trailing_colon_in_value() {
        let doc = parse("# C\n:PROPERTIES:\n:KEY: V:\n:END:\n");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.key, "KEY");
        assert_eq!(node_property.value, "V:");
        let [props] = exactly(elements!(&doc, E::PropertyDrawer(props) => props));
        assert_eq!(props.first().map(|p| p.span.start), Some(17));
        assert_eq!(props.last().map(|p| p.span.end), Some(26));
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_blank() {
        let doc = parse("\n:PROPERTIES:\n:END:\n");
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 1);
        assert!(props.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n:PROPERTIES:\n:END:\n");
        let [(property_drawer, props)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::PropertyDrawer(props), .. }), _) => (node, props)),
        );
        assert_eq!(property_drawer.span.start, 4);
        assert!(props.is_empty());
    }
}

// test-org/get-heading
mod get_heading {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn simple() {
        let doc = parse("* H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "H");
        assert_objects!(headline.heading.title, [O::Text("H")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn with_body() {
        let doc = parse("* H\nText");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.section.is_some());
        assert!(headline.children.is_empty());
        assert_eq!(headline.heading.raw_title, "H");
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_todo() {
        let doc = parse("#+TODO: TODO | DONE\n* TODO H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "H");
        assert_eq!(headline.heading.todo.map(|t| t.keyword), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn priority() {
        let doc = parse("* [#A] H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(65));
        assert_eq!(headline.heading.raw_title, "H");
    }

    #[test]
    #[ignore = "parser pending"]
    fn commented() {
        let doc = parse("* COMMENT H");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
        assert_eq!(headline.heading.raw_title, "H");
    }

    #[test]
    #[ignore = "parser pending"]
    fn tagged() {
        let doc = parse("* H :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "H");
        assert_eq!(headline.heading.tags, ["tag"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_case_mismatch() {
        let doc = parse("#+TODO: TODO | DONE\n* Todo H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "Todo H");
        assert_eq!(headline.heading.todo.map(|t| t.keyword), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_and_priority() {
        let doc = parse("* TODO [#A] H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(65));
        assert_eq!(headline.heading.raw_title, "H");
        assert_eq!(headline.heading.todo.map(|t| t.keyword), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn todo_priority_and_comment() {
        let doc = parse("* TODO [#A] COMMENT H");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
        assert_eq!(headline.heading.priority, Some(65));
        assert_eq!(headline.heading.raw_title, "H");
        assert_eq!(headline.heading.todo.map(|t| t.keyword), Some("TODO"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_heading_has_empty_text() {
        let doc = parse("* ");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "");
        assert_objects!(headline.heading.title, [O::Text("")]);
    }
}

// test-org/in-commented-heading-p
mod in_commented_heading_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn commented_heading() {
        let doc = parse("* COMMENT Headline\nBody");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse("* COMMENT Headline\n** Level 2\nBody");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert!(first.heading.commented);
        assert!(!second.heading.commented);
        assert!(matches!(second_parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn mixed_case() {
        let doc = parse("* Comment Headline\nBody");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.commented);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_separator() {
        let doc = parse("* COMMENTHeadline\nBody");
        let [headline] = exactly(headlines(&doc));
        assert!(!headline.heading.commented);
    }
}

// test-org/in-archived-heading-p
mod in_archived_heading_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn archive_tag() {
        let doc = parse("* Headline :ARCHIVE:\nBody");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.archived());
    }

    #[test]
    #[ignore = "parser pending"]
    fn not_inherited() {
        let doc = parse("* Headline :ARCHIVE:\n** Level 2\nBody");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert!(first.heading.archived());
        assert!(!second.heading.archived());
        assert!(matches!(second_parent, Node::Headline(_)));
    }

    #[test]
    #[ignore = "parser pending"]
    fn longer_tag() {
        let doc = parse("* Headline :NOARCHIVE:\n** Level 2\nBody");
        let [first, second] = exactly(headlines(&doc));
        assert!(!first.heading.archived());
        assert!(!second.heading.archived());
    }
}

// test-org/map-entries
mod map_entries {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn offsets_and_levels() {
        let doc = parse("* Level 1\n** Level 2");
        let [first, second] = exactly(headlines(&doc));
        assert_eq!(first.span.start, 0);
        assert_eq!(first.heading.level.get(), 1);
        assert_eq!(second.span.start, 10);
        assert_eq!(second.heading.level.get(), 2);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_titles() {
        let doc = parse("* H1\n** H1.1\n** H1.2\n");
        let [first, second, third] = exactly(headlines(&doc));
        assert!(first.section.is_none());
        assert_eq!(first.children.len(), 2);
        assert_eq!(first.span.end, 21);
        assert_objects!(first.heading.title, [O::Text("H1")]);
        assert_objects!(second.heading.title, [O::Text("H1.1")]);
        assert_objects!(third.heading.title, [O::Text("H1.2")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn siblings_with_todo() {
        let doc = parse("* one\n* TODO two\n* three\n* four\n");
        let [first, second, third, fourth] = exactly(headlines(&doc));
        assert_objects!(first.heading.title, [O::Text("one")]);
        assert_objects!(second.heading.title, [O::Text("two")]);
        assert_eq!(second.heading.todo.map(|t| t.keyword), Some("TODO"));
        assert_objects!(third.heading.title, [O::Text("three")]);
        assert_objects!(fourth.heading.title, [O::Text("four")]);
    }
}

// test-org/set-regexps-and-options
mod set_regexps_and_options {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn todo_sequence() {
        let doc = parse("#+TODO: A B | C\n* A\n* B\n* C");
        let [first, second, third] = exactly(headlines(&doc));
        assert_eq!(first.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(second.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(third.heading.todo.map(|t| t.done), Some(true));
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_sequences() {
        let doc = parse("#+TODO: A | B\n#+TODO: C | D\n* A\n* B\n* C\n* D");
        let [first, second, third, fourth] = exactly(headlines(&doc));
        assert_eq!(first.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(second.heading.todo.map(|t| t.done), Some(true));
        assert_eq!(third.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(fourth.heading.todo.map(|t| t.done), Some(true));
    }

    #[test]
    #[ignore = "parser pending"]
    fn typed_keywords() {
        let doc = parse("#+TYP_TODO: A B | C\n* A\n* B\n* C");
        let [first, second, third] = exactly(headlines(&doc));
        assert_eq!(first.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(second.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(third.heading.todo.map(|t| t.done), Some(true));
    }

    #[test]
    #[ignore = "parser pending"]
    fn shortcut() {
        let doc = parse("#+TODO: A(a)\n* A");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.todo.map(|t| t.keyword), Some("A"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn logging_and_shortcuts() {
        let doc = parse("#+TODO: A(a) B(b@/!) | C(c!) D(d@)\n* A\n* B\n* C\n* D");
        let [first, second, third, fourth] = exactly(headlines(&doc));
        assert_eq!(first.heading.todo.map(|t| t.keyword), Some("A"));
        assert_eq!(first.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(second.heading.todo.map(|t| t.keyword), Some("B"));
        assert_eq!(second.heading.todo.map(|t| t.done), Some(false));
        assert_eq!(third.heading.todo.map(|t| t.keyword), Some("C"));
        assert_eq!(third.heading.todo.map(|t| t.done), Some(true));
        assert_eq!(fourth.heading.todo.map(|t| t.keyword), Some("D"));
        assert_eq!(fourth.heading.todo.map(|t| t.done), Some(true));
    }
}

// test-org/collect-keywords
mod collect_keywords {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn example_block_is_literal() {
        let doc = parse("#+begin_example\n#+foo: bar\n#+end_example");
        let [value] = exactly(elements!(&doc, E::ExampleBlock { value, .. } => value.as_ref()));
        assert_eq!(value, "#+foo: bar\n");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
    }
}

// test-org/priority-parsing
mod priority_parsing {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn one_digit() {
        let doc = parse("* [#7] H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(7));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_digits() {
        let doc = parse("* [#42] H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(42));
    }

    #[test]
    #[ignore = "parser pending"]
    fn letter() {
        let doc = parse("* [#G] H");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(71));
    }
}

// test-org/org-heading-components
mod org_heading_components {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn letter_priority() {
        let doc = parse("* [#A] H1\n Body");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(65));
        assert_eq!(headline.heading.raw_title, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_digit_priority() {
        let doc = parse("* [#2] H1\n Body");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(2));
        assert_eq!(headline.heading.raw_title, "H1");
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_digit_priority() {
        let doc = parse("* [#10] H1\n Body");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.priority, Some(10));
        assert_eq!(headline.heading.raw_title, "H1");
    }
}

// test-org/open-at-point/radio-target
mod open_at_point_radio_target {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn link_after_target() {
        let doc = parse_with("<<<target>>> target", Setup::Radio);
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "target");
        assert_eq!(link.kind, "radio");
        let [value] = exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(value, "target");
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
        let [link] = exactly(objects!(&doc, O::Link(link) => link));
        assert_eq!(link.path, "target shadowed");
        assert_eq!(link.kind, "radio");
        let [first_value, second_value] =
            exactly(objects!(&doc, O::RadioTarget { value, .. } => *value));
        assert_eq!(first_value, "target shadowed");
        assert_eq!(second_value, "target");
    }
}

// test-org/get-tags
mod get_tags {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("* Test :foo:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["foo"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple() {
        let doc = parse("* Test :foo:bar:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["foo", "bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task() {
        let doc = parse("*************** Test :foo:bar:");
        let [heading] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
        assert_eq!(heading.tags, ["foo", "bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_tags() {
        let doc = parse("* Test");
        let [headline] = exactly(headlines(&doc));
        assert!(headline.heading.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_inherited_tags() {
        let doc = parse("* H0 :foo:\n* H1 :tag:\n** H2");
        let [first, second, third] = exactly(headlines(&doc));
        assert_eq!(first.heading.tags, ["foo"]);
        assert!(second.section.is_none());
        assert_eq!(second.children.len(), 1);
        assert_eq!(second.heading.tags, ["tag"]);
        assert!(third.heading.tags.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn child_has_own_tag() {
        let doc = parse("* H1 :foo:\n** H2 :bar:");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(first.heading.tags, ["foo"]);
        assert!(matches!(second_parent, Node::Headline(_)));
        assert_eq!(second.heading.tags, ["bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn multiple_parent_tags() {
        let doc = parse("* H1 :foo:bar:\n** H2 :baz:");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(first.heading.tags, ["foo", "bar"]);
        assert!(matches!(second_parent, Node::Headline(_)));
        assert_eq!(second.heading.tags, ["baz"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn sibling_tags() {
        let doc = parse("* H1 :foo:\n* H2 :bar:");
        let [(first, _), (second, second_parent)] =
            exactly(nodes!(&doc, (Node::Headline(node), parent) => (node, parent)));
        assert_eq!(first.heading.tags, ["foo"]);
        assert!(matches!(second_parent, Node::Document(_)));
        assert_eq!(second.heading.tags, ["bar"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn file_tags_stay_separate() {
        let doc = parse("#+filetags: a\n* Level 1 :b:\n** Level 2 :c:\n*** Level 3 :d:\n");
        let [first, second, third] = exactly(headlines(&doc));
        assert_eq!(first.heading.tags, ["b"]);
        assert_eq!(second.heading.tags, ["c"]);
        assert_eq!(third.heading.tags, ["d"]);
        let [(key, value)] =
            exactly(elements!(&doc, E::Keyword { key, value } => (key.as_str(), *value)));
        assert_eq!(key, "FILETAGS");
        assert_eq!(value, "a");
    }

    #[test]
    #[ignore = "parser pending"]
    fn tag_only_has_empty_text() {
        let doc = parse("* :tag:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.raw_title, "");
        assert_eq!(headline.heading.tags, ["tag"]);
        assert_objects!(headline.heading.title, [O::Text("")]);
    }
}

// test-org/timestamp-has-time-p
mod timestamp_has_time_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn with_time() {
        let doc = parse("<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.time.map(|time| time.hour), Some(16));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(40));
    }

    #[test]
    #[ignore = "parser pending"]
    fn without_time() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.time.map(|time| time.hour), None);
        assert_eq!(timestamp.time.map(|time| time.minute), None);
    }
}

// test-org/get-repeat
mod get_repeat {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* H\n<2012-03-29 Thu 16:40 +2y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::Cumulate)
        ));
        assert!(matches!(
            timestamp.repeater.map(|r| r.interval).map(|i| i.unit),
            Some(Unit::Year)
        ));
        assert_eq!(
            timestamp.repeater.map(|r| r.interval).map(|i| i.value),
            Some(2)
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_repeater() {
        let doc = parse("* H\n<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(timestamp.repeater.is_none());
    }

    #[test]
    #[ignore = "parser pending"]
    fn later_date() {
        let doc = parse("* H\n<2014-03-04 Tue 16:40 +2y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::Cumulate)
        ));
        assert!(matches!(
            timestamp.repeater.map(|r| r.interval).map(|i| i.unit),
            Some(Unit::Year)
        ));
        assert_eq!(
            timestamp.repeater.map(|r| r.interval).map(|i| i.value),
            Some(2)
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_comment() {
        let doc = parse("* H\n# <2012-03-29 Thu 16:40>");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_example() {
        let doc = parse("* H\n#+BEGIN_EXAMPLE\n<2012-03-29 Thu 16:40>\n#+END_EXAMPLE");
        assert_eq!(elements!(&doc, E::ExampleBlock { .. }).len(), 1);
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn preamble() {
        let doc = parse("<2012-03-29 Thu 16:40 +2y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::Cumulate)
        ));
        assert!(matches!(
            timestamp.repeater.map(|r| r.interval).map(|i| i.unit),
            Some(Unit::Year)
        ));
        assert_eq!(
            timestamp.repeater.map(|r| r.interval).map(|i| i.value),
            Some(2)
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn preamble_without_repeater() {
        let doc = parse("<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(timestamp.repeater.is_none());
    }
}

// test-org/timestamp-split-range
mod timestamp_split_range {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn active_range() {
        let doc = parse("<2012-03-29 Thu>--<2012-03-30 Fri>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(end_date(timestamp).day, 30);
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(end_date(timestamp).month, 3);
        assert_eq!(start_date(timestamp).month, 3);
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Active(_), Some(_))
        ));
        assert_eq!(end_date(timestamp).year, 2012);
        assert_eq!(start_date(timestamp).year, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive_range() {
        let doc = parse("[2012-03-29 Thu]--[2012-03-30 Fri]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(end_date(timestamp).day, 30);
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(end_date(timestamp).month, 3);
        assert_eq!(start_date(timestamp).month, 3);
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), Some(_))
        ));
        assert_eq!(end_date(timestamp).year, 2012);
        assert_eq!(start_date(timestamp).year, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_date() {
        let doc = parse("[2012-03-29 Thu]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(timestamp.end.is_none());
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), None)
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn diary_expression() {
        let doc = parse("<%%(org-float t 4 2)>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(timestamp.end.is_none());
        assert!(matches!(timestamp.start, TimestampStart::Diary(_)));
    }
}
