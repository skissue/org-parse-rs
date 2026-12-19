//! Parse complete Org documents into a tree borrowing the original source.
//! Spans are half-open UTF-8 byte ranges into [`Document::source`].

mod ast;
mod time;

pub use ast::*;
pub use time::*;
