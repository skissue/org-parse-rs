// SPDX-License-Identifier: GPL-3.0-or-later

// clock-parser
mod clock_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn running() {
        let doc = parse("CLOCK: [2012-01-01 sun. 00:01]");
        let [clock] = exactly(&doc.clocks);
        assert_eq!(clock.duration.as_deref(), None);
        assert_eq!(clock.status, "running");
        assert_eq!(clock.value.as_deref(), Some("[2012-01-01 sun. 00:01]"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn mixed_case_keyword() {
        let doc = parse("Clock: [2012-01-01 sun. 00:01]");
        let [clock] = exactly(&doc.clocks);
        assert_eq!(clock.duration.as_deref(), None);
        assert_eq!(clock.status, "running");
        assert_eq!(clock.value.as_deref(), Some("[2012-01-01 sun. 00:01]"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn closed() {
        let doc = parse("CLOCK: [2012-01-01 sun. 00:01]--[2012-01-01 sun. 00:02] =>  0:01");
        let [clock] = exactly(&doc.clocks);
        assert_eq!(clock.duration.as_deref(), Some("0:01"));
        assert_eq!(clock.status, "closed");
        assert_eq!(
            clock.value.as_deref(),
            Some("[2012-01-01 sun. 00:01]--[2012-01-01 sun. 00:02]")
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn duration_without_timestamp() {
        let doc = parse("CLOCK: =>  0:11");
        let [clock] = exactly(&doc.clocks);
        assert_eq!(clock.duration.as_deref(), Some("0:11"));
        assert_eq!(clock.status, "closed");
        assert_eq!(clock.value.as_deref(), None);
    }
}

// planning-parser
mod planning_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn closed() {
        let doc = parse("* H\nCLOSED: [2012-03-29 thu.]");
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.closed.as_deref(), Some("[2012-03-29 thu.]"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn deadline() {
        let doc = parse("* H\nDEADLINE: <2012-03-29 thu.>");
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.deadline.as_deref(), Some("<2012-03-29 thu.>"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn scheduled() {
        let doc = parse("* H\nSCHEDULED: <2012-03-29 thu.>");
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.scheduled.as_deref(), Some("<2012-03-29 thu.>"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn requires_headline() {
        let doc = parse("DEADLINE: <2012-03-29 thu.>");
        assert!(doc.planning_lines.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_interrupts_planning() {
        let doc = parse("* H\n# Comment\nDEADLINE: <2012-03-29 thu.>");
        assert!(doc.planning_lines.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn blank_interrupts_planning() {
        let doc = parse("* H\n\nDEADLINE: <2012-03-29 thu.>");
        assert!(doc.planning_lines.is_empty());
    }
}

// timestamp-parser
mod timestamp_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn active_without_weekday() {
        let doc = parse("<2012-03-29 16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.kind, "active");
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_without_time() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_start, None);
        assert_eq!(timestamp.minute_start, None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_with_time() {
        let doc = parse("<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_start, 29);
        assert_eq!(timestamp.hour_start, Some(16));
        assert_eq!(timestamp.minute_start, Some(40));
        assert_eq!(timestamp.month_start, 3);
        assert_eq!(timestamp.year_start, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive() {
        let doc = parse("[2012-03-29 Thu 16:40]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.kind, "inactive");
    }

    #[test]
    #[ignore = "parser pending"]
    fn time_range() {
        let doc = parse("<2012-03-29 Thu 7:30-16:40>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.day_end, 29);
        assert_eq!(timestamp.hour_end, Some(16));
        assert_eq!(timestamp.hour_start, Some(7));
        assert_eq!(timestamp.minute_end, Some(40));
        assert_eq!(timestamp.minute_start, Some(30));
        assert_eq!(timestamp.month_end, 3);
        assert_eq!(timestamp.kind, "active-range");
        assert_eq!(timestamp.year_end, 2012);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inactive_date_range() {
        let doc = parse("[2012-03-29 Thu 16:40]--[2012-03-29 Thu 16:41]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.kind, "inactive-range");
    }

    #[test]
    #[ignore = "parser pending"]
    fn date_range_without_time() {
        let doc = parse("[2011-07-14 Thu]--[2012-03-29 Thu]");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.hour_end, None);
        assert_eq!(timestamp.minute_end, None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn catch_up_repeater() {
        let doc = parse("<2012-03-29 Thu ++1y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), Some("catch-up"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeater_with_deadline() {
        let doc = parse("<2012-03-29 Thu ++1y/2y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_deadline_unit.as_deref(), Some("year"));
        assert_eq!(timestamp.repeater_deadline_value, Some(2));
        assert_eq!(timestamp.repeater_type.as_deref(), Some("catch-up"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn first_warning() {
        let doc = parse("<2012-03-29 Thu --1y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.warning_type.as_deref(), Some("first"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeat_with_warning() {
        let doc = parse("<2012-03-29 Thu +1y -1y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_type.as_deref(), Some("cumulate"));
        assert_eq!(timestamp.warning_type.as_deref(), Some("all"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeater_deadline_with_warning() {
        let doc = parse("<2012-03-29 Thu +1y/2y -1y>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.repeater_deadline_unit.as_deref(), Some("year"));
        assert_eq!(timestamp.repeater_deadline_value, Some(2));
        assert_eq!(timestamp.repeater_type.as_deref(), Some("cumulate"));
        assert_eq!(timestamp.warning_type.as_deref(), Some("all"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_date() {
        let doc = parse("<2023-07-02 Sun>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn single_time() {
        let doc = parse("<2023-07-02 Sun 12:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn same_day_time_range() {
        let doc = parse("<2023-07-02 Sun 12:00-13:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("timerange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn identical_times_still_form_range() {
        let doc = parse("<2023-07-02 Sun 12:00-12:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("timerange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_date() {
        let doc = parse("<2023-07-02 Sun>--<2023-07-02 Sun>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn consecutive_dates() {
        let doc = parse("<2023-07-02 Sun>--<2023-07-03 Mon>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn identical_timed_dates() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-02 Sun 12:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn different_timed_dates() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-03 Mon 13:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn time_only_on_first_same_date() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-02 Sun>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn time_only_on_first_different_dates() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-03 Mon>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn two_times_on_same_date() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-02 Sun 13:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeater_on_range_start() {
        let doc = parse("<2023-07-02 Sun 12:00 +5d>--<2023-07-02 Sun 13:00>");
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.range_type.as_deref(), Some("daterange"));
    }
}
