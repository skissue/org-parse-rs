use std::env;
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

/// A single serial connection to the batch Org parser.
pub struct Worker {
    requests: ChildStdin,
    replies: BufReader<ChildStdout>,
}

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

/// Run a batch with one Emacs process, then close its pipes and check its exit status.
pub fn with_worker<T>(run: impl FnOnce(&mut Worker) -> io::Result<T>) -> io::Result<T> {
    let mut child = start_worker()?;
    let result = run(&mut Worker {
        requests: child.stdin.take().unwrap(),
        replies: BufReader::new(child.stdout.take().unwrap()),
    });
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    let value = result?;
    if !status.success() {
        return Err(io::Error::other(format!("Emacs exited with {status}")));
    }
    Ok(value)
}

impl Worker {
    /// Return the full reply, including any Org error. Transport errors end the batch.
    pub fn request(&mut self, id: usize, text: &str) -> io::Result<Value> {
        writeln!(self.requests, "{}", json!({ "id": id, "text": text }))?;

        let mut line = String::new();
        self.replies.read_line(&mut line)?;
        if !line.ends_with('\n') {
            return Err(io::Error::other(
                "Emacs closed stdout before a complete reply",
            ));
        }
        let reply: Value = serde_json::from_str(&line)?;
        if reply["id"] != id {
            return Err(io::Error::other(format!("Expected reply {id} from Emacs")));
        }
        Ok(reply)
    }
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
