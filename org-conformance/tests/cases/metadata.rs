// SPDX-License-Identifier: GPL-3.0-or-later

// affiliated-keywords-parser
mod affiliated_keywords_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn name_and_start_offsets() {
        let doc = parse("#+NAME: para\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.begin, 0);
        assert_eq!(paragraph.name.as_deref(), Some("para"));
        assert_eq!(paragraph.post_affiliated, 13);
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_ascii_attributes() {
        let doc = parse("#+ATTR_ASCII: line1\n#+ATTR_ASCII: line2\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(paragraph.attr_ascii, ["line1", "line2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn plain_caption() {
        let doc = parse("#+CAPTION: caption\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(vec![Inline::Text("caption".into())], vec![])]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_caption() {
        let doc = parse("#+CAPTION: *caption*\nParagraph");
        let [bold] = exactly(&doc.bold_spans);
        assert_eq!(bold.contents, [Inline::Text("caption".into())]);
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(vec![Inline::Object(Kind::Bold)], vec![])]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn short_caption() {
        let doc = parse("#+CAPTION[short]: long\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [(
                vec![Inline::Text("long".into())],
                vec![Inline::Text("short".into())]
            )]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_captions() {
        let doc = parse("#+CAPTION[s1]: l1\n#+CAPTION[s2]: l2\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [
                (
                    vec![Inline::Text("l1".into())],
                    vec![Inline::Text("s1".into())]
                ),
                (
                    vec![Inline::Text("l2".into())],
                    vec![Inline::Text("s2".into())]
                )
            ]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_caption_parts() {
        let doc = parse("#+CAPTION[s1]:\n#+CAPTION: l1\nParagraph");
        let [paragraph] = exactly(&doc.paragraphs);
        assert_eq!(
            paragraph.captions,
            [
                (vec![], vec![Inline::Text("s1".into())]),
                (vec![Inline::Text("l1".into())], vec![])
            ]
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn keyword_stays_in_item() {
        let doc = parse("- item\n  #+name: name\nSome paragraph");
        let [keyword] = exactly(&doc.keywords);
        assert_eq!(keyword.parent, Kind::Item);
        let [_, second] = exactly(&doc.paragraphs);
        assert_eq!(second.name.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_does_not_take_name() {
        let doc = parse("#+name: foo\n# bar");
        let [comment] = exactly(&doc.comments);
        assert_eq!(comment.name.as_deref(), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_before_headline() {
        let doc = parse("#+name: foo\n* Heading");
        assert_eq!(doc.keywords.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_before_clock() {
        let doc =
            parse("#+name: foo\nCLOCK: [2023-10-13 Fri 14:40]--[2023-10-13 Fri 14:51] =>  0:11");
        assert_eq!(doc.keywords.len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_before_inline_task() {
        let doc = parse_with("#+name: foo\n**** Inlinetask", Setup::InlineTask4);
        assert_eq!(doc.inline_tasks.len(), 1);
        assert_eq!(doc.keywords.len(), 1);
    }
}

// granularity
mod granularity {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn entity_in_full_parse() {
        let doc = parse(
            "* Head 1\n** Head 2\n#+BEGIN_CENTER\nCentered paragraph.\n#+END_CENTER\nParagraph \\alpha.",
        );
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.name, "alpha");
    }
}

// secondary-string-parsing
mod secondary_string_parsing {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn headline_title() {
        let doc = parse("* Headline");
        let [headline] = exactly(&doc.headlines);
        assert_eq!(headline.title, [Inline::Text("Headline".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn description_tag() {
        let doc = parse("* Headline\n- tag :: item");
        let [item] = exactly(&doc.items);
        assert_eq!(item.tag, [Inline::Text("tag".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task_title() {
        let doc = parse("*************** Inlinetask");
        let [inline_task] = exactly(&doc.inline_tasks);
        assert_eq!(inline_task.title, [Inline::Text("Inlinetask".into())]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_entity_in_caption() {
        let doc = parse_with(
            "\n#+CAPTION: \\foo\nText\n# Local Variables:\n# org-entities-user: ((\"foo\"))\n# End:",
            Setup::CaptionEntity,
        );
        let [entity] = exactly(&doc.entities);
        assert_eq!(entity.name, "foo");
    }
}
