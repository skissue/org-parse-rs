#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

#[test]
fn requires_an_output_directory_even_for_zero_downloads() {
    let output = Command::new(env!("CARGO_BIN_EXE_github"))
        .args(["--count", "0"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("OUTPUT_DIR")
    );
}

#[test]
fn checks_unique_public_documents_and_saves_only_mismatches() {
    let root =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("github-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let gh = root.join("gh");
    // Repeat the same hits in every size band. The second document is only
    // reachable via pagination, and neither document should be fetched twice.
    fs::write(&gh, r#"#!/bin/sh
printf 'HTTP/2.0 200 OK\nContent-Type: text/plain\r\n\r\n'
case "$*" in
  *search/code*page=2)
    echo '{"total_count":101,"items":[
      {"repository":{"private":false,"full_name":"org/docs"},"name":"b.ORG","sha":"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]}' ;;
  *search/code*)
    echo '{"total_count":101,"items":[
      {"repository":{"private":true,"full_name":"org/private"},"name":"a.org","sha":"cccccccccccccccccccccccccccccccccccccccc"},
      {"repository":{"private":false,"full_name":"org/docs"},"name":"a.org","sha":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa","html_url":"https://github.com/org/docs/blob/rev/a.org"}]}' ;;
  *repos/org/docs/git/blobs/aaa*) echo blob >> calls; printf '* Café\r\n' ;;
  *repos/org/docs/git/blobs/bbb*) echo blob >> calls; printf '\n' ;;
  *) echo unexpected >> calls; exit 1 ;;
esac
"#).unwrap();
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).unwrap();

    // Export a blank line for both requests. Only the first should disagree.
    let emacs = root.join("emacs");
    fs::write(&emacs, r#"#!/bin/sh
id=0
while IFS= read -r request; do
  echo "$id" >> requests
  printf '{"id":%s,"ok":{"root":0,"shared":[],"nodes":[{"id":0,"kind":"org-data","props":[[":begin",1],[":end",2],[":contents-begin",2],[":contents-end",2],[":post-affiliated",1],[":pre-blank",1],[":post-blank",0],[":path",null],[":CATEGORY",null]],"children":[]}]}}\n' "$id"
  id=$((id+1))
done
"#).unwrap();
    fs::set_permissions(&emacs, fs::Permissions::from_mode(0o755)).unwrap();

    for (args, count) in [(&["--count", "1"][..], 1), (&[][..], 2)] {
        fs::write(root.join("calls"), "").unwrap();
        fs::write(root.join("requests"), "").unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_github"))
            .current_dir(&root)
            .env("PATH", &root)
            .env("EMACS", &emacs)
            .arg("failures")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(
            fs::read_to_string(root.join("calls")).unwrap(),
            "blob\n".repeat(count)
        );
        assert_eq!(
            fs::read_to_string(root.join("requests")).unwrap(),
            if count == 1 { "0\n" } else { "0\n1\n" }
        );
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert_eq!(stdout.matches("mismatch\t").count(), 1);
        assert_eq!(stdout.matches("ok\t").count(), count - 1);
        assert!(!stdout.contains("Café"));
        let failures = root.join("failures");
        assert_eq!(fs::read_dir(&failures).unwrap().count(), 1);
        let saved = failures.join("a".repeat(40));
        assert_eq!(
            fs::read_to_string(saved.join("input.org")).unwrap(),
            "* Café\r\n"
        );
        assert_eq!(
            fs::read_to_string(saved.join("source.txt")).unwrap().trim(),
            "https://github.com/org/docs/blob/rev/a.org"
        );
        let report = fs::read_to_string(saved.join("report.txt")).unwrap();
        assert!(report.contains("org-data:end"));
        assert!(report.contains("Emacs:\n"));
        assert!(report.contains("Rust:\n"));
    }
    fs::remove_dir_all(root).unwrap();
}
