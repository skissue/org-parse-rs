//! Export one Org document: cargo run -q -p org-html-demo -- notes.org > notes.html

use std::io::{self, Write};
use std::{env, fs, path::PathBuf, process::ExitCode};

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let (Some(path), None) = (args.next(), args.next()) else {
        eprintln!("Usage: org-html-demo FILE.org");
        return ExitCode::FAILURE;
    };
    let path = PathBuf::from(path);
    let html = match fs::read_to_string(&path)
        .and_then(|source| org_html_demo::export_html(&source).map_err(io::Error::other))
    {
        Ok(html) => html,
        Err(error) => {
            eprintln!("org-html-demo: {}: {error}", path.display());
            return ExitCode::FAILURE;
        }
    };
    if let Err(error) = io::stdout().lock().write_all(html.as_bytes()) {
        eprintln!("org-html-demo: stdout: {error}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
