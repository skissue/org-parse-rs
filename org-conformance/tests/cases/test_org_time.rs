// SPDX-License-Identifier: GPL-3.0-or-later

// test-org/org-parse-time-string
mod org_parse_time_string {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn bare_date_is_not_a_timestamp() {
        let doc = parse("2012-03-29 16:40");
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2012-03-29 16:40]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.hour_start, Some(16));
        assert_eq!(timestamp.minute_start, Some(40));
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.kind, "inactive");
        assert_eq!(timestamp.year_start, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn active() {
        let doc = parse("<2012-03-29 16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.hour_start, Some(16));
        assert_eq!(timestamp.minute_start, Some(40));
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.kind, "active");
        assert_eq!(timestamp.year_start, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_without_time() {
        let doc = parse("<2012-03-29>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.hour_start, None);
        assert_eq!(timestamp.minute_start, None);
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.year_start, 2012);
    }
}

// test-org/at-planning-p
mod at_planning_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_heading() {
        let doc = parse("* Headline\nDEADLINE: <2014-03-04 tue.>");
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.deadline.as_deref(), Some("<2014-03-04 tue.>"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_heading() {
        let doc = parse("DEADLINE: <2014-03-04 tue.>");
        assert!(doc.planning_lines.is_empty());
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn in_inline_task() {
        let doc = parse_with(
            "*** Inlinetask\nDEADLINE: <2014-03-04 tue.>\n*** END",
            Setup::InlineTask3,
        );
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.deadline.as_deref(), Some("<2014-03-04 tue.>"));
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.parent, Kind::InlineTask);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_line_inline_task() {
        let doc = parse_with(
            "*** Inlinetask\nDEADLINE: <2014-03-04 tue.>",
            Setup::InlineTask3,
        );
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.deadline.as_deref(), None);
        assert!(doc.planning_lines.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_single_line_task() {
        let doc = parse_with(
            "* Headline\n*** Inlinetask\nDEADLINE: <2014-03-04 tue.>",
            Setup::InlineTask3,
        );
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.deadline.as_deref(), None);
        assert!(doc.planning_lines.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_inline_task_end() {
        let doc = parse_with(
            "* Headline\n*** Inlinetask\n*** END\nDEADLINE: <2014-03-04 tue.>",
            Setup::InlineTask3,
        );
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.deadline.as_deref(), None);
        assert!(doc.planning_lines.is_empty());
    }
}

// test-org/at-timestamp-p
mod at_timestamp_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn full_date_and_offsets() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.begin, 0);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.end, 16);
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.kind, "active");
        assert_eq!(timestamp.year_start, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn missing_brackets() {
        let doc = parse("2012-03-29 Thu");
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn with_time() {
        let doc = parse("<2012-03-29 Thu 12:34>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_start, Some(12));
        assert_eq!(timestamp.minute_start, Some(34));
    }

    #[test]
    #[ignore = "parser pending"]
    fn with_repeater() {
        let doc = parse("<2012-03-29 Thu +2y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_unit.as_deref(), Some("year"));
        assert_eq!(timestamp.repeater_value, Some(2));
    }

    #[test]
    #[ignore = "parser pending"]
    fn ends_before_unicode_punctuation() {
        let doc = parse("<2012-03-29 Thu>»");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.end, 16);
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_alone() {
        let doc = parse("<2012-03-29>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_start, 29);
    }

    #[test]
    #[ignore = "parser pending"]
    fn time_without_weekday() {
        let doc = parse("<2012-03-29 12:34>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.hour_start, Some(12));
        assert_eq!(timestamp.minute_start, Some(34));
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2012-03-29 Thu]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.kind, "inactive");
    }

    #[test]
    #[ignore = "parser pending"]
    fn scheduled_is_planning() {
        let doc = parse("* H\nSCHEDULED: <2012-03-29 Thu>");
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.scheduled.as_deref(), Some("<2012-03-29 Thu>"));
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn property_value_is_literal() {
        let doc = parse("* H\n:PROPERTIES:\n:PROP: <2012-03-29 Thu>\n:END:");
        let [node_property] = exactly(&doc.node_properties);
        assert_eq!(node_property.value, "<2012-03-29 Thu>");
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn clock_owns_timestamp() {
        let doc = parse("CLOCK: [2012-03-29 Thu]");
        let [clock] = exactly(&doc.clocks);
        assert_eq!(clock.value.as_deref(), Some("[2012-03-29 Thu]"));
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_comment() {
        let doc = parse("# <2012-03-29 Thu>");
        assert_eq!(doc.comments.len(), 1);
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_fixed_width() {
        let doc = parse(": <2012-03-29 Thu>");
        assert_eq!(doc.fixed_width_blocks.len(), 1);
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inside_example() {
        let doc = parse("#+BEGIN_EXAMPLE\n<2012-03-29 Thu>\n#+END_EXAMPLE");
        assert_eq!(doc.example_blocks.len(), 1);
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive_inside_comment() {
        let doc = parse("# [2012-03-29 Thu]");
        assert_eq!(doc.comments.len(), 1);
        assert!(doc.timestamps.is_empty());
    }
}

// test-org/timestamp-from-string
mod timestamp_from_string {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_document() {
        let doc = parse("");
        let [root] = exactly(&doc.roots);
        assert!(root.children.is_empty());
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn incomplete() {
        let doc = parse("<2012-03-29");
        assert!(doc.timestamps.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn active() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.raw_value, "<2012-03-29 Thu>");
        assert_eq!(timestamp.kind, "active");
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2014-03-04 Tue]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.raw_value, "[2014-03-04 Tue]");
        assert_eq!(timestamp.kind, "inactive");
    }
}
