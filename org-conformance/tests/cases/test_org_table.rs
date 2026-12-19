// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-table/org-at-TBLFM-p
mod org_at_tblfm_p {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn formula_attaches_to_table() {
        let doc = parse("\n| 1 |\n| 2 |\n#+TBLFM: $2=$1*2\n\n");
        assert!(elements!(&doc, E::Keyword { .. }).is_empty());
        let [(contents, formulas, table)] = exactly(
            nodes!(&doc, (Node::Element(node @ Element { kind: E::Table { contents, formulas }, .. }), _) => (contents, formulas.as_slice(), node)),
        );
        assert_eq!(rows(contents).len(), 2);
        assert_eq!(table.post_blank, 1);
        assert_eq!(formulas, ["$2=$1*2"]);
    }
}

// test-org-table/org-table-TBLFM-begin
mod org_table_tblfm_begin {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn formula_after_contents() {
        let doc = parse("\n| 1 |\n| 2 |\n#+TBLFM: $2=$1*2\n\n");
        let [(contents, formulas)] = exactly(
            elements!(&doc, E::Table { contents, formulas } => (contents, formulas.as_slice())),
        );
        assert_eq!(rows(contents).last().map(|r| r.span.end), Some(13));
        assert_eq!(formulas, ["$2=$1*2"]);
    }
}

// test-org-table/org-table-TBLFM-begin-for-multiple-TBLFM-lines
mod org_table_tblfm_begin_for_multiple_tblfm_lines {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn reverse_formula_order() {
        let doc = parse("\n| 1 |\n| 2 |\n#+TBLFM: $2=$1*1\n#+TBLFM: $2=$1*2\n\n");
        let [(contents, formulas)] = exactly(
            elements!(&doc, E::Table { contents, formulas } => (contents, formulas.as_slice())),
        );
        assert_eq!(rows(contents).last().map(|r| r.span.end), Some(13));
        assert_eq!(formulas, ["$2=$1*2", "$2=$1*1"]);
    }
}

// test-org-table/org-table-TBLFM-begin-for-pultiple-TBLFM-lines-blocks
mod org_table_tblfm_begin_for_pultiple_tblfm_lines_blocks {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn two_tables_with_formulas() {
        let doc = parse(
            "\n| 1 |\n| 2 |\n#+TBLFM: $2=$1*1\n#+TBLFM: $2=$1*2\n\n| 6 |\n| 7 |\n#+TBLFM: $2=$1*1\n#+TBLFM: $2=$1*2\n\n",
        );
        let [
            (first_contents, first_formulas),
            (second_contents, second_formulas),
        ] = exactly(
            elements!(&doc, E::Table { contents, formulas } => (contents, formulas.as_slice())),
        );
        assert_eq!(rows(first_contents).last().map(|r| r.span.end), Some(13));
        assert_eq!(first_formulas, ["$2=$1*2", "$2=$1*1"]);
        assert_eq!(rows(second_contents).last().map(|r| r.span.end), Some(60));
        assert_eq!(second_formulas, ["$2=$1*2", "$2=$1*1"]);
    }
}
