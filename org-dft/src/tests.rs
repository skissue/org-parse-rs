use super::*;
use org_parser_rs::parse;
use serde_json::json;

// Independent of Emacs at test time. The title is shared, the root is not
// first, and the positions after é count characters rather than bytes.
const INPUT: &str = "* /é/\n";

fn reference() -> Value {
    json!({"root": 2, "shared": [[{"ref": 3}]], "nodes": [
        {"id": 0, "kind": "plain-text", "text": "é", "children": [],
         "props": [[":parent", {"ref": 3}]]},
        {"id": 1, "kind": "headline", "children": [], "props": [
            [":begin", 1], [":end", 7], [":post-affiliated", 1], [":pre-blank", 0],
            [":post-blank", 0], [":contents-begin", null], [":contents-end", null],
            [":title", {"shared": 0}], [":raw-value", "/é/"], [":true-level", 1], [":level", 1],
            [":priority", null], [":tags", null], [":todo-keyword", null], [":todo-type", null],
            [":archivedp", null], [":commentedp", null], [":footnote-section-p", null]]},
        {"id": 2, "kind": "org-data", "children": [1], "props": [
            [":begin", 1], [":end", 7], [":contents-begin", 1], [":contents-end", 7],
            [":post-affiliated", 1], [":pre-blank", 0], [":post-blank", 0],
            [":buffer", {"opaque": "buffer"}], [":path", null], [":CATEGORY", null]]},
        {"id": 3, "kind": "italic", "children": [0], "props": [
            [":begin", 3], [":end", 6], [":contents-begin", 4], [":contents-end", 5],
            [":post-affiliated", null], [":post-blank", 0]]}
    ]})
}

fn prop<'a>(node: &'a mut Value, name: &str) -> &'a mut Value {
    let pair = node["props"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|pair| pair[0] == name)
        .unwrap();
    &mut pair[1]
}

#[test]
fn follows_references_and_compares_byte_ranges() {
    let mut doc = parse(INPUT);
    let mut tree = reference();
    compare::compare(&doc, &tree).unwrap();
    *prop(&mut tree["nodes"][1], ":title") = json!([{"ref": 3}]);
    compare::compare(&doc, &tree).unwrap();
    doc.headings[0].heading.title[0].span.end -= 1;
    assert!(
        matches!(compare::compare(&doc, &tree), Err(Failure::Mismatch(s)) if s.contains(":title[0]") && s.contains(":end"))
    );
}

#[test]
fn title_is_not_an_ordinary_child() {
    let mut tree = reference();
    *prop(&mut tree["nodes"][1], ":title") = Value::Null;
    tree["nodes"][1]["children"] = json!([3]);
    assert!(matches!(
        compare::compare(&parse(INPUT), &tree),
        Err(Failure::Mismatch(_))
    ));
}

#[test]
fn affiliation_order_matters_even_with_identical_values_and_ranges() {
    let tree = json!({"root": 0, "shared": [], "nodes": [
        {"id": 0, "kind": "org-data", "children": [1], "props": [
            [":begin", 1], [":end", 39], [":contents-begin", 1], [":contents-end", 39],
            [":post-affiliated", 1], [":pre-blank", 0], [":post-blank", 0],
            [":path", null], [":CATEGORY", null]]},
        {"id": 1, "kind": "section", "children": [2], "props": [
            [":begin", 1], [":end", 39], [":contents-begin", 1], [":contents-end", 39],
            [":post-affiliated", 1], [":post-blank", 0]]},
        {"id": 2, "kind": "paragraph", "children": [3], "props": [
            [":begin", 1], [":end", 39], [":contents-begin", 38], [":contents-end", 39],
            [":post-affiliated", 38], [":post-blank", 0],
            [":name", "n"], [":header", ["h"]], [":attr_html", ["x"]]]},
        {"id": 3, "kind": "plain-text", "text": "P", "children": [], "props": []}
    ]});
    let ordered = parse("#+NAME: n\n#+HEADER: h\n#+ATTR_HTML: x\nP");
    compare::compare(&ordered, &tree).unwrap();
    let swapped = parse("#+HEADER: h\n#+NAME: n\n#+ATTR_HTML: x\nP");
    assert!(
        matches!(compare::compare(&swapped, &tree), Err(Failure::Mismatch(s)) if s.contains("affiliated"))
    );
}

#[test]
fn empty_title_run_is_distinct_from_no_title() {
    let mut doc = parse("* :x:\n");
    let mut tree = reference();
    tree["nodes"].as_array_mut().unwrap().pop();
    tree["nodes"][0] = json!({"id":0, "kind":"plain-text", "text":"", "children":[], "props":[]});
    tree["shared"][0] = json!([{"ref":0}]);
    let heading = &mut tree["nodes"][1];
    *prop(heading, ":raw-value") = json!("");
    *prop(heading, ":tags") = json!(["x"]);
    compare::compare(&doc, &tree).unwrap();
    doc.headings[0].heading.title.clear();
    assert!(
        matches!(compare::compare(&doc, &tree), Err(Failure::Mismatch(s)) if s.contains(":title"))
    );
}

#[test]
fn symbol_is_not_a_string() {
    let mut tree = reference();
    let mut doc = parse(INPUT);
    doc.headings[0].heading.todo = Some(org_parser_rs::Todo {
        keyword: "TODO",
        done: false,
    });
    let h = &mut tree["nodes"][1];
    *prop(h, ":todo-keyword") = json!("TODO");
    *prop(h, ":todo-type") = json!({"sym":"todo"});
    compare::compare(&doc, &tree).unwrap();
    *prop(&mut tree["nodes"][1], ":todo-type") = json!("todo");
    assert!(
        matches!(compare::compare(&doc, &tree), Err(Failure::Mismatch(s)) if s.contains(":todo-type"))
    );
}

#[test]
fn missing_and_duplicate_properties_cannot_pass() {
    let doc = parse(INPUT);
    let mut tree = reference();
    tree["nodes"][1]["props"]
        .as_array_mut()
        .unwrap()
        .push(json!([":level", 2]));
    assert!(matches!(
        compare::compare(&doc, &tree),
        Err(Failure::Incomplete(_))
    ));
    let mut tree = reference();
    tree["nodes"][1]["props"]
        .as_array_mut()
        .unwrap()
        .retain(|p| p[0] != ":tags");
    assert!(
        matches!(compare::compare(&doc, &tree), Err(Failure::Invalid(s)) if s.contains(":tags"))
    );
}

#[test]
fn planning_requires_all_three_properties_even_when_nil() {
    let doc = parse("* /é/\nSCHEDULED:\n");
    let mut tree = reference();
    let nodes = tree["nodes"].as_array_mut().unwrap();
    for node in &mut nodes[1..=2] {
        *prop(node, ":end") = json!(18);
        *prop(node, ":contents-end") = json!(18);
    }
    let h = &mut nodes[1];
    *prop(h, ":contents-begin") = json!(7);
    h["children"] = json!([4]);
    h["props"]
        .as_array_mut()
        .unwrap()
        .push(json!([":scheduled", null]));
    nodes.push(
        json!({"id": 4, "kind": "section", "children": [5], "props": [
        [":begin", 7], [":end", 18], [":contents-begin", 7], [":contents-end", 18],
        [":post-affiliated", 7], [":post-blank", 0]]}),
    );
    nodes.push(
        json!({"id": 5, "kind": "planning", "children": [], "props": [
        [":begin", 7], [":end", 18], [":contents-begin", null], [":contents-end", null],
        [":post-affiliated", 7], [":post-blank", 0],
        [":closed", null], [":deadline", null], [":scheduled", null]]}),
    );
    compare::compare(&doc, &tree).unwrap();
    for name in [":closed", ":deadline", ":scheduled"] {
        let mut missing = tree.clone();
        missing["nodes"][5]["props"]
            .as_array_mut()
            .unwrap()
            .retain(|p| p[0] != name);
        assert!(
            matches!(compare::compare(&doc, &missing), Err(Failure::Invalid(s)) if s.contains(name))
        );
    }
}

#[test]
fn unknown_fields_cannot_pass_or_hide_known_differences() {
    let mut tree = reference();
    tree["nodes"][2]["props"]
        .as_array_mut()
        .unwrap()
        .push(json!([":new", {"opaque":"frame"}]));
    assert!(
        matches!(compare::compare(&parse(INPUT), &tree), Err(Failure::Incomplete(s)) if s.contains(":new"))
    );
    tree["nodes"][0]["text"] = json!("e");
    assert!(matches!(
        compare::compare(&parse(INPUT), &tree),
        Err(Failure::Mismatch(_))
    ));
}

#[test]
fn bad_references_are_not_parser_differences() {
    let mut tree = reference();
    tree["shared"][0][0] = json!({"ref": 10});
    assert!(matches!(
        compare::compare(&parse(INPUT), &tree),
        Err(Failure::Invalid(_))
    ));

    let mut doc = parse(INPUT);
    doc.headings[0].heading.title.clear();
    *prop(&mut tree["nodes"][1], ":title") = json!({"ref": 3});
    assert!(matches!(
        compare::compare(&doc, &tree),
        Err(Failure::Mismatch(_))
    ));
    *prop(&mut tree["nodes"][1], ":title") = json!({"ref": 999});
    assert!(
        matches!(compare::compare(&doc, &tree), Err(Failure::Invalid(s)) if s.contains(":title") && s.contains("999"))
    );
}

#[test]
fn reports_both_full_trees_only_for_a_difference() {
    let mut out = Vec::new();
    assert!(
        !check(
            &mut out,
            "bad",
            INPUT,
            &json!({"error": {"message":"oops"}})
        )
        .unwrap()
    );
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "reference error\tbad: {\"message\":\"oops\"}\n"
    );

    let mut out = Vec::new();
    let tree = reference();
    assert!(!check(&mut out, "other", "* /x/\n", &json!({"ok":tree})).unwrap());
    let report = String::from_utf8(out).unwrap();
    assert!(report.starts_with("mismatch\tother:"));
    assert!(report.ends_with(&format!(
        "Emacs:\n{tree:#}\nRust:\n{:#?}\n",
        parse("* /x/\n")
    )));
}
