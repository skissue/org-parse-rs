//! Express the public AST in the exporter's vocabulary. Keep byte offsets,
//! inline children in their owning slots, and use Lisp nil only where Org does.

use std::ops::Range;

use org_parser_rs::{AffiliatedKind as A, ElementKind as E, ObjectKind as O, *};
use serde_json::{Number, Value, json};

fn sym(name: &str) -> Value {
    json!({"sym": name})
}

fn count(value: Count<'_>) -> Number {
    match value {
        Count::Small(n) => n.into(),
        Count::Large(digits) => digits.parse().expect("normalized decimal count"),
    }
}

fn flag(value: bool) -> Value {
    if value {
        Value::Bool(true)
    } else {
        Value::Null
    }
}

fn node(span: &Range<usize>, post_blank: usize) -> Value {
    json!({
        ":begin": span.start, ":end": span.end, ":post-blank": post_blank,
        ":post-affiliated": span.start, ":contents-begin": null, ":contents-end": null,
        "children": []
    })
}

fn contents(n: &mut Value, span: &Range<usize>) {
    n[":contents-begin"] = span.start.into();
    n[":contents-end"] = span.end.into();
}

fn extent<T>(items: &[T], span: fn(&T) -> &Range<usize>) -> Option<Range<usize>> {
    Some(span(items.first()?).start..span(items.last()?).end)
}

struct Project<'s> {
    source: &'s str,
    category: Option<&'s str>,
    local_footnotes: bool,
}

pub(super) fn document(doc: &Document<'_>) -> Value {
    let mut project = Project {
        source: doc.source,
        category: None,
        local_footnotes: false,
    };
    let mut n = node(&(0..doc.source.len()), 0);
    n["kind"] = "org-data".into();
    n[":path"] = Value::Null;
    project.outline(
        &mut n,
        doc.preamble.as_ref(),
        &doc.headings,
        0..doc.source.len(),
    );
    // A STARTUP keyword can disable footnote sections even before it appears.
    if project.local_footnotes {
        clear_footnote_sections(&mut n);
    }
    n[":CATEGORY"] = json!(project.category);
    if let Some(s) = &doc.preamble {
        properties(&mut n, &s.elements);
    }
    n
}

fn clear_footnote_sections(n: &mut Value) {
    if let Some(section) = n.get_mut(":footnote-section-p") {
        *section = Value::Null;
    }
    for child in n["children"].as_array_mut().unwrap() {
        clear_footnote_sections(child);
    }
}

impl<'s> Project<'s> {
    fn outline(
        &mut self,
        n: &mut Value,
        section: Option<&Section<'s>>,
        headings: &[Headline<'s>],
        span: Range<usize>,
    ) {
        let start = section
            .map(|s| s.span.start)
            .or_else(|| headings.first().map(|h| h.span.start));
        let root = n["kind"] == "org-data";
        let blanks = self.source[span.start..start.unwrap_or(span.end)]
            .split_inclusive('\n')
            .count()
            - usize::from(!root);
        if root || start.is_some() {
            contents(n, &(start.unwrap_or(span.end)..span.end));
            n[":pre-blank"] = blanks.into();
        } else {
            n[":pre-blank"] = 0.into();
            n[":post-blank"] = blanks.into();
        }
        let mut children = Vec::new();
        if let Some(s) = section {
            let mut child = node(&s.span, 0);
            child["kind"] = "section".into();
            contents(&mut child, &s.span);
            child["children"] = s.elements.iter().map(|e| self.element(e)).collect();
            children.push(child);
        }
        for h in headings {
            let mut child = node(&h.span, 0);
            child["kind"] = "headline".into();
            child[":true-level"] = h.heading.true_level.get().into();
            self.heading(
                &mut child,
                &h.heading,
                h.section.as_ref().map_or(&[], |s| &s.elements),
            );
            self.outline(&mut child, h.section.as_ref(), &h.children, h.span.clone());
            children.push(child);
        }
        n["children"] = Value::Array(children);
    }

    fn heading(&self, n: &mut Value, h: &Heading<'_>, elements: &[Element<'_>]) {
        n[":level"] = h.level.get().into();
        n[":raw-value"] = h.raw_title.into();
        n[":title"] = self.secondary(&h.title);
        n[":todo-keyword"] = json!(h.todo.map(|t| t.keyword));
        n[":todo-type"] = json!(h.todo.map(|t| sym(if t.done { "done" } else { "todo" })));
        n[":priority"] = json!(h.priority);
        n[":tags"] = json!((!h.tags.is_empty()).then_some(&h.tags));
        n[":archivedp"] = flag(h.archived());
        n[":commentedp"] = flag(h.commented);
        n[":footnote-section-p"] = flag(h.raw_title == "Footnotes");
        if let Some(plan) = h.planning.as_deref() {
            self.planning(n, plan);
        }
        properties(n, elements);
    }

    fn body(&mut self, n: &mut Value, body: &Body<'s>) {
        if let Some(span) = &body.span {
            contents(n, span);
        }
        n["children"] = body.elements.iter().map(|e| self.element(e)).collect();
    }

    // A closed task or verse can have an empty range, distinct from nil.
    fn empty_body(&self, n: &mut Value, e: &Element<'_>, pre_blank: usize) {
        let start = e.affiliated.last().map_or(e.span.start, |a| a.span.end);
        let pos = start
            + self.source[start..e.span.end]
                .split_inclusive('\n')
                .take(1 + pre_blank)
                .map(str::len)
                .sum::<usize>();
        contents(n, &(pos..pos));
    }

    fn element(&mut self, e: &Element<'s>) -> Value {
        let mut n = node(&e.span, e.post_blank);
        for a in &e.affiliated {
            n[":post-affiliated"] = a.span.end.into();
            let (key, value): (&str, Value) = match &a.kind {
                A::Name(name) => (":name", (*name).into()),
                A::Plot(plot) => (":plot", (*plot).into()),
                A::Header(header) => (":header", (*header).into()),
                A::Attribute { backend, value } => (
                    &format!(":attr_{}", backend.to_lowercase()),
                    (*value).into(),
                ),
                A::Results { hash, value } => {
                    let results = match hash {
                        Some(hash) => json!({"cons": [value, hash]}),
                        None => json!([value]),
                    };
                    (":results", results)
                }
                A::Caption { long, short } => {
                    // Each pair is (LONG . SHORT), where SHORT is itself a list.
                    let mut pair = vec![self.secondary(long)];
                    pair.extend(short.iter().map(|o| self.object(o)));
                    let caption = if long.is_empty() && short.is_empty() {
                        Value::Null
                    } else {
                        Value::Array(pair)
                    };
                    (":caption", caption)
                }
            };
            // Org groups repeated keys at their first position in the property list.
            if n.get(key).is_none() {
                append(&mut n["affiliated"], key.into());
            }
            if matches!(
                a.kind,
                A::Header(_) | A::Attribute { .. } | A::Caption { .. }
            ) {
                append(&mut n[key], value);
            } else {
                n[key] = value;
            }
        }
        let kind = match &e.kind {
            E::Paragraph(c) => {
                self.objects(&mut n, c);
                "paragraph"
            }
            E::VerseBlock(c) => {
                self.objects(&mut n, c);
                if c.is_empty() {
                    self.empty_body(&mut n, e, 0);
                }
                "verse-block"
            }
            E::Comment(value) => literal(&mut n, "comment", value),
            E::FixedWidth(value) => literal(&mut n, "fixed-width", value),
            E::HorizontalRule => "horizontal-rule",
            E::DiarySexp(value) => literal(&mut n, "diary-sexp", value),
            E::Keyword { key, value } => {
                if key == "CATEGORY" || key.starts_with("CATEGORY:") {
                    self.category = Some(value);
                } else if key == "STARTUP" {
                    self.local_footnotes |= value
                        .split([' ', '\t', '\n', '\x0b', '\x0c', '\r'])
                        .any(|option| option.eq_ignore_ascii_case("fnlocal"));
                }
                n[":key"] = json!(key);
                literal(&mut n, "keyword", value)
            }
            E::Drawer { name, body } => {
                n[":drawer-name"] = (*name).into();
                n[":pre-blank"] = body.pre_blank.into();
                self.body(&mut n, body);
                "drawer"
            }
            E::PropertyDrawer(props) => {
                if let Some(span) = extent(props, |p| &p.span) {
                    contents(&mut n, &span);
                }
                n["children"] = props
                    .iter()
                    .map(|p| {
                        let mut child = node(&p.span, 0);
                        child["kind"] = "node-property".into();
                        child[":key"] = p.key.into();
                        child[":value"] = p.value.into();
                        child
                    })
                    .collect();
                "property-drawer"
            }
            E::CenterBlock(body) => {
                self.body(&mut n, body);
                "center-block"
            }
            E::QuoteBlock(body) => {
                self.body(&mut n, body);
                "quote-block"
            }
            E::SpecialBlock {
                name,
                parameters,
                body,
            } => {
                n[":type"] = (*name).into();
                n[":parameters"] = json!(parameters);
                self.body(&mut n, body);
                "special-block"
            }
            E::DynamicBlock {
                name,
                parameters,
                body,
            } => {
                n[":block-name"] = (*name).into();
                n[":arguments"] = json!(parameters);
                self.body(&mut n, body);
                "dynamic-block"
            }
            E::CommentBlock(value) => literal(&mut n, "comment-block", value),
            E::ExportBlock { backend, value } => {
                n[":type"] = json!(backend);
                literal(&mut n, "export-block", value)
            }
            E::ExampleBlock { switches, value } => {
                block_switches(&mut n, switches);
                literal(&mut n, "example-block", value)
            }
            E::SrcBlock {
                language,
                switches,
                parameters,
                value,
            } => {
                block_switches(&mut n, switches);
                n[":language"] = json!(language);
                n[":parameters"] = json!(parameters);
                literal(&mut n, "src-block", value)
            }
            E::LatexEnvironment(value) => literal(&mut n, "latex-environment", value),
            E::BabelCall { value, call } => {
                n[":inside-header"] = json!(call.as_ref().and_then(|c| c.inside_header));
                babel(&mut n, call.as_ref());
                literal(&mut n, "babel-call", value)
            }
            E::Planning(plan) => {
                self.planning(&mut n, plan);
                "planning"
            }
            E::Clock {
                timestamp,
                duration,
            } => {
                n[":value"] = self.stamp(timestamp.as_deref());
                n[":duration"] = json!(duration);
                n[":status"] = sym(if duration.is_some() {
                    "closed"
                } else {
                    "running"
                });
                "clock"
            }
            E::InlineTask { heading, body } => {
                self.heading(&mut n, heading, body.as_ref().map_or(&[], |b| &b.elements));
                n[":pre-blank"] = body.as_ref().map_or(0, |b| b.pre_blank).into();
                if let Some(body) = body {
                    self.body(&mut n, body);
                    if body.span.is_none() {
                        self.empty_body(&mut n, e, body.pre_blank);
                    }
                }
                "inlinetask"
            }
            E::Table {
                contents: table,
                formulas,
            } => {
                n[":tblfm"] = json!((!formulas.is_empty()).then_some(formulas));
                match table {
                    Table::Org(rows) => {
                        n[":type"] = sym("org");
                        n[":value"] = Value::Null;
                        contents(&mut n, &extent(rows, |r| &r.span).unwrap());
                        n["children"] = rows.iter().map(|r| self.row(r)).collect();
                    }
                    Table::TableEl(value) => {
                        n[":type"] = sym("table.el");
                        n[":value"] = (*value).into();
                    }
                }
                "table"
            }
            E::PlainList { kind, items } => {
                n[":type"] = sym(match kind {
                    ListKind::Ordered => "ordered",
                    ListKind::Unordered => "unordered",
                    ListKind::Descriptive => "descriptive",
                });
                contents(&mut n, &extent(items, |i| &i.span).unwrap());
                n["children"] = items.iter().map(|item| self.item(item)).collect();
                "plain-list"
            }
            E::FootnoteDefinition { label, body } => {
                n[":label"] = (*label).into();
                n[":pre-blank"] = body.pre_blank.into();
                self.body(&mut n, body);
                "footnote-definition"
            }
        };
        n["kind"] = kind.into();
        n
    }

    fn item(&mut self, item: &Item<'s>) -> Value {
        let mut n = node(&item.span, item.post_blank);
        n["kind"] = "item".into();
        n[":bullet"] = item.bullet.into();
        n[":checkbox"] = match item.checkbox {
            Some(Checkbox::On) => sym("on"),
            Some(Checkbox::Off) => sym("off"),
            Some(Checkbox::Partial) => sym("trans"),
            None => Value::Null,
        };
        n[":counter"] = json!(item.counter.map(count));
        n[":tag"] = self.secondary(&item.tag);
        n[":pre-blank"] = item.body.pre_blank.into();
        self.body(&mut n, &item.body);
        n
    }

    fn row(&self, row: &TableRow<'_>) -> Value {
        let mut n = node(&row.span, 0);
        n["kind"] = "table-row".into();
        match &row.kind {
            RowKind::Rule => n[":type"] = sym("rule"),
            RowKind::Standard(cells) => {
                n[":type"] = sym("standard");
                let span = extent(cells, |c| &c.span).unwrap_or_else(|| {
                    let pos = row.span.start + self.source[row.span.clone()].find('|').unwrap() + 1;
                    pos..pos
                });
                contents(&mut n, &span);
                n["children"] = cells
                    .iter()
                    .map(|c| {
                        let mut child = node(&c.span, 0);
                        child["kind"] = "table-cell".into();
                        child[":post-affiliated"] = Value::Null;
                        self.objects(&mut child, &c.contents);
                        if c.contents.is_empty() {
                            let pos = c.span.end
                                - usize::from(self.source[c.span.clone()].ends_with('|'));
                            contents(&mut child, &(pos..pos));
                        }
                        child
                    })
                    .collect();
            }
        }
        n
    }

    fn objects(&self, n: &mut Value, objects: &[Object<'_>]) {
        if let Some(span) = extent(objects, |o| &o.span) {
            contents(n, &span);
        }
        n["children"] = objects.iter().map(|o| self.object(o)).collect();
    }

    fn secondary(&self, objects: &[Object<'_>]) -> Value {
        if objects.is_empty() {
            Value::Null
        } else {
            objects.iter().map(|o| self.object(o)).collect()
        }
    }

    fn object(&self, o: &Object<'_>) -> Value {
        let mut n = node(&o.span, o.post_blank);
        n[":post-affiliated"] = Value::Null;
        let end = o.span.end - o.post_blank;
        let raw = || &self.source[o.span.start..end];
        let kind = match &o.kind {
            O::Text(text) => return json!({"kind":"plain-text", "text":text, "children":[]}),
            O::Bold(c) => {
                self.objects(&mut n, c);
                "bold"
            }
            O::Italic(c) => {
                self.objects(&mut n, c);
                "italic"
            }
            O::StrikeThrough(c) => {
                self.objects(&mut n, c);
                "strike-through"
            }
            O::Underline(c) => {
                self.objects(&mut n, c);
                "underline"
            }
            O::Verbatim(v) => literal(&mut n, "verbatim", v),
            O::Code(v) => literal(&mut n, "code", v),
            O::Subscript(c) | O::Superscript(c) => {
                self.objects(&mut n, c);
                n[":use-brackets-p"] = flag(raw().as_bytes().get(1) == Some(&b'{'));
                if c.is_empty() {
                    contents(&mut n, &(end - 1..end - 1));
                }
                if matches!(o.kind, O::Subscript(_)) {
                    "subscript"
                } else {
                    "superscript"
                }
            }
            O::LineBreak => "line-break",
            O::StatisticsCookie(v) => literal(&mut n, "statistics-cookie", v),
            O::Target(v) => literal(&mut n, "target", v),
            O::RadioTarget { value, contents } => {
                self.objects(&mut n, contents);
                literal(&mut n, "radio-target", value)
            }
            O::Link(link) => {
                self.objects(&mut n, &link.contents);
                n[":format"] = sym(match link.format {
                    LinkFormat::Plain => "plain",
                    LinkFormat::Angle => "angle",
                    LinkFormat::Bracket => "bracket",
                });
                n[":type"] = json!(link.kind);
                n[":type-explicit-p"] = flag(link.explicit_type);
                n[":raw-link"] = json!(link.raw);
                n[":path"] = json!(link.path);
                n[":application"] = json!(link.application);
                n[":search-option"] = json!(link.search_option);
                "link"
            }
            O::FootnoteReference { label, definition } => {
                n[":label"] = json!(label);
                n[":type"] = sym(if definition.is_some() {
                    "inline"
                } else {
                    "standard"
                });
                if let Some(c) = definition {
                    self.objects(&mut n, c);
                    if c.is_empty() {
                        contents(&mut n, &(end - 1..end - 1));
                    }
                }
                "footnote-reference"
            }
            O::Citation {
                style,
                prefix,
                contents,
                suffix,
            } => {
                n[":style"] = json!(style);
                n[":prefix"] = self.secondary(prefix);
                n[":suffix"] = self.secondary(suffix);
                self.objects(&mut n, contents);
                "citation"
            }
            O::CitationReference {
                key,
                prefix,
                suffix,
            } => {
                n[":key"] = (*key).into();
                n[":prefix"] = self.secondary(prefix);
                n[":suffix"] = self.secondary(suffix);
                "citation-reference"
            }
            O::Macro { name, args } => {
                n[":key"] = name.to_lowercase().into();
                n[":args"] = json!((!args.is_empty()).then_some(args));
                literal(&mut n, "macro", raw())
            }
            O::ExportSnippet { backend, value } => {
                n[":back-end"] = (*backend).into();
                literal(&mut n, "export-snippet", value)
            }
            O::Entity { name, braces } => {
                n[":name"] = (*name).into();
                n[":use-brackets-p"] = flag(*braces);
                "entity"
            }
            O::Timestamp(stamp) => {
                timestamp(&mut n, stamp);
                "timestamp"
            }
            O::LatexFragment(v) => literal(&mut n, "latex-fragment", v),
            O::InlineBabelCall(call) => {
                n[":inside-header"] = json!(call.inside_header.filter(|s| !s.is_empty()));
                babel(&mut n, Some(call));
                literal(&mut n, "inline-babel-call", raw())
            }
            O::InlineSrcBlock {
                language,
                headers,
                value,
            } => {
                n[":language"] = (*language).into();
                n[":parameters"] = json!(headers.filter(|s| !s.is_empty()));
                literal(&mut n, "inline-src-block", value)
            }
        };
        n["kind"] = kind.into();
        n
    }

    fn planning(&self, n: &mut Value, p: &Planning<'_>) {
        n[":closed"] = self.stamp(p.closed.as_ref());
        n[":scheduled"] = self.stamp(p.scheduled.as_ref());
        n[":deadline"] = self.stamp(p.deadline.as_ref());
    }

    // Property timestamps borrow the raw token rather than carrying an Object span.
    fn stamp(&self, stamp: Option<&Timestamp<'_>>) -> Value {
        let Some(t) = stamp else { return Value::Null };
        let mut span: Range<usize> = self.source.substr_range(t.raw).unwrap().into();
        let tail = &self.source[span.end..];
        let blank = tail.len() - tail.trim_start_matches([' ', '\t']).len();
        span.end += blank;
        let mut n = node(&span, blank);
        n["kind"] = "timestamp".into();
        n[":post-affiliated"] = Value::Null;
        timestamp(&mut n, t);
        n
    }
}

fn literal(n: &mut Value, kind: &'static str, value: &str) -> &'static str {
    n[":value"] = value.into();
    kind
}

fn properties(n: &mut Value, elements: &[Element<'_>]) {
    for e in elements {
        match &e.kind {
            // A blank after leading comments or planning detaches the drawer
            // from its owner without removing it from the section.
            E::Comment(_) | E::Planning(_) if e.post_blank == 0 => continue,
            E::PropertyDrawer(props) => {
                for p in props {
                    let mut name = String::with_capacity(1 + p.key.len());
                    name.push(':');
                    for c in p.key.chars() {
                        // Emacs `upcase` keeps dotless i and long s distinct from ASCII.
                        match c {
                            'ı' | 'ſ' => name.push(c),
                            _ => name.extend(c.to_uppercase()),
                        }
                    }
                    let slot = &mut n[name];
                    if p.key.ends_with('+') && !slot.is_null() {
                        append(slot, p.value.into());
                    } else {
                        *slot = p.value.into();
                    }
                }
            }
            _ => break,
        }
    }
}

fn append(slot: &mut Value, value: Value) {
    match slot {
        Value::Null => *slot = Value::Array(vec![value]),
        Value::Array(items) => items.push(value),
        // A single additive drawer property starts out as a scalar.
        _ => *slot = Value::Array(vec![slot.take(), value]),
    }
}

fn block_switches(n: &mut Value, s: &Switches<'_>) {
    n[":switches"] = json!(s.raw);
    n[":number-lines"] = match s.numbering {
        Some(numbering) => {
            let kind = match numbering {
                Numbering::New { .. } => "new",
                Numbering::Continued { .. } => "continued",
            };
            let offset: Number = numbering
                .offset()
                .to_string()
                .parse()
                .expect("decimal offset");
            json!({"cons": [sym(kind), offset]})
        }
        None => Value::Null,
    };
    n[":preserve-indent"] = flag(s.preserve_indent);
    n[":retain-labels"] = flag(s.retain_labels);
    n[":use-labels"] = flag(s.use_labels);
    n[":label-fmt"] = json!(s.label_format);
}

fn babel(n: &mut Value, call: Option<&Call<'_>>) {
    n[":call"] = json!(call.map(|c| c.name));
    n[":arguments"] = json!(call.map(|c| c.arguments).filter(|s| !s.is_empty()));
    n[":end-header"] = json!(call.and_then(|c| c.end_header).filter(|s| !s.is_empty()));
}

fn timestamp(n: &mut Value, t: &Timestamp<'_>) {
    let (kind, date, diary) = match t.start {
        TimestampStart::Active(d) => ("active", Some(d), None),
        TimestampStart::Inactive(d) => ("inactive", Some(d), None),
        TimestampStart::Diary(sexp) => ("diary", None, Some(sexp)),
    };
    let (range, end_date, end_time) = match t.end {
        Some(TimestampEnd::Time(time)) => (sym("timerange"), date, Some(time)),
        Some(TimestampEnd::Date(d, time)) => (sym("daterange"), Some(d), time.or(t.time)),
        Some(TimestampEnd::DiaryRange(time)) => (sym("daterange"), None, time),
        None => (Value::Null, date, date.and(t.time)),
    };
    n[":type"] = if date.is_some() && t.end.is_some() {
        sym(&format!("{kind}-range"))
    } else {
        sym(kind)
    };
    n[":raw-value"] = t.raw.into();
    n[":diary-sexp"] = json!(diary);
    n[":range-type"] = range;
    for (side, date, time) in [("start", date, t.time), ("end", end_date, end_time)] {
        n[format!(":year-{side}")] = json!(date.map(|d| d.year));
        n[format!(":month-{side}")] = json!(date.map(|d| d.month));
        n[format!(":day-{side}")] = json!(date.map(|d| d.day));
        n[format!(":hour-{side}")] = json!(time.map(|t| t.hour));
        n[format!(":minute-{side}")] = json!(time.map(|t| t.minute));
    }
    n[":repeater-type"] = match t.repeater.map(|r| r.kind) {
        Some(RepeatKind::Cumulate) => sym("cumulate"),
        Some(RepeatKind::CatchUp) => sym("catch-up"),
        Some(RepeatKind::Restart) => sym("restart"),
        None => Value::Null,
    };
    n[":warning-type"] = json!(
        t.warning
            .map(|w| sym(if w.first_only { "first" } else { "all" }))
    );
    for (name, interval) in [
        ("repeater", t.repeater.map(|r| r.interval)),
        ("repeater-deadline", t.repeater.and_then(|r| r.deadline)),
        ("warning", t.warning.map(|w| w.interval)),
    ] {
        n[format!(":{name}-value")] = json!(interval.map(|i| count(i.value)));
        n[format!(":{name}-unit")] = match interval.map(|i| i.unit) {
            Some(Unit::Hour) => sym("hour"),
            Some(Unit::Day) => sym("day"),
            Some(Unit::Week) => sym("week"),
            Some(Unit::Month) => sym("month"),
            Some(Unit::Year) => sym("year"),
            None => Value::Null,
        };
    }
}
