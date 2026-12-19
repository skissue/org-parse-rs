// SPDX-License-Identifier: GPL-3.0-or-later

// clock-parser
mod clock_parser {
    use crate::support::*;

    #[test]
    fn running() {
        let doc = parse("CLOCK: [2012-01-01 sun. 00:01]");
        let [(duration, timestamp)] =
            exactly(elements!(&doc, E::Clock { timestamp, duration } => (*duration, timestamp)));
        assert_eq!(duration, None);
        assert!(duration.is_none());
        assert_eq!(
            timestamp.as_ref().map(|t| t.raw),
            Some("[2012-01-01 sun. 00:01]")
        );
    }

    #[test]
    fn mixed_case_keyword() {
        let doc = parse("Clock: [2012-01-01 sun. 00:01]");
        let [(duration, timestamp)] =
            exactly(elements!(&doc, E::Clock { timestamp, duration } => (*duration, timestamp)));
        assert_eq!(duration, None);
        assert!(duration.is_none());
        assert_eq!(
            timestamp.as_ref().map(|t| t.raw),
            Some("[2012-01-01 sun. 00:01]")
        );
    }

    #[test]
    fn closed() {
        let doc = parse("CLOCK: [2012-01-01 sun. 00:01]--[2012-01-01 sun. 00:02] =>  0:01");
        let [(duration, timestamp)] =
            exactly(elements!(&doc, E::Clock { timestamp, duration } => (*duration, timestamp)));
        assert_eq!(duration, Some("0:01"));
        assert!(duration.is_some());
        assert_eq!(
            timestamp.as_ref().map(|t| t.raw),
            Some("[2012-01-01 sun. 00:01]--[2012-01-01 sun. 00:02]")
        );
    }

    #[test]
    fn duration_without_timestamp() {
        let doc = parse("CLOCK: =>  0:11");
        let [(duration, timestamp)] =
            exactly(elements!(&doc, E::Clock { timestamp, duration } => (*duration, timestamp)));
        assert_eq!(duration, Some("0:11"));
        assert!(duration.is_some());
        assert_eq!(timestamp.as_ref().map(|t| t.raw), None);
    }
}

// planning-parser
mod planning_parser {
    use crate::support::*;

    #[test]
    fn closed() {
        let doc = parse("* H\nCLOSED: [2012-03-29 thu.]");
        let [planning] = exactly(elements!(&doc, E::Planning(planning) => planning));
        assert_eq!(
            planning.closed.as_ref().map(|t| t.raw),
            Some("[2012-03-29 thu.]")
        );
    }

    #[test]
    fn deadline() {
        let doc = parse("* H\nDEADLINE: <2012-03-29 thu.>");
        let [planning] = exactly(elements!(&doc, E::Planning(planning) => planning));
        assert_eq!(
            planning.deadline.as_ref().map(|t| t.raw),
            Some("<2012-03-29 thu.>")
        );
    }

    #[test]
    fn scheduled() {
        let doc = parse("* H\nSCHEDULED: <2012-03-29 thu.>");
        let [planning] = exactly(elements!(&doc, E::Planning(planning) => planning));
        assert_eq!(
            planning.scheduled.as_ref().map(|t| t.raw),
            Some("<2012-03-29 thu.>")
        );
    }

    #[test]
    fn requires_headline() {
        let doc = parse("DEADLINE: <2012-03-29 thu.>");
        assert!(elements!(&doc, E::Planning(_)).is_empty());
    }

    #[test]
    fn comment_interrupts_planning() {
        let doc = parse("* H\n# Comment\nDEADLINE: <2012-03-29 thu.>");
        assert!(elements!(&doc, E::Planning(_)).is_empty());
    }

    #[test]
    fn blank_interrupts_planning() {
        let doc = parse("* H\n\nDEADLINE: <2012-03-29 thu.>");
        assert!(elements!(&doc, E::Planning(_)).is_empty());
    }
}

// timestamp-parser
mod timestamp_parser {
    use crate::support::*;

    #[test]
    fn active_without_weekday() {
        let doc = parse("<2012-03-29 16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Active(_), None)
        ));
    }

    #[test]
    fn date_without_time() {
        let doc = parse("<2012-03-29 Thu>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.time.map(|time| time.hour), None);
        assert_eq!(timestamp.time.map(|time| time.minute), None);
    }

    #[test]
    fn date_with_time() {
        let doc = parse("<2012-03-29 Thu 16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(start_date(timestamp).day, 29);
        assert_eq!(timestamp.time.map(|time| time.hour), Some(16));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(40));
        assert_eq!(start_date(timestamp).month, 3);
        assert_eq!(start_date(timestamp).year, 2012);
    }

    #[test]
    fn inactive() {
        let doc = parse("[2012-03-29 Thu 16:40]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), None)
        ));
    }

    #[test]
    fn time_range() {
        let doc = parse("<2012-03-29 Thu 7:30-16:40>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(end_date(timestamp).day, 29);
        assert_eq!(end_time(timestamp).map(|time| time.hour), Some(16));
        assert_eq!(timestamp.time.map(|time| time.hour), Some(7));
        assert_eq!(end_time(timestamp).map(|time| time.minute), Some(40));
        assert_eq!(timestamp.time.map(|time| time.minute), Some(30));
        assert_eq!(end_date(timestamp).month, 3);
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Active(_), Some(_))
        ));
        assert_eq!(end_date(timestamp).year, 2012);
    }

    #[test]
    fn inactive_date_range() {
        let doc = parse("[2012-03-29 Thu 16:40]--[2012-03-29 Thu 16:41]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            (timestamp.start, timestamp.end),
            (TimestampStart::Inactive(_), Some(_))
        ));
    }

    #[test]
    fn date_range_without_time() {
        let doc = parse("[2011-07-14 Thu]--[2012-03-29 Thu]");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(end_time(timestamp).map(|time| time.hour), None);
        assert_eq!(end_time(timestamp).map(|time| time.minute), None);
    }

    #[test]
    fn catch_up_repeater() {
        let doc = parse("<2012-03-29 Thu ++1y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::CatchUp)
        ));
    }

    #[test]
    fn repeater_with_deadline() {
        let doc = parse("<2012-03-29 Thu ++1y/2y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.and_then(|r| r.deadline).map(|i| i.unit),
            Some(Unit::Year)
        ));
        assert_eq!(
            timestamp.repeater.and_then(|r| r.deadline).map(|i| i.value),
            Some(2)
        );
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::CatchUp)
        ));
    }

    #[test]
    fn first_warning() {
        let doc = parse("<2012-03-29 Thu --1y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert_eq!(timestamp.warning.map(|w| w.first_only), Some(true));
    }

    #[test]
    fn repeat_with_warning() {
        let doc = parse("<2012-03-29 Thu +1y -1y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::Cumulate)
        ));
        assert_eq!(timestamp.warning.map(|w| w.first_only), Some(false));
    }

    #[test]
    fn repeater_deadline_with_warning() {
        let doc = parse("<2012-03-29 Thu +1y/2y -1y>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(
            timestamp.repeater.and_then(|r| r.deadline).map(|i| i.unit),
            Some(Unit::Year)
        ));
        assert_eq!(
            timestamp.repeater.and_then(|r| r.deadline).map(|i| i.value),
            Some(2)
        );
        assert!(matches!(
            timestamp.repeater.map(|r| r.kind),
            Some(RepeatKind::Cumulate)
        ));
        assert_eq!(timestamp.warning.map(|w| w.first_only), Some(false));
    }

    #[test]
    fn single_date() {
        let doc = parse("<2023-07-02 Sun>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(timestamp.end.is_none());
    }

    #[test]
    fn single_time() {
        let doc = parse("<2023-07-02 Sun 12:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(timestamp.end.is_none());
    }

    #[test]
    fn same_day_time_range() {
        let doc = parse("<2023-07-02 Sun 12:00-13:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Time(_))));
    }

    #[test]
    fn identical_times_still_form_range() {
        let doc = parse("<2023-07-02 Sun 12:00-12:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Time(_))));
    }

    #[test]
    fn repeated_date() {
        let doc = parse("<2023-07-02 Sun>--<2023-07-02 Sun>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn consecutive_dates() {
        let doc = parse("<2023-07-02 Sun>--<2023-07-03 Mon>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn identical_timed_dates() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-02 Sun 12:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn different_timed_dates() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-03 Mon 13:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn time_only_on_first_same_date() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-02 Sun>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn time_only_on_first_different_dates() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-03 Mon>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn two_times_on_same_date() {
        let doc = parse("<2023-07-02 Sun 12:00>--<2023-07-02 Sun 13:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }

    #[test]
    fn repeater_on_range_start() {
        let doc = parse("<2023-07-02 Sun 12:00 +5d>--<2023-07-02 Sun 13:00>");
        let [timestamp] = exactly(objects!(&doc, O::Timestamp(timestamp) => timestamp));
        assert!(matches!(timestamp.end, Some(TimestampEnd::Date(..))));
    }
}
