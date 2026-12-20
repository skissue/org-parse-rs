// SPDX-License-Identifier: MIT

use crate::inline_task_config;
use crate::support::*;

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
fn babel_requires_an_org_word_boundary() {
    let doc = parse("a%src_C{x} a\u{301}call_test() _src_C{yes} .call_f()");
    let [value] = exactly(objects!(&doc, O::InlineSrcBlock { value, .. } => *value));
    let [call] = exactly(objects!(&doc, O::InlineBabelCall(call) => call));
    assert_eq!(value, "yes");
    assert_eq!(call.name, "f");
}
