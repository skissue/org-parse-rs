// SPDX-License-Identifier: GPL-3.0-or-later

// test-org-macro/extract-arguments
mod extract_arguments {
    use crate::support::*;

    #[test]
    fn single() {
        let doc = parse("{{{m(a)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a"]);
    }

    #[test]
    fn two() {
        let doc = parse("{{{m(a,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a", "b"]);
    }

    #[test]
    fn empty_middle_argument() {
        let doc = parse("{{{m(a,,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a", "", "b"]);
    }

    #[test]
    fn escaped_comma() {
        let doc = parse(r"{{{m(a\,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, ["a,b"]);
    }

    #[test]
    fn escaped_backslash() {
        let doc = parse(r"{{{m(a\\,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, [r"a\", "b"]);
    }

    #[test]
    fn three_backslashes_before_comma() {
        let doc = parse(r"{{{m(a\\\,b)}}}");
        let [args] = exactly(objects!(&doc, O::Macro { args, .. } => args.as_slice()));
        assert_eq!(args, [r"a\,b"]);
    }
}
