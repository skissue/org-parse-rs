// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-lint/orphaned-affiliated-keywords
mod orphaned_affiliated_keywords {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn standalone_name() {
        let doc = parse("#+name: foo");
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "NAME");
        assert_eq!(keyword.value, "foo");
    }
}

// test-org-lint/missing-language-in-src-block
mod missing_language_in_src_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn retains_body() {
        let doc = parse("\n#+begin_src\n...\n#+end_src");
        let [src_block] = exactly(&doc.src_blocks);
        assert_eq!(src_block.language.as_deref(), None);
        assert_eq!(src_block.value, "...\n");
    }
}

// test-org-lint/missing-backend-in-export-block
mod missing_backend_in_export_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn retains_body() {
        let doc = parse("\n#+begin_export\n...\n#+end_export");
        let [export_block] = exactly(&doc.export_blocks);
        assert_eq!(export_block.kind.as_deref(), None);
        assert_eq!(export_block.value, "...\n");
    }
}

// test-org-lint/invalid-babel-call-block
mod invalid_babel_call_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn empty_call() {
        let doc = parse("#+call:");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.call.as_deref(), None);
        assert_eq!(babel_call.value, "");
        assert!(doc.keywords.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bracketed_end_header() {
        let doc = parse("#+call: foo() [:exports code]");
        let [babel_call] = exactly(&doc.babel_calls);
        assert_eq!(babel_call.call.as_deref(), Some("foo"));
        assert_eq!(babel_call.end_header.as_deref(), Some("[:exports code]"));
        assert!(doc.keywords.is_empty());
    }
}

// test-org-lint/obsolete-properties-drawer
mod obsolete_properties_drawer {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn under_headline() {
        let doc = parse("\n* H\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("SOMETHING").map(String::as_str),
            Some("foo")
        );
        assert_eq!(doc.property_drawers.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_scheduling() {
        let doc = parse("\n* H\nSCHEDULED: <2012-03-29>\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(
            headline.properties.get("SOMETHING").map(String::as_str),
            Some("foo")
        );
        assert_eq!(headline.scheduled.as_deref(), Some("<2012-03-29>"));
        assert_eq!(doc.property_drawers.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn document_property() {
        let doc = parse(":PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [root] = exactly(&doc.roots);
        assert_eq!(
            root.properties.get("SOMETHING").map(String::as_str),
            Some("foo")
        );
        assert_eq!(doc.property_drawers.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_comment() {
        let doc = parse("# Comment\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [root] = exactly(&doc.roots);
        assert_eq!(
            root.properties.get("SOMETHING").map(String::as_str),
            Some("foo")
        );
        assert_eq!(doc.property_drawers.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_body() {
        let doc = parse("\n* H\nParagraph\n:PROPERTIES:\n:SOMETHING: foo\n:END:");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.drawer_name, "PROPERTIES");
        assert!(doc.property_drawers.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn malformed_property() {
        let doc = parse("\n* H\n:PROPERTIES:\nThis is not a node property\n:END:");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.drawer_name, "PROPERTIES");
        assert!(doc.property_drawers.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_preamble_text() {
        let doc = parse("Paragraph\n:PROPERTIES:\n:FOO: bar\n:END:");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.drawer_name, "PROPERTIES");
        assert!(doc.property_drawers.is_empty());
    }
}

// test-org-lint/misplaced-planning-info
mod misplaced_planning_info {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn at_document_start() {
        let doc = parse("SCHEDULED: <2012-03-29 thu.>");
        assert!(doc.planning_lines.is_empty());
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn after_text() {
        let doc = parse("\n* H\nText\nSCHEDULED: <2012-03-29 thu.>");
        assert!(doc.planning_lines.is_empty());
        let [timestamp] = exactly(&doc.timestamps);
        assert_eq!(timestamp.parent, Kind::Paragraph);
    }

    #[test]
    #[ignore = "parser pending"]
    fn immediately_after_heading() {
        let doc = parse("\n* H\nSCHEDULED: <2012-03-29 thu.>");
        let [planning] = exactly(&doc.planning_lines);
        assert_eq!(planning.scheduled.as_deref(), Some("<2012-03-29 thu.>"));
    }
}

// test-org-lint/incomplete-drawer
mod incomplete_drawer {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse(":DRAWER:");
        assert!(doc.drawers.is_empty());
        assert_eq!(doc.paragraphs.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn nested_opener_is_text() {
        let doc = parse(":DRAWER:\n:ODD:\n:END:");
        let [drawer] = exactly(&doc.drawers);
        assert_eq!(drawer.children, [Kind::Paragraph]);
        assert_eq!(drawer.drawer_name, "DRAWER");
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_drawer() {
        let doc = parse(":DRAWER:\n:END:");
        let [drawer] = exactly(&doc.drawers);
        assert!(drawer.children.is_empty());
        assert_eq!(drawer.drawer_name, "DRAWER");
    }
}

// test-org-lint/indented-diary-sexp
mod indented_diary_sexp {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn indented_is_paragraph() {
        let doc = parse("  %%(foo)");
        assert!(doc.diary_sexps.is_empty());
        assert_eq!(doc.paragraphs.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn at_column_zero() {
        let doc = parse("%%(foo)");
        assert_eq!(doc.diary_sexps.len(), 1);
    }
}

// test-org-lint/invalid-block
mod invalid_block {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn missing_end() {
        let doc = parse("#+begin_foo");
        assert_eq!(doc.paragraphs.len(), 1);
        assert!(doc.special_blocks.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("#+begin_foo\n#+end_foo");
        let [special_block] = exactly(&doc.special_blocks);
        assert_eq!(special_block.kind, "foo");
    }
}

// test-org-lint/invalid-keyword-syntax
mod invalid_keyword_syntax {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn missing_colon() {
        let doc = parse("#+keyword");
        assert!(doc.keywords.is_empty());
        assert_eq!(doc.paragraphs.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_value() {
        let doc = parse("#+keyword:");
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.key, "KEYWORD");
        assert_eq!(keyword.value, "");
    }
}

// test-org/spurious-colons
mod spurious_colons {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_tags() {
        let doc = parse("* H :tag:tag2:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag", "tag2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_middle_tag() {
        let doc = parse("* H :tag::tag2:");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag", "", "tag2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_last_tag() {
        let doc = parse("* H :tag::");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.tags, ["tag", ""]);
    }
}

// test-org-lint/incomplete-citation
mod incomplete_citation {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn no_key() {
        let doc = parse("[cite:foo]");
        assert!(doc.citations.is_empty());
        assert!(doc.citation_references.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn no_closing_bracket() {
        let doc = parse("[cite:@foo");
        assert!(doc.citations.is_empty());
        assert!(doc.citation_references.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn complete() {
        let doc = parse("[cite:@foo]");
        assert_eq!(doc.citations.len(), 1);
        let [citation_reference] = exactly(&doc.citation_references);
        assert_eq!(citation_reference.key, "foo");
    }
}
