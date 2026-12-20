// SPDX-License-Identifier: MIT

use crate::parse_with_translation;
use crate::support::*;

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
