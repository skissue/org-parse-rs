use std::fmt::Write;

use org_parser_rs::{
    Document, Element, ElementKind as E, Headline, Link, ListKind, Object, ObjectKind as O,
    RowKind, Table,
};

pub fn render(doc: &Document<'_>) -> String {
    let preamble = doc.preamble.as_ref().map_or(&[][..], |s| &s.elements);
    let title = preamble.iter().find_map(|element| match &element.kind {
        E::Keyword { key, value } if key == "TITLE" => Some(*value),
        _ => None,
    });
    let mut html = Html {
        source: doc.source,
        out: String::from("<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>"),
    };
    html.text(title.unwrap_or("Org document"));
    html.out.push_str("</title></head>\n<body>\n");
    if let Some(title) = title {
        html.out.push_str("<h1>");
        html.text(title);
        html.out.push_str("</h1>\n");
    }
    html.elements(preamble);
    html.headlines(&doc.headings, usize::from(title.is_some()));
    html.out.push_str("</body></html>\n");
    html.out
}

struct Html<'s> {
    source: &'s str,
    out: String,
}

impl Html<'_> {
    fn text(&mut self, text: &str) {
        for ch in text.chars() {
            match ch {
                '&' => self.out.push_str("&amp;"),
                '<' => self.out.push_str("&lt;"),
                '>' => self.out.push_str("&gt;"),
                '"' => self.out.push_str("&quot;"),
                '\'' => self.out.push_str("&#39;"),
                _ => self.out.push(ch),
            }
        }
    }

    fn headlines(&mut self, headlines: &[Headline<'_>], offset: usize) {
        for node in headlines {
            if node.heading.commented {
                continue;
            }
            let level = (node.heading.level.get() + offset).min(6);
            write!(self.out, "<h{level}>").unwrap();
            self.objects(&node.heading.title);
            writeln!(self.out, "</h{level}>").unwrap();
            if let Some(section) = &node.section {
                self.elements(&section.elements);
            }
            self.headlines(&node.children, offset);
        }
    }

    fn elements(&mut self, elements: &[Element<'_>]) {
        for element in elements {
            match &element.kind {
                E::Paragraph(objects) => self.tag("p", objects),
                E::HorizontalRule => self.out.push_str("<hr>"),
                E::QuoteBlock(body) => {
                    self.out.push_str("<blockquote>\n");
                    self.elements(&body.elements);
                    self.out.push_str("</blockquote>");
                }
                E::CenterBlock(body)
                | E::SpecialBlock { body, .. }
                | E::DynamicBlock { body, .. } => {
                    self.elements(&body.elements);
                }
                E::VerseBlock(objects) => self.tag("pre", objects),
                E::SrcBlock {
                    language, value, ..
                } => self.code_block(*language, value),
                E::ExampleBlock { value, .. } => self.code_block(None, value),
                E::LatexEnvironment(value) => {
                    self.out.push_str("<div class=\"latex\">");
                    self.text(value.trim_end());
                    self.out.push_str("</div>");
                }
                E::FixedWidth(value) => {
                    self.out.push_str("<pre>");
                    self.text(value);
                    self.out.push_str("</pre>");
                }
                E::PlainList { kind, items } => {
                    let (list, entry) = match kind {
                        ListKind::Ordered => ("ol", "li"),
                        ListKind::Unordered => ("ul", "li"),
                        ListKind::Descriptive => ("dl", "dd"),
                    };
                    writeln!(self.out, "<{list}>").unwrap();
                    for item in items {
                        if matches!(kind, ListKind::Descriptive) {
                            self.tag("dt", &item.tag);
                        }
                        write!(self.out, "<{entry}>").unwrap();
                        self.elements(&item.body.elements);
                        writeln!(self.out, "</{entry}>").unwrap();
                    }
                    write!(self.out, "</{list}>").unwrap();
                }
                E::Table {
                    contents: Table::Org(rows),
                    ..
                } => {
                    self.out.push_str("<table>\n");
                    for row in rows {
                        if let RowKind::Standard(cells) = &row.kind {
                            self.out.push_str("<tr>");
                            for cell in cells {
                                self.tag("td", &cell.contents);
                            }
                            self.out.push_str("</tr>\n");
                        }
                    }
                    self.out.push_str("</table>");
                }
                _ => continue,
            }
            self.out.push('\n');
        }
    }

    fn code_block(&mut self, language: Option<&str>, value: &str) {
        self.out.push_str("<pre><code");
        if let Some(language) = language {
            self.out.push_str(" class=\"language-");
            self.text(language);
            self.out.push('"');
        }
        self.out.push('>');
        self.text(value);
        self.out.push_str("</code></pre>");
    }

    fn tag(&mut self, tag: &str, contents: &[Object<'_>]) {
        write!(self.out, "<{tag}>").unwrap();
        self.objects(contents);
        write!(self.out, "</{tag}>").unwrap();
    }

    fn objects(&mut self, objects: &[Object<'_>]) {
        for object in objects {
            let end = object.span.end - object.post_blank;
            match &object.kind {
                O::Text(value) => self.text(value),
                O::Bold(body) => self.tag("strong", body),
                O::Italic(body) => self.tag("em", body),
                O::Underline(body) => self.tag("u", body),
                O::StrikeThrough(body) => self.tag("del", body),
                O::Subscript(body) => self.tag("sub", body),
                O::Superscript(body) => self.tag("sup", body),
                O::Code(value) | O::Verbatim(value) | O::InlineSrcBlock { value, .. } => {
                    self.out.push_str("<code>");
                    self.text(value);
                    self.out.push_str("</code>");
                }
                O::LatexFragment(value) => {
                    self.out.push_str("<span class=\"latex\">");
                    self.text(value);
                    self.out.push_str("</span>");
                }
                O::LineBreak => self.out.push_str("<br>\n"),
                O::Link(link) => self.link(link),
                _ => self.text(&self.source[object.span.start..end]),
            }
            self.out.push_str(&self.source[end..object.span.end]);
        }
    }

    fn link(&mut self, link: &Link<'_>) {
        let clickable = matches!(
            link.kind.to_ascii_lowercase().as_str(),
            "http" | "https" | "mailto"
        );
        if clickable {
            self.out.push_str("<a href=\"");
            self.text(&link.raw);
            self.out.push_str("\">");
        }
        if link.contents.is_empty() {
            self.text(&link.raw);
        } else {
            self.objects(&link.contents);
        }
        if clickable {
            self.out.push_str("</a>");
        }
    }
}

#[test]
fn marks_only_parsed_math_and_keeps_the_escaped_tex() {
    let html = crate::export_html(
        r"Compare $x < y$ with \(y^2\), ~$z$~ and =$$q$$=.

\[x + y\]
$$x^2$$

\begin{align*}
x &= y
\end{align*}

#+begin_src text
$literal$
#+end_src",
    )
    .unwrap();
    assert!(html.contains(r#"Compare <span class="latex">$x &lt; y$</span> with <span class="latex">\(y^2\)</span>, <code>$z$</code> and <code>$$q$$</code>."#));
    assert!(html.contains(r#"<span class="latex">\[x + y\]</span>"#));
    assert!(html.contains(r#"<span class="latex">$$x^2$$</span>"#));
    assert!(html.contains(
        r#"<div class="latex">\begin{align*}
x &amp;= y
\end{align*}</div>"#
    ));
    assert!(html.contains("<code class=\"language-text\">$literal$\n</code>"));
}

#[test]
fn only_named_source_blocks_get_an_escaped_language_class() {
    let html = crate::export_html(
        "#+begin_src a\"&b :results output\none\n#+end_src\n\
         #+begin_src\ntwo\n#+end_src\n\
         #+begin_example rust\nthree\n#+end_example\n",
    )
    .unwrap();
    assert!(html.contains(concat!(
        "<pre><code class=\"language-a&quot;&amp;b\">one\n</code></pre>\n",
        "<pre><code>two\n</code></pre>\n",
        "<pre><code>three\n</code></pre>\n",
    )));
}

#[test]
fn preserves_inline_spacing_without_activating_org_exports_or_unknown_links() {
    let doc = org_parser_rs::parse(
        "* Notes\n*é* \t@@html:<b>@@  [[javascript:alert(1)][plain]] & https://example.org",
    );
    let html = render(&doc);
    assert!(html.contains("<h1>Notes</h1>"));
    assert!(
        html.contains(concat!(
            "<p><strong>é</strong> \t@@html:&lt;b&gt;@@  plain &amp; ",
            "<a href=\"https://example.org\">https://example.org</a></p>"
        )),
        "{html}"
    );
}
