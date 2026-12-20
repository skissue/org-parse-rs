//! Walk only the semantic edges of the export. The native projection gives
//! each node its Org property names, with nested values in place of IDs.

mod project;

use std::collections::HashSet;

use org_parser_rs::Document;
use serde_json::Value;

use Failure::{Incomplete, Invalid, Mismatch};

#[derive(Debug)]
pub enum Failure {
    Mismatch(String),
    Incomplete(String),
    Invalid(String),
}

/// Compare a parsed document with the exported tree in a worker reply's `ok` field.
pub fn compare(doc: &Document<'_>, tree: &Value) -> Result<(), Failure> {
    let mut check = Check {
        nodes: array(&tree["nodes"], "nodes")?,
        shared: array(&tree["shared"], "shared")?,
        offsets: doc
            .source
            .char_indices()
            .map(|(i, _)| i)
            .chain([doc.source.len()])
            .collect(),
        incomplete: None,
    };
    check.node(&tree["root"], &project::document(doc), "org-data")?;
    match check.incomplete {
        Some(why) => Err(Incomplete(why)),
        None => Ok(()),
    }
}

struct Check<'a> {
    nodes: &'a [Value],
    shared: &'a [Value],
    offsets: Vec<usize>,
    incomplete: Option<String>,
}

fn array<'a>(value: &'a Value, name: &str) -> Result<&'a [Value], Failure> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| Invalid(format!("expected array for {name}")))
}

fn index(id: &Value) -> Result<usize, Failure> {
    id.as_u64()
        .and_then(|n| n.try_into().ok())
        .ok_or_else(|| Invalid(format!("invalid index {id}")))
}

fn equal(org: &Value, rust: &Value, path: &str) -> Result<(), Failure> {
    if org != rust {
        return Err(Mismatch(format!("{path}: Emacs {org}, Rust {rust}")));
    }
    Ok(())
}

// Org adds these properties only when the corresponding syntax is present.
fn optional(kind: &Value, name: &str) -> bool {
    match name {
        ":closed" | ":scheduled" | ":deadline" => kind == "headline" || kind == "inlinetask",
        ":prefix" | ":suffix" | ":diary-sexp" => true,
        _ => name.starts_with(":repeater-") || name.starts_with(":warning-"),
    }
}

fn affiliated(name: &str) -> bool {
    matches!(
        name,
        ":caption" | ":name" | ":header" | ":plot" | ":results"
    ) || name.starts_with(":attr_")
}

impl Check<'_> {
    fn node(&mut self, id: &Value, rust: &Value, path: &str) -> Result<(), Failure> {
        let org = self
            .nodes
            .get(index(id)?)
            .filter(|n| n["id"] == *id)
            .ok_or_else(|| Invalid(format!("{path}: invalid node {id}")))?;
        if rust.get("kind").is_none() {
            return Err(Mismatch(format!("{path}: Emacs node {id}, Rust {rust}")));
        }
        equal(&org["kind"], &rust["kind"], &format!("{path}.kind"))?;
        equal(&org["text"], &rust["text"], &format!("{path}.text"))?;

        let mut seen = HashSet::new();
        let mut affiliation = 0;
        for pair in array(&org["props"], "props")? {
            let [Value::String(name), value] = array(pair, "property")? else {
                return Err(Invalid(format!("{path}: malformed property {pair}")));
            };
            let name = name.as_str();
            if !name.starts_with(':') {
                return Err(Invalid(format!("{path}: invalid property {name}")));
            }
            if !seen.insert(name) {
                self.incomplete
                    .get_or_insert_with(|| format!("duplicate {path}{name}"));
                continue;
            }
            let Some(expected) = rust.get(name) else {
                self.extra(&org["kind"], name, value, path)?;
                continue;
            };
            if affiliated(name) && rust.get("affiliated").is_some() {
                equal(
                    &pair[0],
                    &rust["affiliated"][affiliation],
                    &format!("{path}.affiliated[{affiliation}]"),
                )?;
                affiliation += 1;
            }
            let path = format!("{path}{name}");
            match name {
                ":begin" | ":end" | ":contents-begin" | ":contents-end" | ":post-affiliated"
                    if !value.is_null() =>
                {
                    let offset = index(value)?
                        .checked_sub(1)
                        .and_then(|i| self.offsets.get(i))
                        .ok_or_else(|| {
                            Invalid(format!("{path}: invalid character position {value}"))
                        })?;
                    equal(&Value::from(*offset), expected, &path)?;
                }
                // Org's switch predicates can return a match offset, even 0.
                ":preserve-indent" | ":retain-labels" | ":use-labels" if value.is_number() => {
                    equal(&Value::Bool(true), expected, &path)?;
                }
                _ => self.property(value, expected, &path)?,
            }
        }
        for (name, expected) in rust.as_object().unwrap() {
            if !name.starts_with(':') || seen.contains(name.as_str()) {
                continue;
            }
            if expected.is_null() {
                if optional(&org["kind"], name) {
                    continue;
                }
                return Err(Invalid(format!("{path}: missing property {name}")));
            }
            return Err(Mismatch(format!(
                "{path}{name}: absent in Emacs, Rust {expected}"
            )));
        }
        self.sequence(
            array(&org["children"], "children")?,
            &rust["children"],
            &format!("{path}.children"),
            Self::node,
        )
    }

    fn extra(
        &mut self,
        kind: &Value,
        name: &str,
        value: &Value,
        path: &str,
    ) -> Result<(), Failure> {
        match name {
            // Back-edges, parser bookkeeping, and the list scanner's repeated
            // index. Ownership is checked by slot and order.
            ":parent"
            | ":buffer"
            | ":mode"
            | ":granularity"
            | ":cached"
            | ":deferred"
            | ":org-element--cache-sync-key"
            | ":robust-begin"
            | ":robust-end"
            | ":structure"
            | ":secondary" => return Ok(()),
            ":true-level" if value.is_null() => return Ok(()),
            ":scheduled" | ":closed" | ":deadline" => (),
            _ if affiliated(name) => (),
            _ => {
                self.incomplete
                    .get_or_insert_with(|| format!("unsupported {kind} property {name} at {path}"));
                return Ok(());
            }
        }
        Err(Mismatch(format!(
            "{path}{name}: Emacs {value}, absent in Rust"
        )))
    }

    fn property(&mut self, value: &Value, rust: &Value, path: &str) -> Result<(), Failure> {
        let value = if let Some(id) = value.get("shared") {
            self.shared
                .get(index(id)?)
                .filter(|v| v.is_array())
                .ok_or_else(|| Invalid(format!("{path}: invalid shared array {id}")))?
        } else {
            value
        };
        if let Some(id) = value.get("ref") {
            self.node(id, rust, path)
        } else if let Some(list) = value.as_array()
            && rust.is_array()
        {
            self.sequence(list, rust, path, Self::property)
        } else if value.get("opaque").is_some() {
            self.incomplete
                .get_or_insert_with(|| format!("opaque value at {path}"));
            Ok(())
        } else {
            equal(value, rust, path)
        }
    }

    fn sequence(
        &mut self,
        org: &[Value],
        rust: &Value,
        path: &str,
        compare: fn(&mut Self, &Value, &Value, &str) -> Result<(), Failure>,
    ) -> Result<(), Failure> {
        let rust = rust.as_array().unwrap();
        if org.len() != rust.len() {
            return Err(Mismatch(format!(
                "{path}: Emacs {} entries, Rust {}",
                org.len(),
                rust.len()
            )));
        }
        for (i, (value, expected)) in org.iter().zip(rust).enumerate() {
            compare(self, value, expected, &format!("{path}[{i}]"))?;
        }
        Ok(())
    }
}
