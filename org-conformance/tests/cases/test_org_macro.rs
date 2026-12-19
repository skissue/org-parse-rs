// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-macro/extract-arguments
mod extract_arguments {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn single() {
        let doc = parse("{{{m(a)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn two() {
        let doc = parse("{{{m(a,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a", "b"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_middle_argument() {
        let doc = parse("{{{m(a,,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a", "", "b"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_comma() {
        let doc = parse(r"{{{m(a\,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a,b"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn escaped_backslash() {
        let doc = parse(r"{{{m(a\\,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, [r"a\", "b"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn three_backslashes_before_comma() {
        let doc = parse(r"{{{m(a\\\,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, [r"a\,b"]);
    }
}
