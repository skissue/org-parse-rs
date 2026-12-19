// SPDX-License-Identifier: GPL-3.0-or-later

//! Fields observed by the tests, grouped by node kind in document order.
//! This is a test view, independent of the parser's recursive AST.

use std::collections::BTreeMap;

#[derive(Debug, PartialEq, Eq)]
pub enum Kind {
    Bold,
    CenterBlock,
    Citation,
    CitationReference,
    Code,
    Drawer,
    Entity,
    ExportSnippet,
    FixedWidth,
    FootnoteDefinition,
    FootnoteReference,
    Headline,
    InlineTask,
    Italic,
    Item,
    Link,
    Macro,
    NodeProperty,
    OrgData,
    Paragraph,
    PlainList,
    PlainText,
    PropertyDrawer,
    QuoteBlock,
    Section,
    Subscript,
    Table,
    TableCell,
    TableRow,
    Timestamp,
    Underline,
    Verbatim,
    VerseBlock,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Object(Kind),
}

type Caption = (Vec<Inline>, Vec<Inline>);

pub struct Parsed {
    pub babel_calls: Vec<BabelCall>,
    pub bold_spans: Vec<Bold>,
    pub center_blocks: Vec<CenterBlock>,
    pub citations: Vec<Citation>,
    pub citation_references: Vec<CitationReference>,
    pub clocks: Vec<Clock>,
    pub code_spans: Vec<Code>,
    pub comments: Vec<Comment>,
    pub comment_blocks: Vec<CommentBlock>,
    pub diary_sexps: Vec<DiarySexp>,
    pub drawers: Vec<Drawer>,
    pub dynamic_blocks: Vec<DynamicBlock>,
    pub entities: Vec<Entity>,
    pub example_blocks: Vec<ExampleBlock>,
    pub export_blocks: Vec<ExportBlock>,
    pub export_snippets: Vec<ExportSnippet>,
    pub fixed_width_blocks: Vec<FixedWidth>,
    pub footnote_definitions: Vec<FootnoteDefinition>,
    pub footnote_references: Vec<FootnoteReference>,
    pub headlines: Vec<Headline>,
    pub horizontal_rules: Vec<HorizontalRule>,
    pub inline_babel_calls: Vec<InlineBabelCall>,
    pub inline_src_blocks: Vec<InlineSrcBlock>,
    pub inline_tasks: Vec<InlineTask>,
    pub italic_spans: Vec<Italic>,
    pub items: Vec<Item>,
    pub keywords: Vec<Keyword>,
    pub latex_environments: Vec<LatexEnvironment>,
    pub latex_fragments: Vec<LatexFragment>,
    pub line_breaks: Vec<LineBreak>,
    pub links: Vec<Link>,
    pub macro_calls: Vec<Macro>,
    pub node_properties: Vec<NodeProperty>,
    pub roots: Vec<OrgData>,
    pub paragraphs: Vec<Paragraph>,
    pub plain_lists: Vec<PlainList>,
    pub planning_lines: Vec<Planning>,
    pub property_drawers: Vec<PropertyDrawer>,
    pub quote_blocks: Vec<QuoteBlock>,
    pub radio_targets: Vec<RadioTarget>,
    pub sections: Vec<Section>,
    pub special_blocks: Vec<SpecialBlock>,
    pub src_blocks: Vec<SrcBlock>,
    pub statistics_cookies: Vec<StatisticsCookie>,
    pub strike_through_spans: Vec<StrikeThrough>,
    pub subscripts: Vec<Subscript>,
    pub superscripts: Vec<Superscript>,
    pub tables: Vec<Table>,
    pub table_cells: Vec<TableCell>,
    pub table_rows: Vec<TableRow>,
    pub targets: Vec<Target>,
    pub timestamps: Vec<Timestamp>,
    pub underline_spans: Vec<Underline>,
    pub verbatim_spans: Vec<Verbatim>,
    pub verse_blocks: Vec<VerseBlock>,
}

pub struct BabelCall {
    pub arguments: String,
    pub call: Option<String>,
    pub end: usize,
    pub end_header: Option<String>,
    pub inside_header: Option<String>,
    pub value: String,
}

pub struct Bold {
    pub contents: Vec<Inline>,
    pub end: usize,
    pub parent: Kind,
}

pub struct CenterBlock {
    pub begin: usize,
    pub children: Vec<Kind>,
    pub contents_end: Option<usize>,
    pub end: usize,
    pub parent: Kind,
}

pub struct Citation {
    pub children: Vec<Kind>,
    pub parent: Kind,
    pub post_blank: usize,
    pub prefix: Vec<Inline>,
    pub style: Option<String>,
    pub suffix: Vec<Inline>,
}

pub struct CitationReference {
    pub begin: usize,
    pub end: usize,
    pub key: String,
    pub parent: Kind,
    pub prefix: Vec<Inline>,
    pub suffix: Vec<Inline>,
}

pub struct Clock {
    pub duration: Option<String>,
    pub status: String,
    pub value: Option<String>,
}

pub struct Code {
    pub value: String,
}

pub struct Comment {
    pub begin: usize,
    pub end: usize,
    pub name: Option<String>,
    pub value: String,
}

pub struct CommentBlock {
    pub end: usize,
}

pub struct DiarySexp {
    pub end: usize,
}

pub struct Drawer {
    pub begin: usize,
    pub children: Vec<Kind>,
    pub contents_begin: Option<usize>,
    pub contents_end: Option<usize>,
    pub drawer_name: String,
    pub end: usize,
    pub post_blank: usize,
    pub pre_blank: usize,
}

pub struct DynamicBlock {
    pub block_name: String,
    pub end: usize,
}

pub struct Entity {
    pub name: String,
    pub parent: Kind,
    pub use_brackets: bool,
}

pub struct ExampleBlock {
    pub attr_org: Vec<String>,
    pub end: usize,
    pub label_fmt: Option<String>,
    pub number_lines: Option<(String, usize)>,
    pub parent: Kind,
    pub preserve_indent: bool,
    pub retain_labels: bool,
    pub use_labels: bool,
    pub value: String,
}

pub struct ExportBlock {
    pub end: usize,
    pub kind: Option<String>,
    pub value: String,
}

pub struct ExportSnippet {
    pub backend: String,
    pub post_blank: usize,
    pub value: String,
}

pub struct FixedWidth {
    pub begin: usize,
    pub end: usize,
    pub parent: Kind,
    pub post_blank: usize,
    pub value: String,
}

pub struct FootnoteDefinition {
    pub begin: usize,
    pub children: Vec<Kind>,
    pub contents_begin: Option<usize>,
    pub contents_end: Option<usize>,
    pub end: usize,
    pub label: String,
    pub pre_blank: usize,
}

pub struct FootnoteReference {
    pub children: Vec<Kind>,
    pub contents: Vec<Inline>,
    pub label: Option<String>,
    pub parent: Kind,
    pub kind: String,
}

pub struct Headline {
    pub properties: BTreeMap<String, String>,
    pub archived: bool,
    pub begin: usize,
    pub children: Vec<Kind>,
    pub commented: bool,
    pub end: usize,
    pub level: usize,
    pub parent: Kind,
    pub priority: Option<usize>,
    pub raw_value: String,
    pub scheduled: Option<String>,
    pub tags: Vec<String>,
    pub title: Vec<Inline>,
    pub todo_keyword: Option<String>,
    pub todo_type: Option<String>,
}

pub struct HorizontalRule {
    pub end: usize,
}

pub struct InlineBabelCall {
    pub arguments: String,
    pub call: String,
    pub end_header: Option<String>,
    pub inside_header: Option<String>,
}

pub struct InlineSrcBlock {
    pub language: String,
    pub value: String,
}

pub struct InlineTask {
    pub properties: BTreeMap<String, String>,
    pub begin: usize,
    pub deadline: Option<String>,
    pub end: usize,
    pub priority: Option<usize>,
    pub tags: Vec<String>,
    pub title: Vec<Inline>,
    pub todo_keyword: Option<String>,
}

pub struct Italic {
    pub begin: usize,
    pub contents: Vec<Inline>,
    pub end: usize,
    pub parent: Kind,
}

pub struct Item {
    pub begin: usize,
    pub checkbox: Option<String>,
    pub children: Vec<Kind>,
    pub counter: Option<usize>,
    pub end: usize,
    pub post_blank: usize,
    pub pre_blank: usize,
    pub tag: Vec<Inline>,
}

pub struct Keyword {
    pub end: usize,
    pub key: String,
    pub parent: Kind,
    pub value: String,
}

pub struct LatexEnvironment {
    pub end: usize,
    pub value: String,
}

pub struct LatexFragment;

pub struct LineBreak;

pub struct Link {
    pub application: Option<String>,
    pub contents: Vec<Inline>,
    pub parent: Kind,
    pub path: String,
    pub search_option: Option<String>,
    pub kind: String,
}

pub struct Macro {
    pub args: Vec<String>,
    pub begin: usize,
    pub parent: Kind,
}

pub struct NodeProperty {
    pub begin: usize,
    pub key: String,
    pub parent: Kind,
    pub value: String,
}

pub struct OrgData {
    pub properties: BTreeMap<String, String>,
    pub begin: usize,
    pub children: Vec<Kind>,
    pub end: usize,
}

pub struct Paragraph {
    pub attr_ascii: Vec<String>,
    pub attr_html: Vec<String>,
    pub attr_latex: Vec<String>,
    pub begin: usize,
    pub captions: Vec<Caption>,
    pub children: Vec<Kind>,
    pub contents: Vec<Inline>,
    pub end: usize,
    pub name: Option<String>,
    pub parent: Kind,
    pub post_affiliated: usize,
}

pub struct PlainList {
    pub attr_latex: Vec<String>,
    pub attr_org: Vec<String>,
    pub begin: usize,
    pub children: Vec<Kind>,
    pub end: usize,
    pub parent: Kind,
    pub post_blank: usize,
}

pub struct Planning {
    pub closed: Option<String>,
    pub deadline: Option<String>,
    pub parent: Kind,
    pub scheduled: Option<String>,
}

pub struct PropertyDrawer {
    pub begin: usize,
    pub children: Vec<Kind>,
    pub contents_begin: Option<usize>,
    pub contents_end: Option<usize>,
    pub end: usize,
}

pub struct QuoteBlock {
    pub end: usize,
    pub parent: Kind,
}

pub struct RadioTarget {
    pub children: Vec<Kind>,
    pub value: String,
}

pub struct Section {
    pub begin: usize,
    pub children: Vec<Kind>,
    pub end: usize,
    pub parent: Kind,
}

pub struct SpecialBlock {
    pub children: Vec<Kind>,
    pub end: usize,
    pub parameters: Option<String>,
    pub kind: String,
}

pub struct SrcBlock {
    pub end: usize,
    pub label_fmt: Option<String>,
    pub language: Option<String>,
    pub number_lines: Option<(String, usize)>,
    pub parameters: Option<String>,
    pub preserve_indent: bool,
    pub retain_labels: bool,
    pub switches: Option<String>,
    pub use_labels: bool,
    pub value: String,
}

pub struct StatisticsCookie;

pub struct StrikeThrough {
    pub contents: Vec<Inline>,
}

pub struct Subscript {
    pub children: Vec<Kind>,
}

pub struct Superscript;

pub struct Table {
    pub begin: usize,
    pub captions: Vec<Caption>,
    pub children: Vec<Kind>,
    pub contents_end: Option<usize>,
    pub end: usize,
    pub name: Option<String>,
    pub parent: Kind,
    pub post_blank: usize,
    pub formulas: Vec<String>,
}

pub struct TableCell {
    pub children: Vec<Kind>,
    pub contents: Vec<Inline>,
    pub end: usize,
}

pub struct TableRow {
    pub children: Vec<Kind>,
    pub parent: Kind,
    pub kind: String,
}

pub struct Target {
    pub end: usize,
}

pub struct Timestamp {
    pub begin: usize,
    pub day_end: usize,
    pub day_start: usize,
    pub end: usize,
    pub hour_end: Option<usize>,
    pub hour_start: Option<usize>,
    pub minute_end: Option<usize>,
    pub minute_start: Option<usize>,
    pub month_end: usize,
    pub month_start: usize,
    pub parent: Kind,
    pub range_type: Option<String>,
    pub raw_value: String,
    pub repeater_deadline_unit: Option<String>,
    pub repeater_deadline_value: Option<usize>,
    pub repeater_type: Option<String>,
    pub repeater_unit: Option<String>,
    pub repeater_value: Option<usize>,
    pub kind: String,
    pub warning_type: Option<String>,
    pub year_end: usize,
    pub year_start: usize,
}

pub struct Underline {
    pub contents: Vec<Inline>,
    pub parent: Kind,
}

pub struct Verbatim {
    pub value: String,
}

pub struct VerseBlock {
    pub end: usize,
}
