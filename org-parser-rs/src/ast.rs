use crate::time::{Planning, Timestamp};
use std::{borrow::Cow, fmt, num::NonZeroUsize, ops::Range};

/// A nonnegative integer. Display prints the exact value without leading zeros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count<'s> {
    Small(u64),
    /// Decimal digits borrowed from the source for values above `u64::MAX`.
    Large(&'s str),
}

impl<'s> Count<'s> {
    pub(crate) fn parse_prefix(text: &'s str) -> Option<(Self, &'s str)> {
        let n = text.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return None;
        }
        let (digits, tail) = text.split_at(n);
        let count = match digits.parse() {
            Ok(value) => Self::Small(value),
            Err(_) => Self::Large(digits.trim_start_matches('0')),
        };
        Some((count, tail))
    }

    /// Returns `None` if the value exceeds `u64::MAX`.
    pub fn as_u64(self) -> Option<u64> {
        match self {
            Self::Small(value) => Some(value),
            Self::Large(_) => None,
        }
    }
}

impl fmt::Display for Count<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Small(value) => value.fmt(f),
            Self::Large(digits) => f.pad_integral(true, "", digits),
        }
    }
}

#[derive(Debug)]
pub struct Document<'s> {
    pub source: &'s str,
    pub preamble: Option<Section<'s>>,
    pub headings: Vec<Headline<'s>>,
}

#[derive(Debug)]
pub struct Headline<'s> {
    /// Includes the section and all subheadings.
    pub span: Range<usize>,
    pub heading: Heading<'s>,
    pub section: Option<Section<'s>>,
    pub children: Vec<Headline<'s>>,
}

#[derive(Debug)]
pub struct Heading<'s> {
    /// Number of leading stars, which determines outline nesting.
    pub true_level: NonZeroUsize,
    /// Org's effective level after applying `#+STARTUP: odd` or `oddeven`.
    pub level: NonZeroUsize,
    pub todo: Option<Todo<'s>>,
    pub priority: Option<usize>,
    pub commented: bool,
    pub raw_title: &'s str,
    pub title: Vec<Object<'s>>,
    pub tags: Vec<&'s str>,
    /// The heading's own time properties, which can differ from the
    /// [`ElementKind::Planning`] values on the same line.
    pub planning: Option<Box<Planning<'s>>>,
}

impl Heading<'_> {
    pub fn archived(&self) -> bool {
        self.tags.contains(&"ARCHIVE")
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Todo<'s> {
    pub keyword: &'s str,
    pub done: bool,
}

#[derive(Debug)]
pub struct Section<'s> {
    pub span: Range<usize>,
    pub elements: Vec<Element<'s>>,
}

#[derive(Debug)]
pub struct Element<'s> {
    /// Includes affiliated keywords and the blank lines after the element.
    pub span: Range<usize>,
    pub post_blank: usize,
    pub affiliated: Vec<Affiliated<'s>>,
    pub kind: ElementKind<'s>,
}

#[derive(Debug)]
pub enum ElementKind<'s> {
    Paragraph(Vec<Object<'s>>),
    Comment(String),
    FixedWidth(String),
    HorizontalRule,
    DiarySexp(&'s str),
    Keyword {
        key: String,
        value: &'s str,
    },
    Drawer {
        name: &'s str,
        body: Body<'s>,
    },
    PropertyDrawer(Vec<NodeProperty<'s>>),
    CenterBlock(Body<'s>),
    QuoteBlock(Body<'s>),
    SpecialBlock {
        name: &'s str,
        parameters: Option<&'s str>,
        body: Body<'s>,
    },
    DynamicBlock {
        name: &'s str,
        parameters: Option<&'s str>,
        body: Body<'s>,
    },
    VerseBlock(Vec<Object<'s>>),
    CommentBlock(&'s str),
    ExportBlock {
        backend: Option<String>,
        value: Cow<'s, str>,
    },
    ExampleBlock {
        switches: Switches<'s>,
        value: Cow<'s, str>,
    },
    SrcBlock {
        language: Option<&'s str>,
        switches: Switches<'s>,
        parameters: Option<&'s str>,
        value: Cow<'s, str>,
    },
    LatexEnvironment(&'s str),
    BabelCall {
        value: &'s str,
        call: Option<Call<'s>>,
    },
    Planning(Box<Planning<'s>>),
    Clock {
        timestamp: Option<Box<Timestamp<'s>>>,
        duration: Option<&'s str>,
    },
    InlineTask {
        heading: Heading<'s>,
        body: Option<Body<'s>>,
    },
    Table {
        contents: Table<'s>,
        formulas: Vec<&'s str>,
    },
    PlainList {
        kind: ListKind,
        items: Vec<Item<'s>>,
    },
    FootnoteDefinition {
        label: &'s str,
        body: Body<'s>,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum ListKind {
    Ordered,
    Unordered,
    Descriptive,
}

#[derive(Debug)]
pub struct Item<'s> {
    pub span: Range<usize>,
    pub post_blank: usize,
    pub bullet: &'s str,
    pub counter: Option<Count<'s>>,
    pub checkbox: Option<Checkbox>,
    pub tag: Vec<Object<'s>>,
    pub body: Body<'s>,
}

#[derive(Debug, Clone, Copy)]
pub enum Checkbox {
    On,
    Off,
    Partial,
}

#[derive(Debug)]
pub enum Table<'s> {
    Org(Vec<TableRow<'s>>),
    TableEl(&'s str),
}

#[derive(Debug)]
pub struct TableRow<'s> {
    pub span: Range<usize>,
    pub kind: RowKind<'s>,
}

#[derive(Debug)]
pub enum RowKind<'s> {
    Rule,
    Standard(Vec<TableCell<'s>>),
}

#[derive(Debug)]
pub struct TableCell<'s> {
    pub span: Range<usize>,
    pub contents: Vec<Object<'s>>,
}

#[derive(Debug)]
pub struct Switches<'s> {
    pub raw: Option<&'s str>,
    pub numbering: Option<Numbering<'s>>,
    pub preserve_indent: bool,
    pub retain_labels: bool,
    pub use_labels: bool,
    pub label_format: Option<&'s str>,
}

/// The `-n` or `+n` switch and its start value (default 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Numbering<'s> {
    New { start: Count<'s> },
    Continued { start: Count<'s> },
}

impl Numbering<'_> {
    /// Format Org's `:number-lines` offset, one less than the switch value.
    /// Keeping the start in the tree lets even very large values borrow the source.
    pub fn offset(self) -> impl fmt::Display {
        let (Self::New { start } | Self::Continued { start }) = self;
        fmt::from_fn(move |f| match start {
            Count::Small(n) => write!(f, "{}", i128::from(n) - 1),
            Count::Large(digits) => {
                // Decrement the last nonzero digit, then turn trailing zeros into nines.
                let significant = digits.trim_end_matches('0');
                if significant != "1" {
                    let (prefix, last) = significant.split_at(significant.len() - 1);
                    write!(f, "{prefix}{}", last.as_bytes()[0] - b'1')?;
                }
                for _ in significant.len()..digits.len() {
                    f.write_str("9")?;
                }
                Ok(())
            }
        })
    }
}

#[derive(Debug)]
pub struct Call<'s> {
    pub name: &'s str,
    pub inside_header: Option<&'s str>,
    pub arguments: &'s str,
    pub end_header: Option<&'s str>,
}

#[derive(Debug)]
pub struct Body<'s> {
    pub span: Option<Range<usize>>,
    pub pre_blank: usize,
    pub elements: Vec<Element<'s>>,
}

#[derive(Debug)]
pub struct NodeProperty<'s> {
    pub span: Range<usize>,
    pub key: &'s str,
    pub value: &'s str,
}

#[derive(Debug)]
pub struct Affiliated<'s> {
    pub span: Range<usize>,
    pub kind: AffiliatedKind<'s>,
}

#[derive(Debug)]
pub enum AffiliatedKind<'s> {
    Caption {
        long: Vec<Object<'s>>,
        short: Vec<Object<'s>>,
    },
    Attribute {
        backend: &'s str,
        value: &'s str,
    },
    Name(&'s str),
    Header(&'s str),
    Plot(&'s str),
    Results {
        hash: Option<&'s str>,
        value: &'s str,
    },
}

#[derive(Debug)]
pub struct Object<'s> {
    pub span: Range<usize>,
    /// Horizontal whitespace consumed after the object, included in `span`.
    pub post_blank: usize,
    pub kind: ObjectKind<'s>,
}

#[derive(Debug)]
pub enum ObjectKind<'s> {
    Text(&'s str),
    Bold(Vec<Object<'s>>),
    Italic(Vec<Object<'s>>),
    StrikeThrough(Vec<Object<'s>>),
    Underline(Vec<Object<'s>>),
    Verbatim(&'s str),
    Code(&'s str),
    Subscript(Vec<Object<'s>>),
    Superscript(Vec<Object<'s>>),
    LineBreak,
    StatisticsCookie(&'s str),
    Target(&'s str),
    RadioTarget {
        value: &'s str,
        contents: Vec<Object<'s>>,
    },
    Link(Box<Link<'s>>),
    FootnoteReference {
        label: Option<&'s str>,
        definition: Option<Vec<Object<'s>>>,
    },
    Citation {
        style: Option<&'s str>,
        prefix: Vec<Object<'s>>,
        contents: Vec<Object<'s>>,
        suffix: Vec<Object<'s>>,
    },
    CitationReference {
        key: &'s str,
        prefix: Vec<Object<'s>>,
        suffix: Vec<Object<'s>>,
    },
    Macro {
        name: &'s str,
        args: Vec<String>,
    },
    ExportSnippet {
        backend: &'s str,
        value: &'s str,
    },
    Entity {
        name: &'s str,
        braces: bool,
    },
    Timestamp(Box<Timestamp<'s>>),
    LatexFragment(&'s str),
    InlineBabelCall(Call<'s>),
    InlineSrcBlock {
        language: &'s str,
        headers: Option<&'s str>,
        value: &'s str,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkFormat {
    Bracket,
    Plain,
    Angle,
}

#[derive(Debug)]
pub struct Link<'s> {
    pub format: LinkFormat,
    /// Protocol name or Org's inferred type, such as `fuzzy` or `custom-id`.
    pub kind: Cow<'s, str>,
    pub explicit_type: bool,
    pub raw: Cow<'s, str>,
    pub path: Cow<'s, str>,
    pub application: Option<Cow<'s, str>>,
    pub search_option: Option<Cow<'s, str>>,
    pub contents: Vec<Object<'s>>,
}
