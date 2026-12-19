// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-lint/orphaned-affiliated-keywords
mod orphaned_affiliated_keywords {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn standalone_name() {
        let doc = parse("#+name: foo");
        let [(key, value)] =
            exactly(elements!(&doc, E::Keyword { key, value } => (key.as_str(), *value)));
        assert_eq!(key, "NAME");
        assert_eq!(value, "foo");
    }
}

// test-org-lint/missing-language-in-src-block
mod missing_language_in_src_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn retains_body() {
        let doc = parse("\n#+begin_src\n...\n#+end_src");
        let [(language, value)] = exactly(
            elements!(&doc, E::SrcBlock { language, value, .. } => (*language, value.as_ref())),
        );
        assert_eq!(language, None);
        assert_eq!(value, "...\n");
    }
}

// test-org-lint/missing-backend-in-export-block
mod missing_backend_in_export_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn retains_body() {
        let doc = parse("\n#+begin_export\n...\n#+end_export");
        let [(backend, value)] = exactly(
            elements!(&doc, E::ExportBlock { backend, value } => (backend.as_deref(), value.as_ref())),
        );
        assert_eq!(backend, None);
        assert_eq!(value, "...\n");
    }
}

// test-org-lint/invalid-babel-call-block
mod invalid_babel_call_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_call() {
        let doc = parse("#+call:");
        let [(call, value)] =
            exactly(elements!(&doc, E::BabelCall { value, call } => (call, *value)));
        assert_eq!(call.as_ref().map(|c| c.name), None);
        assert_eq!(value, "");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bracketed_end_header() {
        let doc = parse("#+call: foo() [:exports code]");
        let [call] = exactly(elements!(&doc, E::BabelCall { call, .. } => call));
        assert_eq!(call.as_ref().map(|c| c.name), Some("foo"));
        assert_eq!(
            call.as_ref().and_then(|c| c.end_header),
            Some("[:exports code]")
        );
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
    }
}

// test-org-lint/obsolete-properties-drawer
mod obsolete_properties_drawer {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_headline() {
        let doc = parse("\n* H\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "SOMETHING"),
            Some("foo")
        );
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_scheduling() {
        let doc = parse("\n* H\nSCHEDULED: <2012-03-29>\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(
            property(section_elements(headline.section.as_ref()), "SOMETHING"),
            Some("foo")
        );
        assert_eq!(
            first_planning(section_elements(headline.section.as_ref()))
                .and_then(|p| p.scheduled.as_ref())
                .map(|t| t.raw),
            Some("<2012-03-29>")
        );
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_property() {
        let doc = parse(":PROPERTIES:\n:SOMETHING: foo\n:END:");
        assert_eq!(
            property(section_elements(doc.preamble.as_ref()), "SOMETHING"),
            Some("foo")
        );
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_comment() {
        let doc = parse("# Comment\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        assert_eq!(
            property(section_elements(doc.preamble.as_ref()), "SOMETHING"),
            Some("foo")
        );
        assert_eq!(elements!(&doc, E::PropertyDrawer(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_body() {
        let doc = parse("\n* H\nParagraph\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [name] = exactly(elements!(&doc, E::Drawer { name, .. } => *name));
        assert_eq!(name, "PROPERTIES");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn malformed_property() {
        let doc = parse("\n* H\n:PROPERTIES:\nThis is not a node property\n:END:");
        let [name] = exactly(elements!(&doc, E::Drawer { name, .. } => *name));
        assert_eq!(name, "PROPERTIES");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_preamble_text() {
        let doc = parse("Paragraph\n:PROPERTIES:\n:FOO: bar\n:END:");
        let [name] = exactly(elements!(&doc, E::Drawer { name, .. } => *name));
        assert_eq!(name, "PROPERTIES");
        assert!(elements!(&doc, E::PropertyDrawer(_)).is_empty());
    }
}

// test-org-lint/misplaced-planning-info
mod misplaced_planning_info {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse("SCHEDULED: <2012-03-29 thu.>");
        assert!(elements!(&doc, E::Planning(_)).is_empty());
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Timestamp(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_text() {
        let doc = parse("\n* H\nText\nSCHEDULED: <2012-03-29 thu.>");
        assert!(elements!(&doc, E::Planning(_)).is_empty());
        let [parent] = exactly(
            nodes!(&doc, (Node::Object(Object { kind: O::Timestamp(_), .. }), parent) => parent),
        );
        assert!(matches!(
            parent,
            Node::Element(Element {
                kind: E::Paragraph(_),
                ..
            })
        ));
    }

    #[test]
    #[ignore = "parser pending"]
    fn immediately_after_heading() {
        let doc = parse("\n* H\nSCHEDULED: <2012-03-29 thu.>");
        let [planning] = exactly(elements!(&doc, E::Planning(planning) => planning));
        assert_eq!(
            planning.scheduled.as_ref().map(|t| t.raw),
            Some("<2012-03-29 thu.>")
        );
    }
}

// test-org-lint/incomplete-drawer
mod incomplete_drawer {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse(":DRAWER:");
        assert!(elements!(&doc, E::Drawer { .. }).is_empty());
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_opener_is_text() {
        let doc = parse(":DRAWER:\n:ODD:\n:END:");
        let [(body, name)] = exactly(elements!(&doc, E::Drawer { name, body } => (body, *name)));
        assert_elements!(body.elements, [E::Paragraph(_)]);
        assert_eq!(name, "DRAWER");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_drawer() {
        let doc = parse(":DRAWER:\n:END:");
        let [(body, name)] = exactly(elements!(&doc, E::Drawer { name, body } => (body, *name)));
        assert!(body.elements.is_empty());
        assert_eq!(name, "DRAWER");
    }
}

// test-org-lint/indented-diary-sexp
mod indented_diary_sexp {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn indented_is_paragraph() {
        let doc = parse("  %%(foo)");
        assert!(elements!(&doc, E::DiarySexp(_)).is_empty());
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_column_zero() {
        let doc = parse("%%(foo)");
        assert_eq!(elements!(&doc, E::DiarySexp(_)).len(), 1);
    }
}

// test-org-lint/invalid-block
mod invalid_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+begin_foo");
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
        assert!(elements!(&doc, E::SpecialBlock { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+begin_foo\n#+end_foo");
        let [name] = exactly(elements!(&doc, E::SpecialBlock { name, .. } => *name));
        assert_eq!(name, "foo");
    }
}

// test-org-lint/invalid-keyword-syntax
mod invalid_keyword_syntax {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn missing_colon() {
        let doc = parse("#+keyword");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
        assert_eq!(elements!(&doc, E::Paragraph(_)).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_value() {
        let doc = parse("#+keyword:");
        let [(key, value)] =
            exactly(elements!(&doc, E::Keyword { key, value } => (key.as_str(), *value)));
        assert_eq!(key, "KEYWORD");
        assert_eq!(value, "");
    }
}

// test-org/spurious-colons
mod spurious_colons {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_tags() {
        let doc = parse("* H :tag:tag2:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag", "tag2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_middle_tag() {
        let doc = parse("* H :tag::tag2:");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag", "", "tag2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_last_tag() {
        let doc = parse("* H :tag::");
        let [headline] = exactly(headlines(&doc));
        assert_eq!(headline.heading.tags, ["tag", ""]);
    }
}

// test-org-lint/incomplete-citation
mod incomplete_citation {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn no_key() {
        let doc = parse("[cite:foo]");
        assert!(objects!(&doc, O::Citation { .. }).is_empty());
        assert!(objects!(&doc, O::CitationReference { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_closing_bracket() {
        let doc = parse("[cite:@foo");
        assert!(objects!(&doc, O::Citation { .. }).is_empty());
        assert!(objects!(&doc, O::CitationReference { .. }).is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("[cite:@foo]");
        assert_eq!(objects!(&doc, O::Citation { .. }).len(), 1);
        let [key] = exactly(objects!(&doc, O::CitationReference { key, .. } => *key));
        assert_eq!(key, "foo");
    }
}
