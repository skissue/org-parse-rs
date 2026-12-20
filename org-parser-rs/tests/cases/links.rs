// SPDX-License-Identifier: MIT

use crate::parse_with_translation;
use crate::support::*;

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
