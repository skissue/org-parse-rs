// SPDX-License-Identifier: MIT

use crate::inline_task_config;
use crate::support::*;

#[test]
fn lowercase_planning_keyword_sets_only_the_headline_closed_time() {
    let doc = parse("* H\nscheduled: <2026-01-01>\n");
    let [plan] = exactly(elements!(&doc, E::Planning(p) => p));
    assert!(plan.closed.is_none());
    assert!(plan.deadline.is_none());
    assert!(plan.scheduled.is_none());
    let heading = doc.headings[0].heading.planning.as_ref().unwrap();
    assert_eq!(heading.closed.as_ref().unwrap().raw, "<2026-01-01>");
    assert!(heading.deadline.is_none());
    assert!(heading.scheduled.is_none());
}

#[test]
fn uppercase_planning_repeater_is_a_year_only_on_the_headline() {
    let doc = parse("* H\nSCHEDULED: <2026-01-01 +1M>\n");
    let [plan] = exactly(elements!(&doc, E::Planning(p) => p));
    let scheduled = plan.scheduled.as_ref().unwrap();
    assert_eq!(scheduled.raw, "<2026-01-01 +1M>");
    assert!(scheduled.repeater.is_none());
    let heading = doc.headings[0].heading.planning.as_ref().unwrap();
    let stamp = heading.scheduled.as_ref().unwrap();
    assert_eq!(stamp.raw, scheduled.raw);
    let repeater = stamp.repeater.unwrap();
    assert!(matches!(repeater.kind, RepeatKind::Cumulate));
    assert_eq!(repeater.interval.value, Count::Small(1));
    assert!(matches!(repeater.interval.unit, Unit::Year));
}

#[test]
fn only_the_planning_element_requires_exact_interval_case() {
    let doc = parse(
        "* H <2026-01-01 +1M>\nSCHEDULED: <2026-01-01 +1M>\n<2026-01-01 +1M>\nCLOCK: [2026-01-01 +1M]\n",
    );
    let [title, body] = exactly(objects!(&doc, O::Timestamp(t) => t));
    let [clock] = exactly(elements!(&doc, E::Clock { timestamp: Some(t), .. } => t));
    for stamp in [title, body, clock] {
        assert!(matches!(stamp.repeater.unwrap().interval.unit, Unit::Year));
    }
    let [plan] = exactly(elements!(&doc, E::Planning(p) => p));
    assert!(plan.scheduled.as_ref().unwrap().repeater.is_none());
}

#[test]
fn headline_planning_matches_intervals_before_interpreting_their_case() {
    let doc =
        parse("* H\n  SCHEDULED: <2026-01-01 .+2D/4W --3H> DEADLINE:<2026-01-02 ++2m/3M -5Y>\n");
    let heading = doc.headings[0].heading.planning.as_ref().unwrap();
    let scheduled = heading.scheduled.as_ref().unwrap();
    let repeat = scheduled.repeater.unwrap();
    assert!(matches!(repeat.kind, RepeatKind::Restart));
    assert_eq!(repeat.interval.value, Count::Small(2));
    assert!(matches!(repeat.interval.unit, Unit::Year));
    let limit = repeat.deadline.unwrap();
    assert_eq!(limit.value, Count::Small(4));
    assert!(matches!(limit.unit, Unit::Year));
    let warning = scheduled.warning.unwrap();
    assert!(warning.first_only);
    assert_eq!(warning.interval.value, Count::Small(3));
    assert!(matches!(warning.interval.unit, Unit::Year));
    let deadline = heading.deadline.as_ref().unwrap();
    let [plan] = exactly(elements!(&doc, E::Planning(p) => p));
    let element = plan.deadline.as_ref().unwrap();
    for stamp in [deadline, element] {
        let repeat = stamp.repeater.unwrap();
        assert!(matches!(repeat.kind, RepeatKind::CatchUp));
        assert!(matches!(repeat.interval.unit, Unit::Month));
    }
    assert!(matches!(
        deadline.repeater.unwrap().deadline.unwrap().unit,
        Unit::Year
    ));
    assert!(matches!(
        deadline.warning.unwrap().interval.unit,
        Unit::Year
    ));
    assert!(element.repeater.unwrap().deadline.is_none());
    assert!(element.warning.is_none());
}

#[test]
fn interval_counts_require_digits_and_normalize_leading_zeros() {
    let doc = parse("<2026-01-01 +d -w +000d/00y -003w>");
    let [stamp] = exactly(objects!(&doc, O::Timestamp(t) => t));
    let repeat = stamp.repeater.unwrap();
    assert_eq!(repeat.interval.value, Count::Small(0));
    assert_eq!(repeat.deadline.unwrap().value, Count::Small(0));
    assert_eq!(stamp.warning.unwrap().interval.value, Count::Small(3));
}

#[test]
fn interval_counts_are_numeric_through_u64_max() {
    let doc = parse("<2026-01-01 ++00018446744073709551615h/4294967296y -0007d>");
    let [stamp] = exactly(objects!(&doc, O::Timestamp(t) => t));
    let repeat = stamp.repeater.unwrap();
    assert_eq!(repeat.interval.value.as_u64(), Some(u64::MAX));
    assert_eq!(repeat.interval.value.to_string(), "18446744073709551615");
    assert_eq!(repeat.deadline.unwrap().value, Count::Small(4_294_967_296));
    let warning = stamp.warning.unwrap();
    assert_eq!(warning.interval.value.as_u64(), Some(7));
    assert_eq!(warning.interval.value.to_string(), "7");
}

#[test]
fn oversized_intervals_win_before_later_small_matches() {
    let doc = parse(
        "<2026-01-01 .+00018446744073709551616d/00340282366920938463463374607431768211456m \
         --0012345678901234567890123456789012345678901234567890w +1y -2d>",
    );
    let [stamp] = exactly(objects!(&doc, O::Timestamp(t) => t));
    let repeat = stamp.repeater.unwrap();
    assert_eq!(repeat.interval.value.as_u64(), None);
    assert_eq!(repeat.interval.value, Count::Large("18446744073709551616"));
    assert_eq!(repeat.interval.value.to_string(), "18446744073709551616");
    assert!(matches!(repeat.kind, RepeatKind::Restart));
    assert!(matches!(repeat.interval.unit, Unit::Day));
    let deadline = repeat.deadline.unwrap();
    assert_eq!(
        deadline.value.to_string(),
        "340282366920938463463374607431768211456"
    );
    assert!(matches!(deadline.unit, Unit::Month));
    let warning = stamp.warning.unwrap();
    assert!(warning.first_only);
    assert_eq!(
        warning.interval.value.to_string(),
        "12345678901234567890123456789012345678901234567890"
    );
    assert!(matches!(warning.interval.unit, Unit::Week));
}

#[test]
fn last_planning_match_wins_independently_for_each_property() {
    let doc = parse(
        "* H\n\tCLOSED: [2026-01-01] Deadline: <2026-01-02> xsCheDuleD: [2026-01-03] DEADLINE: <2026-01-04> SCHEDULED: <2026-01-05> SCHEDULED:\n",
    );
    let heading = doc.headings[0].heading.planning.as_ref().unwrap();
    let [plan] = exactly(elements!(&doc, E::Planning(p) => p));
    assert_eq!(heading.closed.as_ref().unwrap().raw, "[2026-01-03]");
    assert_eq!(plan.closed.as_ref().unwrap().raw, "[2026-01-01]");
    for properties in [heading, plan] {
        assert_eq!(properties.deadline.as_ref().unwrap().raw, "<2026-01-04>");
        assert!(properties.scheduled.is_none());
    }
}

#[test]
fn headline_planning_reads_only_the_immediate_next_line() {
    let doc = parse(
        "* H\n\nDEADLINE: <2026-01-01>\n* K\nSCHEDULED:\nDEADLINE: <2026-01-02>\n* J\n# comment\nCLOSED: [2026-01-03]\n",
    );
    let [blank, empty, comment] = exactly(headlines(&doc));
    assert!(blank.heading.planning.is_none());
    assert!(comment.heading.planning.is_none());
    let p = empty.heading.planning.as_ref().unwrap();
    assert!(p.scheduled.is_none());
    assert!(p.deadline.is_none());
    assert!(p.closed.is_none());
    assert_eq!(elements!(&doc, E::Planning(_)).len(), 1);
}

#[test]
fn only_terminated_inline_tasks_have_heading_planning() {
    let doc = inline_task_config().parse(
        "*************** A\nDEADLINE: <2026-01-01>\n*************** B\n  Scheduled: <2026-01-01>\n*************** END\n",
    );
    let [single, terminated] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
    assert_eq!(terminated.true_level.get(), 15);
    assert_eq!(terminated.level.get(), 15);
    assert!(single.planning.is_none());
    let p = terminated.planning.as_ref().unwrap();
    assert_eq!(p.closed.as_ref().unwrap().raw, "<2026-01-01>");
    let [plan] = exactly(elements!(&doc, E::Planning(p) => p));
    assert!(plan.closed.is_none());
}

#[test]
fn blank_after_planning_detaches_properties_but_keeps_the_drawer() {
    let doc = parse("* H\nSCHEDULED: <2023-01-01>\n\n:PROPERTIES:\n:foo: bar\n:END:");
    assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    let section = doc.headings[0].section.as_ref().unwrap();
    assert_elements!(section.elements, [E::Planning(_), E::PropertyDrawer(_)]);
    assert_eq!(section.elements[0].post_blank, 1);
    assert_eq!(property(&section.elements, "FOO"), None);
}
