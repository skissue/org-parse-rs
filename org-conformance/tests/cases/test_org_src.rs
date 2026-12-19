// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-src/preserve-syntax-table
mod preserve_syntax_table {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn inline_xml_with_extra_angle_bracket() {
        let doc = parse("src_nxml{<root>></root>}");
        let [inline_src_block] = exactly(&doc.inline_src_blocks);
        assert_eq!(inline_src_block.language, "nxml");
        assert_eq!(inline_src_block.value, "<root>></root>");
    }
}
