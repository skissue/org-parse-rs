// SPDX-License-Identifier: MIT

//! Full-document regressions outside the translated upstream inventory.

use org_parser_rs::{ElementKind, ObjectKind, parse};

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
    assert_eq!(p.len(), 2);
    assert!(matches!(p[0].kind, ObjectKind::Text("$α$+1 $α")));
    assert!(matches!(p[1].kind, ObjectKind::LatexFragment("$$β$$")));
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
