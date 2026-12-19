// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-src/preserve-syntax-table
mod preserve_syntax_table {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn inline_xml_with_extra_angle_bracket() {
        let doc = parse("src_nxml{<root>></root>}");
        let [(language, value)] = exactly(
            objects!(&doc, O::InlineSrcBlock { language, value, .. } => (*language, *value)),
        );
        assert_eq!(language, "nxml");
        assert_eq!(value, "<root>></root>");
    }
}
