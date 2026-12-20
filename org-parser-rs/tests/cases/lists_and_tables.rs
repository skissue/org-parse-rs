// SPDX-License-Identifier: MIT

use crate::inline_task_config;
use crate::support::*;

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
