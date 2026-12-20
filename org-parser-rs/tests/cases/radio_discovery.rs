// SPDX-License-Identifier: MIT

use crate::inline_task_config;
use crate::support::*;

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
