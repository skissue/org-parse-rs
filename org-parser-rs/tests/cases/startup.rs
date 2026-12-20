// SPDX-License-Identifier: MIT

use crate::inline_task_config;
use crate::support::*;

#[test]
fn startup_cannot_enable_inline_tasks_on_an_odd_level_outline() {
    let doc = try_parse("#+STARTUP: odd inlinetask\n*************** Task").unwrap();
    let [headline] = exactly(headlines(&doc));
    assert_eq!(headline.heading.raw_title, "Task");
    assert_eq!(headline.heading.true_level.get(), 15);
    assert_eq!(headline.heading.level.get(), 8);
}

#[test]
fn inline_tasks_reject_odd_levels_even_without_task_syntax() {
    let err = inline_task_config()
        .try_parse("* Heading\n  #+sTaRtUp: oddeven\x0bOdD\r\n")
        .unwrap_err();
    assert_eq!(err, ParseError::InlineTasksWithOddLevels);
}

#[test]
fn form_feed_ends_the_startup_keyword_before_a_second_colon() {
    let err = inline_task_config()
        .try_parse("#+STARTUP:odd\x0c:foo")
        .unwrap_err();
    assert_eq!(err, ParseError::InlineTasksWithOddLevels);
}

#[test]
fn vertical_tab_can_be_part_of_a_keyword_name() {
    let doc = inline_task_config().parse("#+STARTUP:odd\x0b:foo");
    let [key] = exactly(elements!(&doc, E::Keyword { key, .. } => key));
    assert_eq!(key, "STARTUP:ODD\x0b");
}

#[test]
fn later_oddeven_restores_inline_tasks_for_the_whole_document() {
    let doc = inline_task_config()
        .try_parse("#+STARTUP: odd\n*************** Task\n#+STARTUP: oddeven")
        .unwrap();
    assert_eq!(elements!(&doc, E::InlineTask { .. }).len(), 1);
}

#[test]
fn literal_startup_does_not_conflict_with_inline_tasks() {
    let doc = inline_task_config()
        .parse("#+begin_example\r\n#+STARTUP: odd\r\n#+end_example\n*************** Task");
    let [value] = exactly(elements!(&doc, E::ExampleBlock { value, .. } => value));
    assert_eq!(value, "#+STARTUP: odd\r\n");
    assert_eq!(elements!(&doc, E::InlineTask { .. }).len(), 1);
}

#[test]
fn carriage_return_after_the_closer_leaves_startup_exposed() {
    let doc = parse("#+begin_example\r\n#+STARTUP: odd\r\n#+end_example\r\n");
    assert_elements!(
        doc.preamble.unwrap().elements,
        [
            E::Paragraph(_),
            E::Keyword { value: "odd", .. },
            E::Paragraph(_)
        ]
    );
}

#[test]
#[should_panic(expected = "inline tasks are not supported with #+STARTUP: odd")]
fn parse_panics_when_inline_tasks_and_odd_levels_are_enabled() {
    inline_task_config().parse("#+STARTUP: odd\n*************** Task");
}

#[test]
fn odd_startup_reduces_levels_without_changing_the_outline() {
    let doc = parse("#+STARTUP: odd\n* Home\n*** Groceries\n**** Fruit\n***** Apples\n");
    let [home, groceries, fruit, apples] = exactly(headlines(&doc));
    assert_eq!(home.heading.level.get(), 1);
    assert_eq!(groceries.heading.true_level.get(), 3);
    assert_eq!(groceries.heading.level.get(), 2);
    assert_eq!(fruit.heading.true_level.get(), 4);
    assert_eq!(fruit.heading.level.get(), 3);
    assert_eq!(apples.heading.true_level.get(), 5);
    assert_eq!(apples.heading.level.get(), 3);
    assert_eq!(fruit.children[0].heading.raw_title, "Apples");
}

#[test]
fn startup_applies_buffer_wide_but_ignores_literal_blocks() {
    let doc = parse(
        "*** First\n#+sTaRtUp: oddeven indent ODD\n#+BEGIN_EXAMPLE\n#+STARTUP: oddeven\n#+END_EXAMPLE\n*** Second",
    );
    let [first, second] = exactly(headlines(&doc));
    assert_eq!(first.heading.level.get(), 2);
    assert_eq!(second.heading.level.get(), 2);
}

#[test]
fn later_oddeven_restores_star_levels() {
    let doc = parse("#+STARTUP: odd\n*** A\n#+STARTUP: noindent oddeven\n*** B");
    let [first, second] = exactly(headlines(&doc));
    assert_eq!(first.heading.true_level.get(), 3);
    assert_eq!(first.heading.level.get(), 3);
    assert_eq!(second.heading.level.get(), 3);
}

#[test]
fn startup_splits_at_vertical_tabs_but_not_nonbreaking_spaces() {
    for (separator, expected) in [('\x0b', 2), ('\u{a0}', 3)] {
        let source = format!("#+STARTUP: odd{separator}indent\n*** H\n");
        let doc = parse(&source);
        let [h] = exactly(headlines(&doc));
        assert_eq!(h.heading.true_level.get(), 3);
        assert_eq!(h.heading.level.get(), expected);
    }
}
