// SPDX-License-Identifier: MIT

use crate::support::*;

#[test]
fn running_clock_can_span_a_range_after_a_spaced_date() {
    let doc =
        parse("CLOCK: [2024-04-02 09:00]--[2024-04-02 10:00]\nCLOCK: [2024-04-02]--[2024-04-03]");
    let [(stamp, duration)] =
        exactly(elements!(&doc, E::Clock { timestamp, duration } => (timestamp, duration)));
    assert!(duration.is_none());
    assert_eq!(
        stamp.as_ref().map(|s| s.raw),
        Some("[2024-04-02 09:00]--[2024-04-02 10:00]")
    );
    let [stamp] = exactly(objects!(&doc, O::Timestamp(t) => t));
    assert_eq!(stamp.raw, "[2024-04-02]--[2024-04-03]");
}

#[test]
fn date_range_prefers_second_time_then_explicit_range_end() {
    let doc = parse(
        "<2024-01-01 Mon 09:00-10:30>--<2024-01-02 Tue>\n<2024-01-01 09:00-10:30>--<2024-01-02 14:15>",
    );
    let [first, second] = exactly(objects!(&doc, O::Timestamp(t) => t));
    assert_eq!(end_time(first).map(|t| (t.hour, t.minute)), Some((10, 30)));
    assert_eq!(end_time(second).map(|t| (t.hour, t.minute)), Some((14, 15)));
}

#[test]
fn ordinary_dates_and_diary_expressions_search_different_time_positions() {
    let doc =
        parse("<2024-01-01 Mon nonsense 10:20> <2024-01-01 Mon 08:99-12:50> <%%(foo)X8:00-10:00>");
    let [extra, invalid, diary] = exactly(objects!(&doc, O::Timestamp(t) => t));
    assert!(extra.time.is_none());
    assert_eq!(invalid.time.unwrap().minute, 99);
    assert!(invalid.end.is_none());
    assert_eq!(diary.time.unwrap().hour, 8);
    assert_eq!(end_time(diary).unwrap().hour, 10);
}

#[test]
fn diary_fields_can_extend_past_the_first_closing_bracket() {
    let doc = parse("<%%(foo [bar]) 10:25> end");
    let [diary] = exactly(objects!(&doc, O::Timestamp(t) => t));
    assert_eq!(diary.raw, "<%%(foo [bar]");
    assert!(matches!(diary.start, TimestampStart::Diary("(foo [bar])")));
    assert_eq!(diary.time.map(|t| (t.hour, t.minute)), Some((10, 25)));
    let [tail] = exactly(objects!(&doc, O::Text(s) => *s));
    assert_eq!(tail, ") 10:25> end");
}

#[test]
fn diary_date_ranges_consume_the_second_date_but_use_the_diary_times() {
    let doc = parse("<%%(hi) 12:23-13:00>--[2022-02-03 14:20] <%%(foo)>--<2020-01-01>");
    let [timed, plain] = exactly(objects!(&doc, O::Timestamp(t) => t));
    assert_eq!(timed.raw, "<%%(hi) 12:23-13:00>--[2022-02-03 14:20]");
    assert!(matches!(timed.start, TimestampStart::Diary("(hi)")));
    assert!(matches!(timed.end, Some(TimestampEnd::DiaryRange(Some(_)))));
    assert_eq!(timed.time.map(|t| (t.hour, t.minute)), Some((12, 23)));
    assert_eq!(end_time(timed).map(|t| (t.hour, t.minute)), Some((13, 0)));
    assert_eq!(plain.raw, "<%%(foo)>--<2020-01-01>");
    assert!(matches!(plain.end, Some(TimestampEnd::DiaryRange(None))));
    assert!(end_time(plain).is_none());
}

#[test]
fn unfinished_dates_do_not_consume_the_timestamp_on_the_next_line() {
    let source = format!("{}\n<2026-12-19>", "[2020-01-01 ".repeat(20_000));
    let doc = parse(&source);
    let [stamp] = exactly(objects!(&doc, O::Timestamp(stamp) => stamp));
    assert_eq!(stamp.raw, "<2026-12-19>");
}

#[test]
fn unfinished_diary_timestamps_do_not_hide_dates_or_later_entries() {
    let source = format!(
        "{}<2020-01-01> <%%(a)>\n<%%(foo\n<%%(x)>",
        "<%%(".repeat(50_000)
    );
    let doc = parse(&source);
    let stamps = objects!(&doc, O::Timestamp(t) => t.raw);
    assert_eq!(stamps, ["<2020-01-01>", "<%%(a)>", "<%%(x)>"]);
}

#[test]
fn overlapping_diary_expressions_share_times_but_have_distinct_spans() {
    let count = 50_000;
    let source = format!(
        "{}) 12:03-14:04> <%%(a) 09:58> <%%(a)]<%%(b>",
        "<%%(x]".repeat(count)
    );
    let doc = parse(&source);
    let stamps = objects!(&doc, O::Timestamp(t) => t);
    assert_eq!(stamps.len(), count + 2);
    for (i, stamp) in stamps[..count].iter().enumerate() {
        let TimestampStart::Diary(expr) = stamp.start else {
            panic!()
        };
        assert_eq!(expr.len(), (count - i) * 6 - 2);
        assert_eq!(stamp.raw, "<%%(x]");
        assert_eq!(stamp.time.map(|t| (t.hour, t.minute)), Some((12, 3)));
        assert_eq!(end_time(stamp).map(|t| (t.hour, t.minute)), Some((14, 4)));
    }
    assert_eq!(
        stamps[count].time.map(|t| (t.hour, t.minute)),
        Some((9, 58))
    );
    assert_eq!(stamps[count + 1].raw, "<%%(a)]");
}
