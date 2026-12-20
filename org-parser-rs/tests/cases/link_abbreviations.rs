// SPDX-License-Identifier: MIT

use crate::support::*;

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
