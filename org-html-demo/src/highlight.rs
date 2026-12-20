use org_parser_rs::{
    AffiliatedKind, Document, Element, ElementKind as E, Headline, Object, ObjectKind as O,
    RowKind, Table,
};

type Mark = (usize, usize, &'static str);

pub fn highlights(doc: &Document<'_>) -> Vec<Mark> {
    // Org spans use UTF-8 bytes. CodeMirror counts UTF-16 code units.
    let mut offsets = vec![0; doc.source.len() + 1];
    let mut pos = 0;
    for (byte, ch) in doc.source.char_indices() {
        pos += ch.len_utf16();
        offsets[byte + ch.len_utf8()] = pos;
    }
    let mut editor = Editor {
        source: doc.source,
        offsets,
        marks: Vec::new(),
    };
    if let Some(section) = &doc.preamble {
        editor.elements(&section.elements);
    }
    editor.headlines(&doc.headings);
    editor.marks
}

struct Editor<'s> {
    source: &'s str,
    offsets: Vec<usize>,
    marks: Vec<Mark>,
}

impl Editor<'_> {
    fn mark(&mut self, text: &str, kind: &'static str) {
        if !text.is_empty() {
            let span = self.source.substr_range(text).unwrap();
            self.marks
                .push((self.offsets[span.start], self.offsets[span.end], kind));
        }
    }

    fn headlines(&mut self, nodes: &[Headline<'_>]) {
        for node in nodes {
            let heading = &node.heading;
            let line = self.source[node.span.clone()].lines().next().unwrap();
            self.mark(
                line,
                if heading.level.get() == 1 {
                    "heading"
                } else {
                    "subheading"
                },
            );
            if let Some(todo) = heading.todo {
                self.mark(todo.keyword, if todo.done { "done" } else { "todo" });
            }
            for tag in &heading.tags {
                self.mark(tag, "tag");
            }
            self.objects(&heading.title);
            if let Some(section) = &node.section {
                self.elements(&section.elements);
            }
            self.headlines(&node.children);
        }
    }

    fn elements(&mut self, elements: &[Element<'_>]) {
        for element in elements {
            let mut start = element.span.start;
            for keyword in &element.affiliated {
                self.mark(self.source[keyword.span.clone()].trim_end(), "meta");
                if let AffiliatedKind::Caption { long, short } = &keyword.kind {
                    self.objects(short);
                    self.objects(long);
                }
                start = keyword.span.end;
            }
            let text = self.source[start..element.span.end].trim_end();
            match &element.kind {
                E::Paragraph(objects) => self.objects(objects),
                E::Comment(_) | E::CommentBlock(_) => self.mark(text, "comment"),
                E::Keyword { .. }
                | E::PropertyDrawer(_)
                | E::Planning(_)
                | E::Clock { .. }
                | E::HorizontalRule
                | E::BabelCall { .. } => self.mark(text, "meta"),
                E::FixedWidth(_) | E::LatexEnvironment(_) => self.mark(text, "code"),
                E::SrcBlock { .. } | E::ExampleBlock { .. } | E::ExportBlock { .. } => {
                    self.block(text, true);
                }
                E::VerseBlock(objects) => {
                    self.block(text, false);
                    self.objects(objects);
                }
                E::CenterBlock(body)
                | E::QuoteBlock(body)
                | E::SpecialBlock { body, .. }
                | E::DynamicBlock { body, .. }
                | E::Drawer { body, .. } => {
                    self.block(text, false);
                    self.elements(&body.elements);
                }
                E::PlainList { items, .. } => {
                    for item in items {
                        self.mark(item.bullet.trim_end(), "bullet");
                        self.objects(&item.tag);
                        self.elements(&item.body.elements);
                    }
                }
                E::Table {
                    contents: Table::Org(rows),
                    ..
                } => {
                    for row in rows {
                        self.mark(self.source[row.span.clone()].trim_end(), "table");
                        if let RowKind::Standard(cells) = &row.kind {
                            for cell in cells {
                                self.objects(&cell.contents);
                            }
                        }
                    }
                }
                E::FootnoteDefinition { body, .. } => self.elements(&body.elements),
                _ => {}
            }
        }
    }

    fn block(&mut self, text: &str, literal: bool) {
        let (open, rest) = text.split_once('\n').unwrap();
        let (body, close) = rest.rsplit_once('\n').unwrap_or(("", rest));
        self.mark(open, "meta");
        if literal {
            self.mark(body, "code");
        }
        self.mark(close, "meta");
    }

    fn objects(&mut self, objects: &[Object<'_>]) {
        for object in objects {
            let (kind, children): (_, &[Object<'_>]) = match &object.kind {
                O::Text(_) => continue,
                O::Bold(body) => ("bold", body),
                O::Italic(body) => ("italic", body),
                O::StrikeThrough(body) => ("strike", body),
                O::Underline(body) => ("underline", body),
                O::Subscript(body) | O::Superscript(body) => ("script", body),
                O::Link(link) => ("link", &link.contents),
                O::RadioTarget { contents, .. } | O::Citation { contents, .. } => {
                    ("link", contents)
                }
                O::FootnoteReference { definition, .. } => {
                    ("link", definition.as_deref().unwrap_or_default())
                }
                O::Code(_) | O::Verbatim(_) | O::InlineSrcBlock { .. } | O::LatexFragment(_) => {
                    ("code", &[])
                }
                _ => ("meta", &[]),
            };
            self.mark(
                &self.source[object.span.start..object.span.end - object.post_blank],
                kind,
            );
            self.objects(children);
        }
    }
}

#[test]
fn nested_marks_use_utf16_and_exclude_trailing_spaces() {
    let doc = org_parser_rs::parse("🌠 é *hi /中/*  ~x~\n");
    assert_eq!(
        highlights(&doc),
        [(5, 13, "bold"), (9, 12, "italic"), (15, 18, "code")]
    );
}

#[test]
fn marks_the_outline_and_list_but_keeps_source_contents_literal() {
    let doc = org_parser_rs::parse(
        "* Notes\n** TODO Next\n- One\n  - [[https://example.org][*two*]]\n\n\
         #+name: sample\n#+begin_src text\n*not bold*\n#+end_src\n\n",
    );
    let marks: Vec<_> = highlights(&doc)
        .into_iter()
        .map(|(start, end, kind)| (kind, &doc.source[start..end]))
        .collect();
    assert_eq!(
        marks,
        [
            ("heading", "* Notes"),
            ("subheading", "** TODO Next"),
            ("todo", "TODO"),
            ("bullet", "-"),
            ("bullet", "-"),
            ("link", "[[https://example.org][*two*]]"),
            ("bold", "*two*"),
            ("meta", "#+name: sample"),
            ("meta", "#+begin_src text"),
            ("code", "*not bold*"),
            ("meta", "#+end_src"),
        ]
    );
}
