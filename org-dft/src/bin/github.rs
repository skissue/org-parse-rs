//! Compare random public Org documents with Emacs and save only mismatches.

use std::collections::HashSet;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, fs, io, thread};

use org_dft::{Failure, Worker};
use serde_json::Value;

const USAGE: &str = "Usage: github OUTPUT_DIR [--count N]

Compare N unique downloads against Org 9.8.13, or omit --count to run until search is exhausted.
Requires authenticated gh and org-emacs. Mismatches go in OUTPUT_DIR/<blob-sha>/.";

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let mut directory = None;
    let mut limit = None;
    let usage = || {
        eprintln!("{USAGE}");
        ExitCode::FAILURE
    };
    while let Some(arg) = args.next() {
        if arg == "--help" || arg == "-h" {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        } else if arg == "--count" && limit.is_none() {
            limit = args.next().and_then(|n| n.to_str()?.parse().ok());
            if limit.is_none() {
                return usage();
            }
        } else if directory.is_none()
            && !arg.as_encoded_bytes().starts_with(b"-")
            && !arg.is_empty()
        {
            directory = Some(arg);
        } else {
            return usage();
        }
    }
    let Some(directory) = directory else {
        return usage();
    };
    if let Err(e) = fs::create_dir_all(&directory) {
        eprintln!("Cannot create {directory:?}: {e}");
        return ExitCode::FAILURE;
    }
    if limit == Some(0) {
        return ExitCode::SUCCESS;
    }
    match org_dft::with_worker(|worker| sample(worker, Path::new(&directory), limit)) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("GitHub DFT failed: {e}");
            ExitCode::FAILURE
        }
    }
}

const MAX_BYTES: usize = 384 * 1024 - 1;

fn sample(worker: &mut Worker, directory: &Path, limit: Option<usize>) -> io::Result<ExitCode> {
    // Start with roughly logarithmic size bands so short runs can hit both
    // tiny examples and long manuals. Draw pages without replacement.
    let mut pending = Vec::new();
    let mut lo = 1;
    let mut hi = fastrand::usize(512..1024);
    while lo <= MAX_BYTES {
        pending.push((lo, hi, 1));
        lo = hi + 1;
        hi = (hi * 2).min(MAX_BYTES);
    }

    let mut seen = HashSet::new();
    let mut downloaded = 0;
    let mut download_errors = 0;
    let mut matched = 0;
    let mut mismatches = 0;
    let mut incomplete = 0;
    let mut invalid = 0;
    let mut reference_errors = 0;
    let mut skipped = 0;
    while !pending.is_empty() && limit != Some(downloaded) {
        for item in search(&mut pending)? {
            if limit == Some(downloaded) {
                break;
            }
            let Some((repo, sha)) = public_blob(&item) else {
                continue;
            };
            if !seen.insert(sha.to_owned()) {
                continue;
            }
            let text = match download(repo, sha) {
                Ok(text) => text,
                Err(e) => {
                    eprintln!("Skipping {sha}: {e}");
                    download_errors += 1;
                    continue;
                }
            };
            let id = downloaded;
            downloaded += 1;
            let doc = match org_parser_rs::try_parse(&text) {
                Ok(doc) => doc,
                Err(e) => {
                    println!("skipped\t{sha}: {e}");
                    skipped += 1;
                    continue;
                }
            };
            let reply = worker.request(id, &text)?;
            if reply.get("error").is_some() {
                println!("reference error\t{sha}");
                reference_errors += 1;
                continue;
            }
            let reference = &reply["ok"];
            match org_dft::compare(&doc, reference) {
                Ok(()) => {
                    println!("ok\t{sha}");
                    matched += 1;
                }
                Err(Failure::Incomplete(_)) => {
                    println!("incomplete\t{sha}");
                    incomplete += 1;
                }
                Err(Failure::Invalid(_)) => {
                    println!("invalid export\t{sha}");
                    invalid += 1;
                }
                Err(Failure::Mismatch(why)) => {
                    let dir = directory.join(sha);
                    fs::create_dir_all(&dir)?;
                    fs::write(dir.join("input.org"), &text)?;
                    let source = match item["html_url"].as_str() {
                        Some(url) => format!("{url}\n"),
                        None => format!("https://api.github.com/repos/{repo}/git/blobs/{sha}\n"),
                    };
                    fs::write(dir.join("source.txt"), source)?;
                    let mut report = BufWriter::new(fs::File::create(dir.join("report.txt"))?);
                    org_dft::write_mismatch(&mut report, sha, &why, &doc, reference)?;
                    report.flush()?;
                    println!("mismatch\t{}", dir.display());
                    mismatches += 1;
                }
            }
        }
    }
    eprintln!(
        "Downloaded {downloaded}: {matched} ok, {mismatches} mismatched, {skipped} skipped, \
        {incomplete} incomplete, {invalid} invalid exports. \
        Errors: {reference_errors} reference, {download_errors} download."
    );
    Ok(if matched == downloaded && download_errors == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn search(pending: &mut Vec<(usize, usize, u64)>) -> io::Result<Vec<Value>> {
    let (lo, hi, page) = pending.swap_remove(fastrand::usize(..pending.len()));
    let query = format!("q=org in:path extension:org size:{lo}..{hi}");
    let page_arg = format!("page={page}");
    let body = api(&[
        "search/code",
        "-X",
        "GET",
        "-f",
        &query,
        "-f",
        "per_page=100",
        "-f",
        &page_arg,
    ])?;
    let mut result: Value = serde_json::from_slice(&body)?;
    let total = result["total_count"]
        .as_u64()
        .ok_or_else(|| io::Error::other("missing total_count"))?;
    if page == 1 {
        // GitHub exposes only the first 1,000 hits per query. Split busy
        // bands instead of cycling through those same hits indefinitely.
        if (total > 1000 || result["incomplete_results"] == true) && lo < hi {
            let mid = lo.midpoint(hi);
            pending.extend([(lo, mid, 1), (mid + 1, hi, 1)]);
        } else {
            pending.extend((2..=total.min(1000).div_ceil(100)).map(|n| (lo, hi, n)));
        }
    }
    let Value::Array(mut items) = result["items"].take() else {
        return Err(io::Error::other("missing search items"));
    };
    fastrand::shuffle(&mut items);
    Ok(items)
}

fn public_blob(item: &Value) -> Option<(&str, &str)> {
    let repo = &item["repository"];
    let name = item["name"].as_str()?;
    let sha = item["sha"].as_str()?;
    if repo["private"] != false
        || !name.to_ascii_lowercase().ends_with(".org")
        || sha.len() != 40
        || !sha.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    Some((repo["full_name"].as_str()?, sha))
}

fn download(repo: &str, sha: &str) -> io::Result<String> {
    let path = format!("repos/{repo}/git/blobs/{sha}");
    let body = api(&[&path, "-H", "Accept: application/vnd.github.raw+json"])?;
    let text = String::from_utf8(body).map_err(|e| io::Error::other(e.utf8_error()))?;
    if text.is_empty()
        || text.len() > MAX_BYTES
        || text.contains('\0')
        || text.starts_with("version https://git-lfs.github.com/spec/v1")
    {
        return Err(io::Error::other(
            "empty, oversized, binary or Git LFS pointer",
        ));
    }
    Ok(text)
}

fn api(args: &[&str]) -> io::Result<Vec<u8>> {
    let mut attempt = 0;
    loop {
        let output = Command::new("gh")
            .args(["api", "--hostname", "github.com", "--include"])
            .args(args)
            .output()?;
        let mut body = output.stdout;
        let stderr = String::from_utf8_lossy(&output.stderr);
        let error = || io::Error::other(format!("gh ({}): {}", output.status, stderr.trim()));
        let end = body
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or_else(error)?;
        if output.status.success() {
            body.drain(..end + 4);
            return Ok(body);
        }
        let headers = String::from_utf8_lossy(&body[..end]);
        let number = |key: &str| {
            headers.lines().find_map(|line| {
                let (name, value) = line.split_once(':')?;
                if name.eq_ignore_ascii_case(key) {
                    value.trim().parse::<u64>().ok()
                } else {
                    None
                }
            })
        };
        if attempt == 3 {
            return Err(error());
        }
        let status = headers.split_whitespace().nth(1).ok_or_else(error)?;
        let wait = match status {
            _ if let Some(seconds) = number("retry-after") => seconds,
            "403" | "429" if number("x-ratelimit-remaining") == Some(0) => {
                let reset = number("x-ratelimit-reset").ok_or_else(error)?;
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_secs();
                reset.saturating_sub(now) + 1
            }
            "429" => 60 << attempt,
            "403" if stderr.contains("rate limit") => 60 << attempt,
            "500" | "502" | "503" | "504" => 1 << attempt,
            _ => return Err(error()),
        };
        eprintln!("GitHub HTTP {status}, retrying in {wait}s");
        thread::sleep(Duration::from_secs(wait));
        attempt += 1;
    }
}
