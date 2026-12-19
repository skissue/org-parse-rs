// SPDX-License-Identifier: GPL-3.0-or-later

// affiliated-keywords-parser
mod affiliated_keywords_parser {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn name_and_start_offsets() {
        let doc = parse("#+NAME: para\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(paragraph.span.start, 0);
        assert_eq!(affiliated_name(paragraph), Some("para"));
        assert_eq!(
            paragraph
                .affiliated
                .last()
                .map_or(paragraph.span.start, |a| a.span.end),
            13
        );
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_ascii_attributes() {
        let doc = parse("#+ATTR_ASCII: line1\n#+ATTR_ASCII: line2\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(attributes(paragraph, "ascii"), ["line1", "line2"]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn plain_caption() {
        let doc = parse("#+CAPTION: caption\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Text("caption")]);
        assert!(short.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn bold_caption() {
        let doc = parse("#+CAPTION: *caption*\nParagraph");
        let [contents] = exactly(objects!(&doc, O::Bold(contents) => contents));
        assert_objects!(contents, [O::Text("caption")]);
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Bold(_)]);
        assert!(short.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn short_caption() {
        let doc = parse("#+CAPTION[short]: long\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long, short)] = exactly(captions(paragraph));
        assert_objects!(long, [O::Text("long")]);
        assert_objects!(short, [O::Text("short")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn repeated_captions() {
        let doc = parse("#+CAPTION[s1]: l1\n#+CAPTION[s2]: l2\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long_1, short_1), (long_2, short_2)] = exactly(captions(paragraph));
        assert_objects!(long_1, [O::Text("l1")]);
        assert_objects!(short_1, [O::Text("s1")]);
        assert_objects!(long_2, [O::Text("l2")]);
        assert_objects!(short_2, [O::Text("s2")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn empty_caption_parts() {
        let doc = parse("#+CAPTION[s1]:\n#+CAPTION: l1\nParagraph");
        let [paragraph] = exactly(elements!(&doc, E::Paragraph(_)));
        let [(long_1, short_1), (long_2, short_2)] = exactly(captions(paragraph));
        assert!(long_1.is_empty());
        assert_objects!(short_1, [O::Text("s1")]);
        assert_objects!(long_2, [O::Text("l1")]);
        assert!(short_2.is_empty());
    }

    #[test]
    #[ignore = "parser pending"]
    fn keyword_stays_in_item() {
        let doc = parse("- item\n  #+name: name\nSome paragraph");
        let [parent] = exactly(
            nodes!(&doc, (Node::Element(Element { kind: E::Keyword { .. }, .. }), parent) => parent),
        );
        assert!(matches!(parent, Node::Item(_)));
        let [_, second] = exactly(elements!(&doc, E::Paragraph(_)));
        assert_eq!(affiliated_name(second), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn comment_does_not_take_name() {
        let doc = parse("#+name: foo\n# bar");
        let [comment] = exactly(elements!(&doc, E::Comment(_)));
        assert_eq!(affiliated_name(comment), None);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_before_headline() {
        let doc = parse("#+name: foo\n* Heading");
        assert_eq!(elements!(&doc, E::Keyword { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_before_clock() {
        let doc =
            parse("#+name: foo\nCLOCK: [2023-10-13 Fri 14:40]--[2023-10-13 Fri 14:51] =>  0:11");
        assert_eq!(elements!(&doc, E::Keyword { .. }).len(), 1);
    }

    #[test]
    #[ignore = "parser pending"]
    fn name_before_inline_task() {
        let doc = parse_with("#+name: foo\n**** Inlinetask", Setup::InlineTask4);
        assert_eq!(elements!(&doc, E::InlineTask { .. }).len(), 1);
        assert_eq!(elements!(&doc, E::Keyword { .. }).len(), 1);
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
        let [name] = exactly(objects!(&doc, O::Entity { name, .. } => *name));
        assert_eq!(name, "alpha");
    }
}

// secondary-string-parsing
mod secondary_string_parsing {
    use crate::support::*;

    #[test]
    #[ignore = "parser pending"]
    fn headline_title() {
        let doc = parse("* Headline");
        let [headline] = exactly(headlines(&doc));
        assert_objects!(headline.heading.title, [O::Text("Headline")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn description_tag() {
        let doc = parse("* Headline\n- tag :: item");
        let [item] = exactly(items(&doc));
        assert_objects!(item.tag, [O::Text("tag")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn inline_task_title() {
        let doc = parse("*************** Inlinetask");
        let [heading] = exactly(elements!(&doc, E::InlineTask { heading, .. } => heading));
        assert_objects!(heading.title, [O::Text("Inlinetask")]);
    }

    #[test]
    #[ignore = "parser pending"]
    fn custom_entity_in_caption() {
        let doc = parse_with(
            "\n#+CAPTION: \\foo\nText\n# Local Variables:\n# org-entities-user: ((\"foo\"))\n# End:",
            Setup::CaptionEntity,
        );
        let [name] = exactly(objects!(&doc, O::Entity { name, .. } => *name));
        assert_eq!(name, "foo");
    }
}
