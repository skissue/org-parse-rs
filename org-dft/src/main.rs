//! Check each Org file (or one document on stdin) against the same Emacs worker.

mod compare;
#[cfg(test)]
mod tests;

use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, Command, ExitCode, Stdio};
use std::{env, fs};

use compare::Failure;
use serde_json::{Value, json};

fn start_worker() -> io::Result<Child> {
    let emacs = env::var_os("EMACS").unwrap_or_else(|| "org-emacs".into());
    let scripts = concat!(env!("CARGO_MANIFEST_DIR"), "/emacs");
    Command::new(&emacs)
        .args(["-Q", "--batch", "-L", scripts, "-l"])
        .arg(format!("{scripts}/worker.el"))
        .args(["-f", "org-dft-worker"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| io::Error::new(e.kind(), format!("Could not start {emacs:?}: {e}")))
}

fn main() -> io::Result<ExitCode> {
    let mut worker = start_worker()?;
    let result = check_documents(&mut worker);
    if result.is_err() {
        let _ = worker.kill();
    }
    let status = worker.wait()?;
    let code = result?;
    if !status.success() {
        return Err(io::Error::other(format!("Emacs exited with {status}")));
    }
    Ok(code)
}

fn check_documents(worker: &mut Child) -> io::Result<ExitCode> {
    let mut requests = worker.stdin.take().unwrap();
    let mut replies = BufReader::new(worker.stdout.take().unwrap());
    let mut paths: Vec<_> = env::args_os().skip(1).collect();
    if paths.is_empty() {
        paths.push("-".into());
    }

    let mut out = io::stdout().lock();
    let mut code = ExitCode::SUCCESS;
    for (id, path) in paths.into_iter().enumerate() {
        let text = if path == "-" {
            io::read_to_string(io::stdin())?
        } else {
            fs::read_to_string(&path)?
        };
        writeln!(requests, "{}", json!({ "id": id, "text": text }))?;

        let mut line = String::new();
        replies.read_line(&mut line)?;
        if !line.ends_with('\n') {
            return Err(io::Error::other(
                "Emacs closed stdout before a complete reply",
            ));
        }
        let reply: Value = serde_json::from_str(&line)?;
        if reply["id"] != id {
            return Err(io::Error::other(format!("Expected reply {id} from Emacs")));
        }
        if !check(&mut out, &path.to_string_lossy(), &text, &reply)? {
            code = ExitCode::FAILURE;
        }
    }
    Ok(code)
}

fn check(out: &mut impl Write, label: &str, text: &str, reply: &Value) -> io::Result<bool> {
    if let Some(error) = reply.get("error") {
        writeln!(out, "reference error\t{label}: {error}")?;
        return Ok(false);
    }
    let reference = &reply["ok"];
    let doc = org_parser_rs::parse(text);
    match compare::compare(&doc, reference) {
        Ok(()) => {
            writeln!(out, "ok\t{label}")?;
            return Ok(true);
        }
        Err(Failure::Mismatch(why)) => {
            writeln!(out, "mismatch\t{label}: {why}")?;
            writeln!(out, "Emacs:\n{reference:#}\nRust:\n{doc:#?}")?;
        }
        Err(Failure::Incomplete(why)) => writeln!(out, "incomplete\t{label}: {why}")?,
        Err(Failure::Invalid(why)) => writeln!(out, "invalid export\t{label}: {why}")?,
    }
    Ok(false)
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn worker_handles_crlf_and_recovers_after_malformed_input() -> io::Result<()> {
    let mut worker = start_worker()?;
    let mut stdin = worker.stdin.take().unwrap();
    writeln!(stdin, "{}\r", json!({"id": 7, "text": ""}))?;
    writeln!(stdin, "{{\r")?;
    writeln!(stdin, "{}", json!({"id": 8, "text": "Café"}))?;
    drop(stdin);

    let output = worker.wait_with_output()?;
    assert!(output.status.success());
    let replies: Vec<Value> = output
        .stdout
        .lines()
        .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
        .collect();
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["id"], 7);
    assert_eq!(replies[0]["ok"]["nodes"][0]["kind"], "org-data");
    assert!(replies[1]["id"].is_null());
    assert!(replies[1]["error"].is_object());
    assert_eq!(replies[2]["id"], 8);
    assert_eq!(replies[2]["ok"]["nodes"][3]["text"], "Café");
    Ok(())
}
