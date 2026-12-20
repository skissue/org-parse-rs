// SPDX-License-Identifier: MIT

use crate::support::*;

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
fn empty_script_contents_have_no_text_node() {
    let doc = parse("a_{}");
    let [contents] = exactly(objects!(&doc, O::Subscript(c) => c));
    assert!(contents.is_empty());
}

#[test]
fn unicode_combining_mark_prevents_an_entity_ending() {
    let doc = parse("\\alpha\u{897}");
    let [fragment] = exactly(objects!(&doc, O::LatexFragment(value) => *value));
    assert_eq!(fragment, "\\alpha");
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
