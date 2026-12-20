// SPDX-License-Identifier: MIT

//! Full-document regressions outside the translated upstream inventory.

pub mod support;

use support::*;

fn inline_task_config() -> Config {
    Config {
        inline_task_min_level: Some(15),
        ..Config::default()
    }
}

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

#[test]
fn inline_tasks_separate_plain_lists() {
    for task in [
        "*************** H\n",
        "*************** H\nSCHEDULED: <2026-01-01>\n*************** END\n",
    ] {
        let source = format!("- item\n{task}- next\n");
        let doc = inline_task_config().parse(&source);
        let section = doc.preamble.as_ref().unwrap();
        assert_elements!(
            section.elements,
            [
                E::PlainList { .. },
                E::InlineTask { .. },
                E::PlainList { .. }
            ]
        );
        let [first, next] = exactly(items(&doc));
        assert_eq!(&source[first.span.clone()], "- item\n");
        assert_eq!(&source[next.span.clone()], "- next\n");
    }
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
fn leading_crlf_does_not_belong_to_the_section() {
    let doc = parse("\r\né");
    let section = doc.preamble.unwrap();
    assert_eq!(section.span, 2..4);
    assert_eq!(section.elements[0].span, 2..4);
    assert!(
        matches!(&section.elements[0].kind, ElementKind::Paragraph(p) if matches!(p[0].kind, ObjectKind::Text("é")))
    );
}

#[test]
fn dollar_boundary_preserves_the_following_display_math() {
    let doc = parse("$α$+1 $α$$β$$");
    let section = doc.preamble.unwrap();
    let ElementKind::Paragraph(p) = &section.elements[0].kind else {
        panic!()
    };
    assert_objects!(p, [O::Text("$α$+1 $α"), O::LatexFragment("$$β$$")]);
}

#[test]
fn macro_whitespace_collapses_before_splitting_arguments() {
    let doc = parse("{{{m(  a\n  b , c  )}}}");
    let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args));
    assert_eq!(args, &["a b ", " c"]);
}

#[test]
fn invalid_macro_and_backend_names_leave_nested_markup_visible() {
    let doc = parse("{{{mé(*β*)}}} @@é: *β* @@");
    let section = doc.preamble.unwrap();
    let ElementKind::Paragraph(p) = &section.elements[0].kind else {
        panic!()
    };
    assert_eq!(
        p.iter()
            .filter(|o| matches!(o.kind, ObjectKind::Bold(_)))
            .count(),
        2
    );
}

#[test]
fn long_underline_runs_preserve_each_level() {
    let markers = "_".repeat(2048);
    let source = format!("{markers}é{markers}");
    let doc = parse(&source);
    let section = doc.preamble.unwrap();
    let ElementKind::Paragraph(p) = &section.elements[0].kind else {
        panic!()
    };
    let mut node = &p[0];
    for depth in 0..markers.len() {
        assert_eq!(node.span, depth..source.len() - depth);
        let ObjectKind::Underline(children) = &node.kind else {
            panic!()
        };
        node = &children[0];
    }
    assert!(matches!(node.kind, ObjectKind::Text("é")));
}

#[test]
fn literal_blocks_do_not_set_todo_keywords() {
    let doc = parse("#+begin_example\n#+TODO: WAIT | DONE\n#+end_example\n* WAIT test");
    assert!(doc.headings[0].heading.todo.is_none());
    assert_eq!(doc.headings[0].heading.raw_title, "WAIT test");
}

#[test]
fn dynamic_block_accepts_a_closer_without_a_colon() {
    let doc = parse("#+begin: chart\n#+end\n");
    assert_elements!(doc.preamble.unwrap().elements, [E::DynamicBlock { .. }]);
}

#[test]
fn dynamic_block_preserves_trailing_argument_spaces() {
    let doc = parse("#+begin: chart  :scope tree \n#+end:\n");
    let [args] = exactly(elements!(&doc, E::DynamicBlock { parameters, .. } => *parameters));
    assert_eq!(args, Some(":scope tree "));
}

#[test]
fn block_name_separators_do_not_always_start_parameters() {
    let doc = inline_task_config()
        .parse("#+begin: chart\x0cargs\n#+end:\n#+begin_src org\r\n#+STARTUP: odd\r\n#+end_src");
    assert_elements!(
        doc.preamble.unwrap().elements,
        [
            E::DynamicBlock {
                name: "chart",
                parameters: None,
                ..
            },
            E::SrcBlock {
                language: Some("org"),
                parameters: None,
                ..
            },
        ]
    );
}

#[test]
fn incomplete_source_in_a_drawer_cannot_hide_a_later_keyword() {
    let doc =
        parse(":DRAWER:\n#+begin_src org\n:END:\n#+TODO: WAIT | DONE\n#+end_src\n* WAIT test");
    let heading = &doc.headings[0].heading;
    assert_eq!(heading.todo.unwrap().keyword, "WAIT");
    assert_eq!(heading.raw_title, "test");
}

#[test]
fn latex_environments_do_not_set_todo_keywords() {
    let doc = parse("\\begin{env}\n#+TODO: WAIT | DONE\n\\end{env}\n* WAIT test");
    assert!(doc.headings[0].heading.todo.is_none());
}

#[test]
fn latex_closers_can_follow_text_on_any_line() {
    let doc = parse("\\begin{equation*}x\\end{equation*}\nText\n\\BEGIN{env}\ny \\end{Env}");
    let section = doc.preamble.unwrap();
    let [first, middle, last] = &section.elements[..] else {
        panic!()
    };
    assert!(matches!(
        first.kind,
        ElementKind::LatexEnvironment("\\begin{equation*}x\\end{equation*}\n")
    ));
    assert!(matches!(middle.kind, ElementKind::Paragraph(_)));
    assert!(matches!(
        last.kind,
        ElementKind::LatexEnvironment("\\BEGIN{env}\ny \\end{Env}")
    ));
}

#[test]
fn babel_arguments_can_span_lines_but_value_is_the_first_line() {
    let doc = parse("#+CALL: f(x=1,\n y=2) :results raw\nAfter");
    let section = doc.preamble.unwrap();
    let ElementKind::BabelCall {
        value,
        call: Some(call),
    } = &section.elements[0].kind
    else {
        panic!()
    };
    assert_eq!(*value, "f(x=1,");
    assert_eq!(call.arguments, "x=1,\n y=2");
    assert_eq!(call.end_header, Some(":results raw"));
    assert_eq!(section.elements[0].post_blank, 1);
    assert_eq!(&doc.source[section.elements[1].span.clone()], "After");
}

#[test]
fn babel_headers_do_not_extend_the_keyword_name() {
    let doc = parse("#+CALL:f[:results output](x=1)");
    let section = doc.preamble.unwrap();
    let ElementKind::BabelCall {
        call: Some(call), ..
    } = &section.elements[0].kind
    else {
        panic!()
    };
    assert_eq!(call.inside_header, Some(":results output"));
    assert_eq!(call.arguments, "x=1");
}

#[test]
fn trailing_crlf_blank_lines_end_paragraph_contents_without_adding_post_blank() {
    let text = "a\r\n\r\nb\r\n\r\n";
    let doc = parse(text);
    let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
    assert_eq!(paragraph.span, 0..text.len());
    assert_eq!(paragraph.post_blank, 0);
    let E::Paragraph(objects) = &paragraph.kind else {
        unreachable!()
    };
    assert_objects!(objects, [O::Text("a\r\n\r\nb\r\n")]);
}

#[test]
fn headline_limits_block_lookahead_inside_a_paragraph() {
    let doc = parse("Text\n#+BEGIN_SRC lang\n* H\n#+END_SRC");
    let section = doc.preamble.unwrap();
    assert_eq!(section.elements.len(), 1);
    let ElementKind::Paragraph(p) = &section.elements[0].kind else {
        panic!()
    };
    assert!(matches!(p[0].kind, ObjectKind::Text("Text\n#+BEGIN")));
    assert!(matches!(p[1].kind, ObjectKind::Subscript(_)));
    assert_eq!(p[1].post_blank, 1);
    assert!(matches!(p[2].kind, ObjectKind::Text("lang\n")));
}

#[test]
fn a_tab_after_the_hash_breaks_a_comment() {
    let doc = parse("# a\n#\tb\n# c\n");
    assert_elements!(
        doc.preamble.unwrap().elements,
        [E::Comment(_), E::Paragraph(_), E::Comment(_)]
    );
}

#[test]
fn indented_crlf_blank_belongs_to_the_list_not_its_last_item() {
    let doc = parse(" - item\r\n   \r\n next\r\n");
    let [list] = exactly(elements!(&doc, E::PlainList { .. }));
    assert_eq!(list.post_blank, 1);
    let E::PlainList { items, .. } = &list.kind else {
        unreachable!()
    };
    assert_eq!(items[0].span, 0..9);
}

#[test]
fn crlf_results_have_an_empty_value() {
    let doc = parse("#+RESULTS:\r\ntext");
    let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
    assert!(matches!(
        paragraph.affiliated[0].kind,
        org_parser_rs::AffiliatedKind::Results { value: "", .. }
    ));
}

#[test]
fn spaced_short_caption_starts_the_next_paragraph() {
    let doc = parse("A\n#+CAPTION[one two]: cap\nB");
    let section = doc.preamble.unwrap();
    assert_eq!(section.elements.len(), 2);
    assert_eq!(section.elements[0].span, 0..2);
    let caption = &section.elements[1].affiliated[0];
    let org_parser_rs::AffiliatedKind::Caption { short, .. } = &caption.kind else {
        panic!()
    };
    assert!(matches!(short[0].kind, ObjectKind::Text("one two")));
}

#[test]
fn keyword_key_can_contain_colons() {
    let doc = parse("#+a:b: c:d");
    let section = doc.preamble.unwrap();
    assert!(
        matches!(&section.elements[0].kind, ElementKind::Keyword { key, value: "c:d" } if key == "A:B")
    );
}

#[test]
fn end_can_open_a_drawer_when_it_has_a_closer() {
    let doc = parse(":END:\ntext\n:END:");
    let section = doc.preamble.unwrap();
    assert!(
        matches!(&section.elements[0].kind, ElementKind::Drawer { name: "END", body } if body.elements.len() == 1)
    );
}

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
fn table_el_keeps_literal_rows_between_complete_rules() {
    let doc = parse("+---+---+\n| *x* | y |\n+---+---+\nAfter");
    let [table] = exactly(elements!(&doc, E::Table { .. }));
    assert_eq!(table.span.start, 0);
    assert!(matches!(
        table.kind,
        E::Table {
            contents: Table::TableEl("+---+---+\n| *x* | y |\n+---+---+\n"),
            ..
        }
    ));
    assert!(nodes!(&doc, Node::Row).is_empty());
    assert!(objects!(&doc, O::Bold(_)).is_empty());
}

#[test]
fn cell_restrictions_and_formula_separator() {
    let doc = parse("| [12%] | src_c{v} | *b* |\n#+tblfm:no-space\n");
    let [_, _, third] = exactly(nodes!(&doc, Node::Cell));
    assert!(objects!(&doc, O::StatisticsCookie(_)).is_empty());
    assert!(objects!(&doc, O::InlineSrcBlock { .. }).is_empty());
    assert_objects!(third.contents, [O::Bold(_)]);
    let [parent] =
        exactly(nodes!(&doc, (Node::Object(Object { kind: O::Bold(_), .. }), parent) => parent));
    assert!(matches!(parent, Node::Cell(_)));
    let [formulas] = exactly(elements!(&doc, E::Table { formulas, .. } => formulas));
    assert!(formulas.is_empty());
    let [key] = exactly(elements!(&doc, E::Keyword { key, .. } => key));
    assert_eq!(key, "TBLFM");
}

#[test]
fn footnote_contexts_and_indented_body_after_affiliation() {
    let doc = parse("#+caption: [fn:bad]\nText [FN:x] [fn:é]\n#+name: f\n[FN:é]\n  abc\n");
    let [reference] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
    assert_eq!(reference, Some("é"));
    let [(label, body)] =
        exactly(elements!(&doc, E::FootnoteDefinition { label, body } => (*label, body)));
    assert_eq!(body.pre_blank, 2);
    assert_eq!(label, "é");
}

#[test]
fn empty_script_contents_have_no_text_node() {
    let doc = parse("a_{}");
    let [contents] = exactly(objects!(&doc, O::Subscript(c) => c));
    assert!(contents.is_empty());
}

#[test]
fn extra_citation_separators_preserve_affixes_and_trailing_text() {
    let doc = parse("[cite:;;pre; @one @x;middle;@two;more;t]");
    let [(prefix, contents, suffix)] = exactly(objects!(&doc,
        O::Citation { prefix, contents, suffix, .. } => (prefix, contents, suffix)));
    assert_objects!(prefix, [O::Text(";;pre")]);
    assert_objects!(suffix, [O::Text("t")]);
    assert_objects!(
        contents,
        [
            O::CitationReference { .. },
            O::CitationReference { .. },
            O::Text("more;")
        ]
    );
    let [(_, first_suffix), (second_prefix, _)] = exactly(objects!(&doc,
        O::CitationReference { prefix, suffix, .. } => (prefix, suffix)));
    assert_objects!(first_suffix, [O::Text(" @x")]);
    assert_objects!(second_prefix, [O::Text("middle;")]);
}

#[test]
fn table_formula_outside_the_item_is_also_a_section_keyword() {
    let doc = parse("- item\n  | x |\n#+TBLFM: v");
    let [item] = exactly(items(&doc));
    assert_eq!(item.span.end, 15);
    let [table] = exactly(elements!(&doc, E::Table { .. }));
    let E::Table { contents, formulas } = &table.kind else {
        panic!()
    };
    assert_eq!(rows(contents).last().unwrap().span.end, 15);
    assert_eq!(formulas.as_slice(), ["v"]);
    assert_eq!(table.span, 7..25);
    let [(key, value, parent)] = exactly(nodes!(&doc,
        (Node::Element(Element { kind: E::Keyword { key, value }, .. }), parent) => (key, *value, parent)));
    assert!(matches!(parent, Node::Section(_)));
    assert_eq!(key, "TBLFM");
    assert_eq!(value, "v");
}

#[test]
fn space_only_first_line_stays_in_the_block_paragraph() {
    let doc = parse("#+begin_quote\n  \nBody\n#+end_quote");
    let section = doc.preamble.unwrap();
    let ElementKind::QuoteBlock(body) = &section.elements[0].kind else {
        panic!()
    };
    let [paragraph] = &body.elements[..] else {
        panic!()
    };
    assert_eq!(paragraph.post_blank, 0);
    assert!(
        matches!(&paragraph.kind, ElementKind::Paragraph(p) if matches!(p[0].kind, ObjectKind::Text("  \nBody\n")))
    );
}

#[test]
fn list_counter_prefix_ignores_case() {
    let doc = parse("1. [@START:3] item");
    let [item] = exactly(items(&doc));
    assert_eq!(item.counter, Some(Count::Small(3)));
    let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
    assert_eq!(paragraph.span.start, 14);
    let E::Paragraph(contents) = &paragraph.kind else {
        panic!()
    };
    assert_objects!(contents, [O::Text("item")]);
}

#[test]
fn oversized_list_counter_leaves_the_checkbox_and_body_intact() {
    let digits = "9".repeat(310);
    let source = format!("1. [@start:000{digits}] [X] first");
    let doc = parse(&source);
    let [item] = exactly(items(&doc));
    assert_eq!(item.counter.unwrap().to_string(), digits);
    let Some(Count::Large(value)) = item.counter else {
        panic!()
    };
    assert!(source.substr_range(value).is_some());
    assert!(matches!(item.checkbox, Some(Checkbox::On)));
    assert_eq!(&source[item.body.span.clone().unwrap()], "first");
}

#[test]
fn list_counters_require_a_single_letter_or_decimal_digits() {
    let doc = parse("1. [@000] zero\n2. [@z] last\n3. [@] empty\n4. [@+2] sign\n5. [@2z] mixed");
    let [zero, letter, empty, signed, mixed] = exactly(items(&doc));
    assert_eq!(zero.counter, Some(Count::Small(0)));
    assert_eq!(letter.counter, Some(Count::Small(26)));
    for item in [empty, signed, mixed] {
        assert_eq!(item.counter, None);
    }
}

#[test]
fn oversized_source_numbering_subtracts_one_across_trailing_zeros() {
    let doc = parse("#+begin_src text -n 0001000000000000000000000000000000 -i\nx\n#+end_src");
    let [switches] = exactly(elements!(&doc, E::SrcBlock { switches, .. } => switches));
    let numbering = switches.numbering.unwrap();
    assert!(matches!(
        numbering,
        Numbering::New {
            start: Count::Large("1000000000000000000000000000000")
        }
    ));
    assert_eq!(
        numbering.offset().to_string(),
        "999999999999999999999999999999"
    );
    assert!(switches.preserve_indent);
}

#[test]
fn example_block_finds_switches_in_the_full_header() {
    let doc = parse("#+begin_example   -invalid notes +n 4  \n#+end_example");
    let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
    assert_eq!(switches.raw, Some("-invalid notes +n 4  "));
    assert!(!switches.preserve_indent);
    assert_eq!(
        switches.numbering,
        Some(Numbering::Continued {
            start: Count::Small(4)
        })
    );
}

#[test]
fn oversized_offset_decrements_the_last_nonzero_digit_and_keeps_the_prefix() {
    let doc = parse("#+begin_example +n 12345678901234567890123456000\nx\n#+end_example");
    let [numbering] =
        exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches.numbering.unwrap()));
    assert_eq!(
        numbering.offset().to_string(),
        "12345678901234567890123455999"
    );
}

#[test]
fn example_switches_keep_unrecognized_text() {
    let doc = parse("#+begin_example sh\n#+end_example");
    let [raw] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches.raw));
    assert_eq!(raw, Some("sh"));
}

#[test]
fn example_switches_scan_the_whole_header_after_spaces() {
    let doc = parse(
        "#+begin_example   note -i  \n#+end_example\n\
         #+begin_example   \n#+end_example\n\
         #+begin_example\t-i\n#+end_example",
    );
    let [mixed, empty, tab] =
        exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
    assert!(mixed.preserve_indent);
    assert_eq!(mixed.raw, Some("note -i  "));
    assert_eq!(empty.raw, Some(""));
    assert_eq!(tab.raw, None);
    assert!(!tab.preserve_indent);
}

#[test]
fn only_example_numbering_requires_a_word_boundary_after_the_count() {
    let doc = parse(
        "#+begin_example -n 0x\nx\n#+end_example\n\
         #+begin_example +n 000abc\nx\n#+end_example\n\
         #+begin_example -n0x\nx\n#+end_example\n\
         #+begin_src text -n 0x\nx\n#+end_src",
    );
    let [new, continued, attached] =
        exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches.numbering));
    assert_eq!(new.unwrap().offset().to_string(), "0");
    assert_eq!(continued.unwrap().offset().to_string(), "0");
    assert!(attached.is_none());
    let [(source, parameters)] = exactly(
        elements!(&doc, E::SrcBlock { switches, parameters, .. } => (switches, *parameters)),
    );
    assert_eq!(source.numbering.unwrap().offset().to_string(), "-1");
    assert_eq!(parameters, Some("x"));
}

#[test]
fn example_numbering_observes_unicode_word_endings() {
    let doc = parse(
        "#+begin_example -n 2\u{1171e}\nx\n#+end_example\n\
         #+begin_example -n2\u{1171e}\nx\n#+end_example\n\
         #+begin_example -n 0\u{897}\nx\n#+end_example",
    );
    let offsets = elements!(&doc, E::ExampleBlock { switches, .. } =>
        switches.numbering.map(|n| n.offset().to_string()));
    assert_eq!(offsets, ["1", "1", "0"].map(|s| Some(s.to_owned())));
}

#[test]
fn zero_example_numbering_has_a_negative_offset() {
    let doc = parse("#+begin_example +n 000\nx\n#+end_example");
    let [switches] = exactly(elements!(&doc, E::ExampleBlock { switches, .. } => switches));
    let numbering = switches.numbering.unwrap();
    assert!(matches!(
        numbering,
        Numbering::Continued {
            start: Count::Small(0)
        }
    ));
    assert_eq!(numbering.offset().to_string(), "-1");
}

#[test]
fn block_numbering_keeps_the_first_switch_across_the_u64_boundary() {
    let doc = parse(
        "#+begin_src text -n 18446744073709551615\nx\n#+end_src\n\
                     #+begin_example +n18446744073709551616 -n 1\nx\n#+end_example",
    );
    let [source, example] = exactly(
        elements!(&doc, E::SrcBlock { switches, .. } | E::ExampleBlock { switches, .. } => switches.numbering.unwrap()),
    );
    assert!(matches!(
        source,
        Numbering::New {
            start: Count::Small(u64::MAX)
        }
    ));
    assert_eq!(source.offset().to_string(), "18446744073709551614");
    assert!(matches!(
        example,
        Numbering::Continued {
            start: Count::Large("18446744073709551616")
        }
    ));
    assert_eq!(example.offset().to_string(), "18446744073709551615");
}

#[test]
fn unicode_combining_mark_prevents_an_entity_ending() {
    let doc = parse("\\alpha\u{897}");
    let [fragment] = exactly(objects!(&doc, O::LatexFragment(value) => *value));
    assert_eq!(fragment, "\\alpha");
}

#[test]
fn radio_links_observe_unicode_case_and_word_boundaries() {
    let doc = parse("<<<\u{1c89}>>> \u{1c8a} \u{1c8a}\u{897}");
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["\u{1c8a}"]);
}

#[test]
fn radio_target_parses_only_minimal_markup() {
    let doc = parse(r"<<<*bold* \alpha [12%] src_a{b} {{{test}}}>>>");
    let [contents] = exactly(objects!(&doc, O::RadioTarget { contents, .. } => contents));
    assert_objects!(
        contents,
        [
            O::Bold(_),
            O::Entity { .. },
            O::Text(_),
            O::Subscript(_),
            O::Text(_)
        ]
    );
    assert!(objects!(&doc, O::StatisticsCookie(_)).is_empty());
    assert!(objects!(&doc, O::InlineSrcBlock { .. }).is_empty());
    assert!(objects!(&doc, O::Macro { .. }).is_empty());
}

#[test]
fn footnotes_and_citations_use_org_word_syntax() {
    let doc = parse("x[fn:50%$'] [cite:@Jose\u{301}’s]\n[fn:50%$'] y");
    let [reference] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
    let [definition] = exactly(elements!(&doc, E::FootnoteDefinition { label, .. } => *label));
    assert_eq!(reference, Some("50%$'"));
    assert_eq!(definition, "50%$'");
    let [(key, suffix)] =
        exactly(objects!(&doc, O::CitationReference { key, suffix, .. } => (*key, suffix)));
    assert_eq!(key, "Jose\u{301}");
    assert_objects!(suffix, [O::Text("’s")]);
}

#[test]
fn only_the_first_inline_prefix_letter_requires_lowercase() {
    let doc = parse("x[fN:1] [cITE:@a] [FN:2] [Cite:@b]");
    let [reference] = exactly(objects!(&doc, O::FootnoteReference { label, .. } => *label));
    let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
    assert_eq!(reference, Some("1"));
    assert_eq!(key, "a");
}

#[test]
fn crlf_blanks_count_only_at_the_end_of_a_footnote() {
    let doc = parse("[fn:1] a\r\n\r\n\r\nb\r\n\r\n");
    let section = doc.preamble.unwrap();
    let [definition] = &section.elements[..] else {
        panic!()
    };
    let ElementKind::FootnoteDefinition { body, .. } = &definition.kind else {
        panic!()
    };
    assert_eq!(body.span, Some(7..17));
    assert_eq!(definition.post_blank, 1);
}

#[test]
fn babel_requires_an_org_word_boundary() {
    let doc = parse("a%src_C{x} a\u{301}call_test() _src_C{yes} .call_f()");
    let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
    let [call] = exactly(objects!(&doc, O::InlineBabelCall(call) => call));
    assert_eq!(value, "yes");
    assert_eq!(call.name, "f");
}

#[test]
fn bracket_links_keep_source_spans_and_restrict_description_markup() {
    let doc = parse("Æ [[../é::A][Bold *é*]] \t tail");
    let [object] = exactly(objects!(&doc, O::Link(_)));
    let O::Link(link) = &object.kind else {
        panic!()
    };
    assert_eq!(
        &doc.source[object.span.clone()],
        "[[../é::A][Bold *é*]] \t "
    );
    assert_eq!(object.post_blank, 3);
    assert_eq!(link.format, LinkFormat::Bracket);
    assert!(!link.explicit_type);
    assert_eq!(link.kind, "file");
    assert_eq!(link.raw, "../é::A");
    assert_eq!(link.path, "../é");
    assert_eq!(link.search_option.as_deref(), Some("A"));
    assert_objects!(link.contents, [O::Text("Bold "), O::Bold(_)]);
    let [bold] = exactly(objects!(&doc, O::Bold(_)));
    assert_eq!(&doc.source[bold.span.clone()], "*é*");
}

#[test]
fn link_description_excludes_targets_notes_and_dates() {
    let doc = parse("[[a][*bold* [fn:x] <2020-01-01> file:ab {{{m}}} [33%] src_c{x} <<foo>>]]");
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_objects!(
        link.contents,
        [
            O::Bold(_),
            O::Text("[fn:x] <2020-01-01> file:ab "),
            O::Macro { .. },
            O::StatisticsCookie("[33%]"),
            O::InlineSrcBlock { .. },
            O::Text("<<foo>>"),
        ]
    );
}

#[test]
fn file_link_preserves_application_case_and_splits_at_first_search() {
    let doc =
        parse("[[FILE+SYS:///C:/path  \n  file::y::a]] [[file://host/share::]] [[file+other:foo]]");
    let [drive, remote, unknown] = exactly(objects!(&doc, O::Link(link) => link));
    assert!(drive.explicit_type);
    assert_eq!(drive.kind, "file");
    assert_eq!(drive.application.as_deref(), Some("SYS"));
    assert_eq!(drive.raw, "FILE+SYS:///C:/path file::y::a");
    assert_eq!(drive.path, "C:/path file");
    assert_eq!(drive.search_option.as_deref(), Some("y::a"));
    assert_eq!(remote.path, "//host/share");
    assert_eq!(remote.search_option.as_deref(), Some(""));
    assert_eq!(unknown.kind, "fuzzy");
    assert_eq!(unknown.path, "file+other:foo");
}

#[test]
fn implicit_home_links_require_a_known_user_before_the_first_slash() {
    let config = Config {
        home_user_exists: |name| name == "root",
        ..Config::default()
    };
    let doc = config.parse(concat!(
        "[[~root/doc::abc]] [[~root]] [[~root::abc]] ",
        "[[~org-nonexistent-user/doc::abc]] [[~/doc::abc]] [[~]]",
    ));
    let [path, home, no_slash, unknown, current, short] =
        exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(path.kind, "file");
    assert!(!path.explicit_type);
    assert_eq!(path.path, "~root/doc");
    assert_eq!(path.search_option.as_deref(), Some("abc"));
    assert_eq!(home.kind, "file");
    assert_eq!(home.path, "~root");
    assert_eq!(no_slash.kind, "fuzzy");
    assert_eq!(no_slash.path, "~root::abc");
    assert_eq!(unknown.kind, "fuzzy");
    assert_eq!(unknown.path, "~org-nonexistent-user/doc::abc");
    assert!(unknown.search_option.is_none());
    assert_eq!(current.path, "~/doc");
    assert_eq!(current.search_option.as_deref(), Some("abc"));
    assert_eq!(short.kind, "file");
}

#[cfg(target_os = "linux")]
#[test]
fn default_home_lookup_recognizes_the_current_account() {
    // Minimal containers may have no entry for the process UID.
    let Ok(user) = std::process::Command::new("id").arg("-un").output() else {
        return;
    };
    if !user.status.success() {
        return;
    }
    let name = std::str::from_utf8(&user.stdout).unwrap().trim_end();
    let source = format!("[[~{name}/doc]]");
    let doc = parse(&source);
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(link.kind, "file");
    assert_eq!(link.path, format!("~{name}/doc"));
}

#[test]
fn home_lookup_skips_addresses_replaced_by_an_abbreviation() {
    let config = Config {
        home_user_exists: |_| panic!("an HTTPS link needs no account lookup"),
        ..Config::default()
    };
    let doc = config.parse("[[~root]]\n#+LINK: ~root https://docs.invalid/%s");
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(link.kind, "https");
    assert_eq!(link.path, "//docs.invalid/");
}

#[test]
fn home_user_lookup_is_configurable_and_applies_after_abbreviation_expansion() {
    let config = Config {
        home_user_exists: |user| user == "project",
        ..Config::default()
    };
    let doc =
        config.parse("#+LINK: f ~project/%s\n[[f:doc::one]] [[~root/doc]] [[file:~root/doc]]");
    let [expanded, unknown, explicit] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(expanded.kind, "file");
    assert_eq!(expanded.path, "~project/doc");
    assert_eq!(expanded.search_option.as_deref(), Some("one"));
    assert_eq!(unknown.kind, "fuzzy");
    assert_eq!(explicit.kind, "file");
    assert!(explicit.explicit_type);
}

#[test]
fn bracket_link_distinguishes_escaped_delimiters_and_literal_slashes() {
    let doc = parse(concat!(
        r"[[a\\[b]]",
        "\n\n",
        r"[[a\\\\[b]] [[a\\\][é]] [[x][]]"
    ));
    let [escaped, described] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(escaped.path, r"a\\[b");
    assert_eq!(described.path, r"a\");
    assert_objects!(described.contents, [O::Text("é")]);
}

#[test]
fn malformed_link_leaves_display_math_delimiters_visible() {
    let doc = parse(r"[[a\\[b]] [[a\\\\[b]] [[a\\\][é]] [[x][]]");
    assert!(objects!(&doc, O::Link(_)).is_empty());
    let [fragment] = exactly(objects!(&doc, O::LatexFragment(value) => *value));
    assert_eq!(fragment, r"\[b]] [[a\\\\[b]] [[a\\\]");
}

#[test]
fn unfinished_bracket_links_leave_the_rest_of_a_long_paragraph_intact() {
    let unfinished = "[[a][".repeat(50_000);
    let source = format!("[[ok]] {unfinished} *end*");
    let doc = parse(&source);
    let [objects] = exactly(elements!(&doc, E::Paragraph(objects) => objects));
    assert_objects!(objects, [O::Link(_), O::Text(_), O::Bold(_)]);
    assert_eq!(&source[objects[1].span.clone()], format!("{unfinished} "));
}

#[test]
fn unfinished_angle_links_leave_the_rest_of_a_long_paragraph_intact() {
    let unfinished = "<file: ".repeat(100_000);
    let source = format!("<file:ok> {unfinished}*end*");
    let doc = parse(&source);
    let [objects] = exactly(elements!(&doc, E::Paragraph(objects) => objects));
    assert_objects!(objects, [O::Link(_), O::Text(_), O::Bold(_)]);
    assert_eq!(&source[objects[1].span.clone()], unfinished);
}

#[test]
fn unfinished_angle_links_stop_at_a_blank_continuation() {
    let source = format!("{}\n  > <file:still>", "<file: ".repeat(50_000));
    let doc = parse(&source);
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(link.format, LinkFormat::Angle);
    assert_eq!(link.path, "still");
}

#[test]
fn unfinished_cookies_leave_later_emphasis_visible() {
    let source = format!("[0/2] {} *end*", "[1".repeat(150_000));
    let doc = parse(&source);
    let [objects] = exactly(elements!(&doc, E::Paragraph(objects) => objects));
    assert_objects!(
        objects,
        [O::StatisticsCookie("[0/2]"), O::Text(_), O::Bold(_)]
    );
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

#[test]
fn plain_links_need_two_units_and_stop_at_unmatched_or_deep_groups() {
    let doc = parse(
        "cat:file:ab. file:x file:[] file:(a) file:x([]) file:x[a> file:aa((())) file:aa---! file:a✪ file:abc。，",
    );
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["ab", "x([])", "x[a>", "aa", "aa---", "a✪", "abc"]);
}

#[test]
fn angle_links_keep_raw_whitespace_but_join_continued_paths() {
    let doc = parse("<HTTPS://this \n   host/q x>  <file:> <https://no\n  > <shell:ls  *.org>");
    let [url, file, plain, shell] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(url.format, LinkFormat::Angle);
    assert_eq!(url.raw, "HTTPS://this \n   host/q x");
    assert_eq!(url.kind, "HTTPS");
    assert_eq!(url.path, "//thishost/q x");
    assert_eq!(file.format, LinkFormat::Angle);
    assert_eq!(file.path, "");
    assert_eq!(plain.format, LinkFormat::Plain);
    assert_eq!(plain.path, "//no");
    assert_eq!(shell.path, "ls  *.org");
}

#[test]
fn plain_links_and_inline_babel_start_at_script_boundaries() {
    let doc = parse(
        "x%file:aa xéfile:bb x\u{301}file:cc яfile:dd 中file:ee /file:ff shell:ls <other:test>\n\nяsrc_C{b} 日call_f()",
    );
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["dd", "ee", "ff", "ls"]);
    let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
    assert_eq!(value, "b");
    let [call] = exactly(objects!(&doc, O::InlineBabelCall(call) => call));
    assert_eq!(call.name, "f");
}

#[test]
fn link_abbreviations_use_the_last_local_definition_in_the_whole_document() {
    let config = Config {
        link_abbreviations: [("Org".into(), "https://orgmode.org/".into())].into(),
        ..Config::default()
    };
    let doc = config.parse(
        "* [[Org::one]] [[Org]] [[org:two]]\n#+LINK: Org https://first/\n#+begin_quote\n#+link: Org file:second/%s::find\n#+end_quote\n#+begin_example\n#+LINK: Org https://ignored/\n#+end_example",
    );
    let [first, empty, lower] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(first.raw, "file:second/one::find");
    assert_eq!(first.path, "second/one");
    assert_eq!(first.search_option.as_deref(), Some("find"));
    assert_eq!(empty.path, "second/");
    assert_eq!(lower.kind, "fuzzy");
    assert_eq!(lower.path, "org:two");
}

#[test]
fn abbreviation_placeholders_expand_once_after_link_unescaping() {
    let doc = parse(concat!(
        "#+LINK: \"Web search\" https://s/?q=%H\n#+LINK: file https://x/%h/%s/%s\n",
        "[[Web search:café \n a/b\\]~]] [[file:two words]] file:hi <file:hi>",
    ));
    let [query, bracket, plain, angle] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(query.path, "//s/?q=caf%C3%A9%20a%2Fb%5D~");
    assert_eq!(bracket.path, "//x/%h/two words/%s");
    assert_eq!(plain.kind, "file");
    assert_eq!(angle.kind, "file");
}

#[test]
fn unknown_abbreviation_functions_leave_the_original_address() {
    let doc = parse(
        "#+LINK: z https://x/%(unknown_placeholder)\n#+LINK: i https://x/%(identity)\n[[z:a]] [[i:a]]",
    );
    let [unknown, identity] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(unknown.kind, "fuzzy");
    assert_eq!(unknown.raw, "z:a");
    assert_eq!(identity.raw, "https://x/a");
}

#[test]
fn a_failed_abbreviation_removes_equal_templates_for_later_links() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s::here\n#+LINK: i https://x/%(identity)\n",
        "#+LINK: i https://x/%(identity)\n[[i:]] [[i:b]] [[i]] [[i::c][desc]]",
    ));
    let [empty, before, failed, after] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(empty.raw, "https://x/");
    assert_eq!(before.raw, "https://x/b");
    assert_eq!(failed.kind, "fuzzy");
    assert_eq!(failed.raw, "i");
    assert_eq!(after.kind, "file");
    assert_eq!(after.path, "good/c");
    assert_eq!(after.search_option.as_deref(), Some("here"));
    assert_objects!(after.contents, [O::Text("desc")]);
}

#[test]
fn abbreviation_failures_follow_body_order_even_across_paragraph_lookahead() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)\n",
        "* [[i:h]]\n[[i:b]]\n- *[[i]]* :: [[i:a]]\n** [[i:sub]]\n[[i:last]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(
        paths,
        ["good/h", "//x/b", "i", "good/a", "good/sub", "good/last"]
    );
}

#[test]
fn abbreviation_failures_in_titles_only_affect_later_titles() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)\n",
        "* [[i]]\n[[i:b]]\n** [[i:title]]\n[[i:a]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["i", "//x/b", "good/title", "//x/a"]);
}

#[test]
fn orphaned_captions_still_attempt_abbreviation_expansion() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)\n",
        "[[i:b]]\n#+caption: [[i]]\n\n[[i:a]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["//x/b", "good/a"]);
}

#[test]
fn rejected_affiliations_retry_the_remaining_captions_at_each_keyword() {
    let doc = parse(concat!(
        "#+LINK: i https://x/%(identity)\n#+LINK: i https://y/%(identity)\n",
        "#+NAME: n\n#+CAPTION: [[i]]\n\n[[i:a]]",
    ));
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(link.kind, "fuzzy");
    assert_eq!(link.path, "i:a");
}

#[test]
fn accepted_affiliations_expand_each_caption_only_once() {
    let doc = parse(concat!(
        "#+LINK: i https://x/%(identity)\n#+LINK: i https://y/%(identity)\n",
        "#+NAME: n\n#+CAPTION: [[i]]\n[[i:a]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["i", "//x/a"]);
}

#[test]
fn an_abbreviation_can_fail_inside_radio_target_markup() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s\n#+LINK: i https://bad/%(identity)\n",
        "<<<*[[i]]*>>> [[i:m]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["i", "good/m"]);
}

#[test]
fn radio_discovery_expands_preceding_title_links_before_the_body() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)\n",
        "* [[i]] <<<r>>>\n[[i:a]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["good/", "good/a"]);
}

#[test]
fn radio_discovery_skips_a_todo_keyword_defined_after_the_heading() {
    let doc = parse(concat!(
        "#+LINK: i https://x/%(identity)\n",
        "* [[i]] <<<r>>>\n[[i:a]]\n#+TODO: [[i]] | DONE",
    ));
    assert_eq!(
        doc.headings[0].heading.todo.as_ref().unwrap().keyword,
        "[[i]]"
    );
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(link.path, "//x/a");
}

#[test]
fn radio_discovery_excludes_the_todo_keyword_of_an_inline_task() {
    let doc = inline_task_config().parse(concat!(
        "*************** <<<t>>> task\nt\n*************** END\n",
        "#+TODO: <<<t>>> | DONE",
    ));
    let [task] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
    assert_eq!(task.todo.as_ref().unwrap().keyword, "<<<t>>>");
    assert!(objects!(&doc, O::Link(_)).is_empty());
}

#[test]
fn radio_discovery_expands_title_links_before_a_nonleading_priority() {
    let doc = parse("#+LINK: i https://x/%(identity)\n* [[i]] [#A] <<<r>>>\n[[i:a]]");
    assert_eq!(doc.headings[0].heading.raw_title, "<<<r>>>");
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(link.kind, "fuzzy");
    assert_eq!(link.path, "i:a");
}

#[test]
fn radio_discovery_keeps_targets_before_nonleading_priorities() {
    let doc = inline_task_config().parse(concat!(
        "* ab <<<r>>> [#A] title\nr\n",
        "*************** <<<t>>> [#A] task\nbody\n*************** END\nt",
    ));
    assert!(objects!(&doc, O::RadioTarget { .. }).is_empty());
    let paths = objects!(&doc, O::Link(link) => (link.kind.as_ref(), link.path.as_ref()));
    assert_eq!(paths, [("radio", "r"), ("radio", "t")]);
}

#[test]
fn radio_discovery_strips_comment_after_only_a_leading_uppercase_or_numeric_priority() {
    let doc = parse(concat!(
        "* [#A] COMMENT~<<<r>>>~\nr\n* [#a] COMMENT~<<<s>>>~\ns\n",
        "* [#42] COMMENT~<<<t>>>~ :tag:\nt\n* before [#A] COMMENT~<<<u>>>~\nu",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["s", "u"]);
}

#[test]
fn radio_discovery_enters_enclosing_markup_after_loading_all_definitions() {
    let doc = parse(concat!(
        "[[i:b]] *[[i]] <<<r>>>* [[i:a]]\n",
        "#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["good/b", "good/", "good/a"]);
}

// The first expansion of [[i]] disables the identity template. The paths
// distinguish a failure during discovery from one during the full parse.
#[track_caller]
fn assert_abbreviation_paths(body: &str, expected: &[&str]) {
    let source = format!("#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)\n{body}");
    let doc = parse(&source);
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, expected);
}

#[test]
fn radio_discovery_skips_links_in_neighboring_markup_and_after_the_target() {
    assert_abbreviation_paths(
        "[[i:b]] *[[i]]* <<<r>>> [[i]] [[i:a]]",
        &["//x/b", "i", "good/", "good/a"],
    );
}

#[test]
fn radio_discovery_expands_a_common_prefix_when_skipping_a_citation() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:*[[i]]*;@x] <<<r>>> [[i:a]]",
        &["good/b", "good/", "good/a"],
    );
}

#[test]
fn radio_discovery_skips_a_reference_prefix_outside_the_citation() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:*[[i]]* @x] <<<r>>> [[i:a]]",
        &["//x/b", "i", "good/a"],
    );
}

#[test]
fn radio_discovery_expands_a_common_suffix_before_entering_a_reference() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:@x <<<r>>>;*[[i]]*] [[i:a]] r",
        &["good/b", "good/", "good/a"],
    );
}

#[test]
fn radio_discovery_expands_the_whole_current_reference() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:@x <<<r>>> *[[i]]*] [[i:a]] r",
        &["good/b", "good/", "good/a"],
    );
}

#[test]
fn radio_discovery_expands_affixes_of_earlier_references() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:@x *[[i]]*;@y <<<r>>>] [[i:a]] r",
        &["good/b", "good/", "good/a"],
    );
}

#[test]
fn radio_discovery_skips_affixes_of_later_references() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:@x <<<r>>>;@y *[[i]]*] [[i:a]] r",
        &["//x/b", "i", "good/a"],
    );
}

#[test]
fn radio_discovery_does_not_enter_references_from_the_common_suffix() {
    assert_abbreviation_paths(
        "[[i:b]] [cite:@x *[[i]]*;@y;<<<r>>>] [[i:a]] r",
        &["//x/b", "i", "good/a"],
    );
}

#[test]
fn radio_discovery_checks_candidates_even_in_code() {
    let doc = parse(concat!(
        "#+LINK: i file:good/%s\n#+LINK: i https://x/%(identity)\n",
        "[[i:b]] [[i]] ~<<<r>>>~ [[i:a]] r",
    ));
    assert!(objects!(&doc, O::RadioTarget { .. }).is_empty());
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["good/b", "good/", "good/a"]);
}

#[test]
fn radio_discovery_ignores_invalid_candidates_and_other_paragraphs() {
    assert_abbreviation_paths(
        "[[i:b]] [[i]] ~<<< r>>>~\n\n<<<r>>> [[i:a]]",
        &["//x/b", "i", "good/a"],
    );
}

#[test]
fn radio_discovery_probes_once_per_occurrence_before_deduplication() {
    let doc = parse(concat!(
        "#+LINK: i https://x/%(identity)\n#+LINK: i https://y/%(identity)\n",
        "[[i:b]] [[i]] <<<r>>> <<<r>>>",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["i:b", "i"]);
}

#[test]
fn radio_discovery_does_not_retry_a_failed_link_at_one_candidate() {
    let doc = parse(concat!(
        "#+LINK: i https://x/%(identity)\n#+LINK: i https://y/%(identity)\n",
        "[[i:b]] [[i]] <<<r>>> [[i:a]]",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["//x/b", "i", "i:a"]);
}

#[test]
fn a_disabled_local_abbreviation_exposes_the_configured_default_before_translation() {
    let mut config = Config::default();
    config
        .link_abbreviations
        .insert("i".into(), "file:good/%s".into());
    config.link_translation = Some(|kind, path| {
        (kind == "file").then(|| ("https".into(), format!("//example.org/{path}")))
    });
    let doc = config.parse("#+LINK: i %(unknown)\n[[i:b]] [[i:a]]");
    let [failed, after] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(failed.raw, "i:b");
    assert_eq!(after.raw, "file:good/a");
    assert_eq!(after.kind, "https");
    assert_eq!(after.path, "//example.org/good/a");
}

fn parse_with_translation(source: &str) -> Document<'_> {
    Config {
        link_translation: Some(|kind, _| Some((kind.into(), "127.0.0.1".into()))),
        ..Config::default()
    }
    .parse(source)
}

#[test]
fn translation_changes_the_path_after_file_normalization() {
    let doc = parse_with_translation("[[./x::find]] file+sys:///tmp/y <https://somewhere>");
    let [bracket, plain, angle] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(bracket.raw, "./x::find");
    assert_eq!(bracket.search_option.as_deref(), Some("find"));
    assert!(bracket.explicit_type);
    assert_eq!(bracket.path, "127.0.0.1");
    assert_eq!(plain.kind, "file");
    assert_eq!(plain.application.as_deref(), Some("sys"));
    assert_eq!(plain.path, "127.0.0.1");
    assert_eq!(angle.raw, "https://somewhere");
    assert_eq!(angle.path, "127.0.0.1");
}

#[test]
fn radio_link_before_its_target_preserves_spelling_markup_and_span() {
    let doc = parse("Café\t\n  *au*  lait.\n* <<<café   *AU*>>>");
    let [object] = exactly(objects!(&doc, O::Link(_)));
    let O::Link(link) = &object.kind else {
        panic!()
    };
    assert_eq!(object.span, 0..15);
    assert_eq!(object.post_blank, 2);
    assert_eq!(link.format, LinkFormat::Plain);
    assert_eq!(link.kind, "radio");
    assert!(!link.explicit_type);
    assert_eq!(link.raw, "Café\t\n  *au*");
    assert_eq!(link.path, link.raw);
    assert_objects!(link.contents, [O::Text("Café\t\n  "), O::Bold(_)]);
    assert_eq!(link.contents[1].span, 9..13);
}

#[test]
fn radio_discovery_uses_parsed_targets_including_affiliated_captions() {
    let doc = parse(concat!(
        "aa bb cc dd ee ff gg hh ii jj kk\n\n",
        "#+caption[<<<aa>>>]: <<<bb>>>\n| <<<cc>>> |\n- <<<dd>>> :: <<<ee>>>\n\n",
        "~<<<ff>>>~ =<<<gg>>>=\n\n[[x][<<<hh>>>]] [cite:<<<ii>>> @x]\n\n",
        "#+begin_src org\n<<<kk>>>\n#+end_src\n#+caption: <<<jj>>>",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["aa", "bb", "cc", "dd", "ee", "x"]);
}

#[test]
fn radio_link_uses_the_longest_target_with_two_valid_boundaries() {
    let doc = parse(concat!(
        "<<<cat>>> <<<cat nap>>> <<<Σ>>>\n",
        "scat cats écat cat2 cat\u{301} 私CAT語 cat² cat napping cat\u{200b}nap ς",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["CAT", "cat", "cat", "cat\u{200b}nap", "ς"]);
}

#[test]
fn radio_links_take_precedence_over_markup_but_not_dollar_math() {
    let doc = parse("<<<x>>> <<<*x*>>> *x* <<<file:ab>>> file:ab <<<$x$>>> $x$");
    let [target_inner, outer, link_inner, file] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(target_inner.path, "x");
    assert_eq!(outer.path, "*x*");
    assert_objects!(outer.contents, [O::Bold(_)]);
    assert_eq!(link_inner.path, "x");
    assert_eq!(file.kind, "radio");
    assert_objects!(file.contents, [O::Text("file:ab")]);
    assert_eq!(objects!(&doc, O::LatexFragment("$x$")).len(), 2);
}

#[test]
fn radio_link_translation_keeps_the_original_contents() {
    let doc = parse_with_translation("<<<target>>> Target");
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert!(link.explicit_type);
    assert_eq!(link.path, "127.0.0.1");
    assert_eq!(link.raw, link.path);
    assert_objects!(link.contents, [O::Text("Target")]);
}

#[test]
fn only_ascii_spaces_in_a_radio_target_match_variable_whitespace() {
    let doc = parse(concat!(
        "<<<a \tb>>> a \tb a\tb a  \tb a b a\t \tb a\t\tb a\t b\n\n",
        "<<<a\tc>>> a c a\tc\n\n<<<d \t e>>> d \t e d\t e",
    ));
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(
        paths,
        ["a \tb", "a  \tb", "a\t \tb", "a\t\tb", "a\tc", "d \t e"]
    );
}

#[test]
fn emphasis_and_scripts_use_org_whitespace_and_alphanumerics() {
    let doc =
        parse("X\u{200b}~[[link]]~ y\u{2028}~[[other]]~ A\u{200b}^x B\u{2028}^y C_z\u{301} D^²");
    let [code] = exactly(objects!(&doc, O::Code(value) => *value));
    let [link] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(code, "[[link]]");
    assert_eq!(link.path, "other");
    let [sup] = exactly(objects!(&doc, O::Superscript(children) => children));
    let [sub] = exactly(objects!(&doc, O::Subscript(children) => children));
    assert_objects!(sup, [O::Text("y")]);
    assert_objects!(sub, [O::Text("z\u{301}")]);
}

#[test]
fn emphasis_requires_nonspace_inner_edges_and_a_valid_closer() {
    let doc = parse("*a*\u{200b} *\u{200b}q*\n\n*y*\u{2028}\n\n*\u{2028}ok*\n\n*no\u{200b}*");
    let [first, second] = exactly(objects!(&doc, O::Bold(children) => children));
    assert_objects!(first, [O::Text("a")]);
    assert_objects!(second, [O::Text("\u{2028}ok")]);
}

#[test]
fn a_backslash_starts_a_subscript_but_not_a_superscript() {
    let doc = parse(r"x_\alpha x^\beta x^+\gamma");
    let [paragraph] = exactly(elements!(&doc, E::Paragraph(children) => children));
    assert_objects!(
        paragraph,
        [
            O::Text("x"),
            O::Subscript(_),
            O::Text("x^"),
            O::Entity { name: "beta", .. },
            O::Text("x"),
            O::Superscript(_)
        ]
    );
    let [sub] = exactly(objects!(&doc, O::Subscript(children) => children));
    let [sup] = exactly(objects!(&doc, O::Superscript(children) => children));
    assert_objects!(sub, [O::Entity { name: "alpha", .. }]);
    assert_objects!(sup, [O::Text("+"), O::Entity { name: "gamma", .. }]);
}

#[test]
fn tex_boundaries_distinguish_letters_digits_and_punctuation() {
    let doc = parse(
        "x\\alpha٤ y\\betaⅱ z\\alpha\u{301} w\\Alpha²\n\na $x$\u{200b} b $y$\u{2028} c $z$\u{b}",
    );
    let names = objects!(&doc, O::Entity { name, .. } => *name);
    assert_eq!(names, ["alpha", "Alpha"]);
    let fragments = objects!(&doc, O::LatexFragment(value) => *value);
    assert_eq!(fragments, ["\\beta", "\\alpha", "$x$", "$z$"]);
}

#[test]
fn drawers_use_word_characters_but_citation_styles_use_alphanumerics() {
    let doc = parse(":50%$':\n[cite/f\u{301}:@k] [cite/x²:@k] [cite/x$:@k]\n:END:");
    let [name] = exactly(elements!(&doc, E::Drawer { name, .. } => *name));
    assert_eq!(name, "50%$'");
    let [style] = exactly(objects!(&doc, O::Citation { style, .. } => *style));
    assert_eq!(style, Some("f\u{301}"));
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

#[test]
fn a_radio_match_can_interrupt_an_opener_but_not_a_recognized_link() {
    let doc = parse(concat!(
        "<<<https>>> <<<cite>>> <<<fn>>> <<<foo>>>\n",
        "<https://a> [cite:@x] [fn:foo] [[fn:foo]] <file:foo> [cite/abc:@y]",
    ));
    let links = objects!(&doc, O::Link(link) => (link.kind.as_ref(), link.path.as_ref()));
    assert_eq!(
        links,
        [
            ("radio", "https"),
            ("radio", "cite"),
            ("radio", "fn"),
            ("radio", "foo"),
            ("fuzzy", "fn:foo"),
            ("file", "foo"),
            ("radio", "cite"),
        ]
    );
    assert!(objects!(&doc, O::Citation { .. } | O::FootnoteReference { .. }).is_empty());
}

#[test]
fn a_radio_match_in_the_application_can_interrupt_a_plain_file_link() {
    let doc = parse("<<<sys>>> file+sys:xx <file+sys:xx> [[file+sys:xx]]");
    let [radio, angle, bracket] = exactly(objects!(&doc, O::Link(link) => link));
    assert_eq!(radio.kind, "radio");
    assert_eq!(radio.path, "sys");
    assert_eq!(angle.format, LinkFormat::Angle);
    assert_eq!(bracket.format, LinkFormat::Bracket);
    assert_eq!(angle.application.as_deref(), Some("sys"));
    assert_eq!(bracket.application.as_deref(), Some("sys"));
}

#[test]
fn a_radio_match_interrupts_percent_cookie_and_diary_openers() {
    let doc = parse("<<<%>>> [%] <%%(foo)>");
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["%", "%", "%"]);
    assert!(objects!(&doc, O::StatisticsCookie(_) | O::Timestamp(_)).is_empty());
}

#[test]
fn the_radio_limit_allows_one_character_of_lookahead() {
    let doc = parse("<<<{{name>>> <<<12>>> <<<_>>>\n{{{name}}} [/12] [12%] \\_  ");
    let paths = objects!(&doc, O::Link(link) => link.path.as_ref());
    assert_eq!(paths, ["{{name", "12", "_"]);
    let [cookie] = exactly(objects!(&doc, O::StatisticsCookie(value) => *value));
    assert_eq!(cookie, "[12%]");
}

#[test]
fn repeated_emphasis_can_enclose_a_radio_link_with_its_own_emphasis() {
    let doc = parse("<<<*x*>>> **x**");
    let [(link, parent)] = exactly(nodes!(&doc,
        (Node::Object(Object { kind: O::Link(link), .. }), parent) => (link, parent)));
    assert!(matches!(
        parent,
        Node::Object(Object {
            kind: O::Bold(_),
            ..
        })
    ));
    assert_eq!(link.path, "*x*");
    assert_objects!(link.contents, [O::Bold(_)]);
}
