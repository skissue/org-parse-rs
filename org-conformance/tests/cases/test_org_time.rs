// SPDX-License-Identifier: GPL-3.0-or-later

// test-org/org-parse-time-string
mod org_parse_time_string {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare_date_is_not_a_timestamp() {
        let doc = parse("2012-03-29 16:40");
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2012-03-29 16:40]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(timestamp.time.map(|time| time.hour), Some(16));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(40));
        assert_eq!(start_date(timestamp).month, 3);
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), None)
        ));
        assert_eq!(start_date(timestamp).year, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn active() {
        let doc = parse("<2012-03-29 16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(timestamp.time.map(|time| time.hour), Some(16));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(40));
        assert_eq!(start_date(timestamp).month, 3);
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Active(_), None)
        ));
        assert_eq!(start_date(timestamp).year, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_without_time() {
        let doc = parse("<2012-03-29>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(timestamp.time.map(|time| time.hour), None);
        assert_eq!(timestamp.time.map(|time| time.minute), None);
        assert_eq!(start_date(timestamp).month, 3);
        assert_eq!(start_date(timestamp).year, 2012);
    }
}

// test-org/at-planning-p
mod at_planning_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* Headline\nDEADLINE: <2014-03-04 tue.>");
        let [planning] = exactly(elements!(&doc, E::Planning(planning) => planning));
        assert_eq!(
            planning.deadline.as_ref().map(|t| t.raw),
            Some("<2014-03-04 tue.>")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_heading() {
        let doc = parse("DEADLINE: <2014-03-04 tue.>");
        assert!(elements!(&doc, E::Planning(_)).is_empty());
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Timestamp(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_inline_task() {
        let doc = parse_with(
            "*** Inlinetask\nDEADLINE: <2014-03-04 tue.>\n*** END",
            Setup::InlineTask3,
        );
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            first_planning(body.as_ref().map_or(&[][..], |b| &b.elements))
                .and_then(|p| p.deadline.as_ref())
                .map(|t| t.raw),
            Some("<2014-03-04 tue.>")
        );
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Planning(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::InlineTask { .. },
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_line_inline_task() {
        let doc = parse_with(
            "*** Inlinetask\nDEADLINE: <2014-03-04 tue.>",
            Setup::InlineTask3,
        );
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
    fn nested_single_line_task() {
        let doc = parse_with(
            "* Headline\n*** Inlinetask\nDEADLINE: <2014-03-04 tue.>",
            Setup::InlineTask3,
        );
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
    fn after_inline_task_end() {
        let doc = parse_with(
            "* Headline\n*** Inlinetask\n*** END\nDEADLINE: <2014-03-04 tue.>",
            Setup::InlineTask3,
        );
        let [body] = exactly(elements!(&doc, E::InlineTask { body, .. } => body));
        assert_eq!(
            first_planning(body.as_ref().map_or(&[][..], |b| &b.elements))
                .and_then(|p| p.deadline.as_ref())
                .map(|t| t.raw),
            None
        );
        assert!(elements!(&doc, E::Planning(_)).is_empty());
    }
}

// test-org/at-timestamp-p
mod at_timestamp_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn full_date_and_offsets() {
        let doc = parse("<2012-03-29 Thu>");
        let [(object, timestamp)] = exactly(
            nodes!(&doc, (Node::Object(node @ Object { kind: O::Timestamp(timestamp), .. }), _) => (node, timestamp)),
        );
        assert_eq!(object.span.start, 0);
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(object.span.end, 16);
        assert_eq!(start_date(timestamp).month, 3);
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Active(_), None)
        ));
        assert_eq!(start_date(timestamp).year, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_brackets() {
        let doc = parse("2012-03-29 Thu");
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn with_time() {
        let doc = parse("<2012-03-29 Thu 12:34>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.time.map(|time| time.hour), Some(12));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(34));
    }

    #[test]
    #[ignore = "parser pending"]
    fn with_repeater() {
        let doc = parse("<2012-03-29 Thu +2y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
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
    fn ends_before_unicode_punctuation() {
        let doc = parse("<2012-03-29 Thu>»");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(_)));
        assert_eq!(timestamp.span.end, 16);
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_alone() {
        let doc = parse("<2012-03-29>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(start_date(timestamp).day, 29);
    }

    #[test]
    #[ignore = "parser pending"]
    fn time_without_weekday() {
        let doc = parse("<2012-03-29 12:34>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(timestamp.time.map(|time| time.hour), Some(12));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(34));
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2012-03-29 Thu]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), None)
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn scheduled_is_planning() {
        let doc = parse("* H\nSCHEDULED: <2012-03-29 Thu>");
        let [planning] = exactly(elements!(&doc, E::Planning(planning) => planning));
        assert_eq!(
            planning.scheduled.as_ref().map(|t| t.raw),
            Some("<2012-03-29 Thu>")
        );
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn property_value_is_literal() {
        let doc = parse("* H\n:PROPERTIES:\n:PROP: <2012-03-29 Thu>\n:END:");
        let [node_property] = exactly(nodes!(&doc, Node::Property));
        assert_eq!(node_property.value, "<2012-03-29 Thu>");
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn clock_owns_timestamp() {
        let doc = parse("CLOCK: [2012-03-29 Thu]");
        let [timestamp] = exactly(elements!(&doc, E::Clock { timestamp, .. } => timestamp));
        assert_eq!(timestamp.as_ref().map(|t| t.raw), Some("[2012-03-29 Thu]"));
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_comment() {
        let doc = parse("# <2012-03-29 Thu>");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_fixed_width() {
        let doc = parse(": <2012-03-29 Thu>");
        assert_eq!(elements!(&doc, E::FixedWidth(_)).len(), 1);
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_example() {
        let doc = parse("#+BEGIN_EXAMPLE\n<2012-03-29 Thu>\n#+END_EXAMPLE");
        assert_eq!(elements!(&doc, E::ExampleBlock { .. }).len(), 1);
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive_inside_comment() {
        let doc = parse("# [2012-03-29 Thu]");
        assert_eq!(elements!(&doc, E::Comment(_)).len(), 1);
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }
}

// test-org/timestamp-from-string
mod timestamp_from_string {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_document() {
        let doc = parse("");
        assert!(doc.preamble.is_none());
        assert!(doc.headings.is_empty());
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn incomplete() {
        let doc = parse("<2012-03-29");
        assert!(objects!(&doc, O::Timestamp(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn active() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.raw, "<2012-03-29 Thu>");
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Active(_), None)
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2014-03-04 Tue]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.raw, "[2014-03-04 Tue]");
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), None)
        ));
    }
}
