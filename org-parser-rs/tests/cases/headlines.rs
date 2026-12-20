// SPDX-License-Identifier: MIT

use crate::inline_task_config;
use crate::support::*;

#[test]
fn deep_headings_are_headlines_by_default() {
    let doc = parse("*************** Task\nbody\n*************** END");
    let [task, end] = exactly(headlines(&doc));
    assert_eq!(task.heading.level.get(), 15);
    assert_elements!(task.section.as_ref().unwrap().elements, [E::Paragraph(_)]);
    assert_eq!(end.heading.raw_title, "END");
}

#[test]
fn headline_raw_title_keeps_a_trailing_nonbreaking_space() {
    let doc = parse("* Note\u{a0}\r\n");
    let [headline] = exactly(headlines(&doc));
    assert_eq!(headline.heading.raw_title, "Note\u{a0}");
}

fn nested_headlines(depth: usize) -> String {
    (1..=depth)
        .map(|level| format!("{} Heading\n", "*".repeat(level)))
        .collect()
}

#[test]
fn headline_depth_accepts_32_by_default() {
    let source = nested_headlines(32);
    let doc = try_parse(&source).unwrap();
    assert_eq!(headlines(&doc).len(), 32);
}

#[test]
fn headline_depth_rejects_33_by_default() {
    let err = try_parse(&nested_headlines(33)).unwrap_err();
    assert_eq!(err, ParseError::HeadlineDepthExceeded { limit: 32 });
}

#[test]
fn headline_depth_stops_recursion_on_deep_outlines() {
    let err = try_parse(&nested_headlines(2500)).unwrap_err();
    assert_eq!(err, ParseError::HeadlineDepthExceeded { limit: 32 });
}

#[test]
#[should_panic(expected = "headline depth exceeds the configured limit of 32")]
fn parse_panics_beyond_the_default_headline_depth() {
    parse(&nested_headlines(33));
}

#[test]
fn callers_can_raise_the_headline_depth_limit() {
    let config = Config {
        max_headline_depth: 33,
        ..Config::default()
    };
    let source = nested_headlines(33);
    let doc = config.try_parse(&source).unwrap();
    assert_eq!(headlines(&doc).len(), 33);
}

#[test]
fn headline_depth_counts_ancestors_not_stars_or_siblings() {
    let config = Config {
        max_headline_depth: 2,
        ..Config::default()
    };
    let doc = config.parse(
        "**** Root\n********** A\n******* B\n* New\n************************************** C",
    );
    assert_eq!(doc.headings.len(), 2);
    assert_eq!(doc.headings[0].children.len(), 2);
    assert_eq!(doc.headings[1].children.len(), 1);
}

#[test]
fn odd_levels_still_count_each_nested_headline() {
    let config = Config {
        max_headline_depth: 1,
        ..Config::default()
    };
    let err = config
        .try_parse("#+STARTUP: odd\n**** A\n***** B")
        .unwrap_err();
    assert_eq!(err, ParseError::HeadlineDepthExceeded { limit: 1 });
}

#[test]
fn inline_tasks_do_not_count_toward_headline_depth() {
    let config = Config {
        max_headline_depth: 1,
        ..inline_task_config()
    };
    let doc = config.parse("* Root\n*************** Task\nbody\n*************** END");
    let [root] = exactly(headlines(&doc));
    assert_elements!(
        root.section.as_ref().unwrap().elements,
        [E::InlineTask { .. }]
    );
}

#[test]
fn zero_headline_depth_allows_only_a_preamble() {
    let config = Config {
        max_headline_depth: 0,
        ..Config::default()
    };
    assert!(config.parse("Text").headings.is_empty());
    let err = config.try_parse("Text\n* Root").unwrap_err();
    assert_eq!(err, ParseError::HeadlineDepthExceeded { limit: 0 });
}

#[test]
fn todo_must_start_at_the_title_boundary() {
    let doc = parse("#+TODO: É | DONE\n* \rÉ Work");
    let h = &doc.headings[0].heading;
    assert!(h.todo.is_none());
    assert_eq!(h.raw_title, "É Work");
    assert!(matches!(h.title[0].kind, ObjectKind::Text("\rÉ Work")));
}

#[test]
fn keyword_separators_and_empty_titles() {
    let doc = parse("* TODO\tH\n* COMMENT\tH\n* COMMENT\n* TODO :tag:\n* [#A]");
    let h = &doc.headings;
    assert!(h[0].heading.todo.is_none());
    assert!(!h[1].heading.commented);
    assert!(h[2].heading.title.is_empty());
    assert!(matches!(h[3].heading.title[0].kind, ObjectKind::Text("")));
    assert!(h[4].heading.title.is_empty());
}

#[test]
fn first_valid_priority_ends_the_heading_prefix() {
    let doc = parse("* before [#42] H\n* [#65] H\n* [#01] H\n* [#a] H\n* [#64] H");
    let h = &doc.headings;
    assert_eq!(h[0].heading.priority, Some(42));
    assert_eq!(h[0].heading.raw_title, "H");
    assert_eq!(h[1].heading.priority, None);
    assert_eq!(h[2].heading.priority, None);
    assert_eq!(h[3].heading.priority, Some(97));
    assert_eq!(h[4].heading.priority, Some(64));
}

#[test]
fn tags_need_nonempty_groups_of_org_tag_characters() {
    let doc = parse("* ok :f\u{301}:\n* next :x²:\n* a ::\n* b :::\n* c :one::two:");
    let [ok, next, a, b, c] = exactly(headlines(&doc));
    assert_eq!(ok.heading.tags, ["f\u{301}"]);
    assert_eq!(next.heading.raw_title, "next :x²:");
    assert_eq!(a.heading.raw_title, "a ::");
    assert_eq!(b.heading.tags, ["", ""]);
    assert_eq!(c.heading.tags, ["one", "", "two"]);
}
