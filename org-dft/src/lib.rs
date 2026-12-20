//! Compare a Rust parse with the full tree exported by Org.

mod compare;
#[cfg(test)]
mod tests;
mod worker;

use std::io::{self, Write};

pub use compare::{Failure, compare};
use org_parser_rs::Document;
use serde_json::Value;
pub use worker::{Worker, with_worker};

/// Compare a parsed document with one worker reply and write the report.
/// Returns `true` only for a complete match.
pub fn check(
    out: &mut impl Write,
    label: &str,
    doc: &Document<'_>,
    reply: &Value,
) -> io::Result<bool> {
    if let Some(error) = reply.get("error") {
        writeln!(out, "reference error\t{label}: {error}")?;
        return Ok(false);
    }
    let reference = &reply["ok"];
    match compare(doc, reference) {
        Ok(()) => {
            writeln!(out, "ok\t{label}")?;
            return Ok(true);
        }
        Err(Failure::Mismatch(why)) => write_mismatch(out, label, &why, doc, reference)?,
        Err(Failure::Incomplete(why)) => writeln!(out, "incomplete\t{label}: {why}")?,
        Err(Failure::Invalid(why)) => writeln!(out, "invalid export\t{label}: {why}")?,
    }
    Ok(false)
}

/// Write the first difference and both trees without repeating the comparison.
pub fn write_mismatch(
    out: &mut impl Write,
    label: &str,
    why: &str,
    doc: &Document<'_>,
    reference: &Value,
) -> io::Result<()> {
    writeln!(out, "mismatch\t{label}: {why}")?;
    writeln!(out, "Emacs:\n{reference:#}\nRust:\n{doc:#?}")
}
