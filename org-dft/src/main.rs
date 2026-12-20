//! Check each Org file (or one document on stdin) against the same Emacs worker.

use std::io::{self, Write};
use std::process::ExitCode;
use std::{env, fs};

fn main() -> io::Result<ExitCode> {
    org_dft::with_worker(check_documents)
}

fn check_documents(worker: &mut org_dft::Worker) -> io::Result<ExitCode> {
    let mut paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.is_empty() {
        paths.push("-".into());
    }

    let mut out = io::stdout().lock();
    let mut code = ExitCode::SUCCESS;
    for (id, path) in paths.into_iter().enumerate() {
        let input = if path == "-" {
            io::read_to_string(io::stdin())
        } else {
            fs::read_to_string(&path)
        };
        let label = path.to_string_lossy();
        let text = match input {
            Ok(text) => text,
            Err(error) => {
                writeln!(out, "input error\t{label}: {error}")?;
                code = ExitCode::FAILURE;
                continue;
            }
        };
        let doc = match org_parser_rs::try_parse(&text) {
            Ok(doc) => doc,
            Err(error) => {
                writeln!(out, "skipped\t{label}: {error}")?;
                code = ExitCode::FAILURE;
                continue;
            }
        };
        let reply = worker.request(id, &text)?;
        if !org_dft::check(&mut out, &label, &doc, &reply)? {
            code = ExitCode::FAILURE;
        }
    }
    Ok(code)
}
