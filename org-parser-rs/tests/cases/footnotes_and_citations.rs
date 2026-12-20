// SPDX-License-Identifier: MIT

use crate::support::*;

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
fn drawers_use_word_characters_but_citation_styles_use_alphanumerics() {
    let doc = parse(":50%$':\n[cite/f\u{301}:@k] [cite/x²:@k] [cite/x$:@k]\n:END:");
    let [name] = exactly(elements!(&doc, E::Drawer { name, .. } => *name));
    assert_eq!(name, "50%$'");
    let [style] = exactly(objects!(&doc, O::Citation { style, .. } => *style));
    assert_eq!(style, Some("f\u{301}"));
}
