// SPDX-License-Identifier: MIT

use crate::support::*;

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
