use std::io::Write;
use std::process::{Command, Output, Stdio};

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn groups_additive_drawer_properties_on_their_owner() {
    check_stdin(concat!(
        ":PROPERTIES:\n:header-args+: a\n:HEADER-ARGS+: b\n:END:\n",
        "* H\n:PROPERTIES:\n:Foo+: one\n:BAR+: solo\n:FOO+: two\n:foo+: three\n:END:\n",
    ));
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn drawer_keys_follow_emacs_upcase() {
    check_stdin(concat!(
        "* H\n:PROPERTIES:\n",
        ":kapı+: one\n:kapi+: two\n:KAPı+: three\n",
        ":ſ: long\n:s: short\n",
        ":straße+: a\n:STRASSE+: b\n:END:\n",
    ));
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn distinguishes_empty_babel_headers_from_absent_ones() {
    check_stdin("#+CALL: test[]()\n#+CALL: test()\ncall_test[]() call_test()\n");
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn category_prefix_can_be_part_of_a_longer_keyword() {
    check_stdin("#+CATEGORY: first\n#+category:foo:bar\n#+CATEGORYX: unrelated\n");
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn compares_star_counts_and_effective_levels() {
    check_stdin("#+STARTUP: odd\n**** Four\n***** Five\n*************** Deep\n");
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn fnlocal_applies_to_footnote_headings_across_the_document() {
    check_stdin(concat!(
        "* Footnotes\n* Settings\n",
        "#+begin_quote\n#+startup: showall\tFNLOCAL fnplain\n#+end_quote\n",
        "** Footnotes\n",
    ));
    check_stdin(concat!(
        "#+STARTUP: fnlocality\n",
        "#+begin_example\n#+STARTUP: fnlocal\n#+end_example\n* Footnotes\n",
    ));
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn compares_heading_times_separately_from_planning_elements() {
    check_stdin("* A\nscheduled: <2026-01-01>\n* B\nSCHEDULED: <2026-01-02 +1M>\n");
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn compares_unbounded_counts_and_signed_block_offsets() {
    let digits = "9".repeat(310);
    check_stdin(&format!(
        "<2026-01-01 ++18446744073709551616d/18446744073709551617m --{digits}w>\n\n\
         1. [@000{digits}] [X] item\n\n\
         #+begin_src text -n 0\nx\n#+end_src\n\
         #+begin_example +n {digits}000\nx\n#+end_example\n"
    ));
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn checks_stdin_with_the_rust_parser() {
    check_stdin(concat!(
        "# comment\n\n:PROPERTIES:\n:Detached: yes\n:END:\n",
        "*************** Empty\n\n*************** END\n",
        "* TODO /Café/ :errands:\n",
        "SCHEDULED: <2026-01-02 Fri 09:00-10:00 ++2w/3m --1d>\n",
        ":PROPERTIES:\n:ID: a\n:ID: b\n:END:\n",
        "#+CAPTION[~short~]: *long*\n#+ATTR_HTML: one\n#+LABEL: n\n#+attr_html: two\n#+NAME: m\n",
        "#+begin_src sh -n 12 -i\necho hi\n#+end_src\n",
        "- [-] /item/ :: [[file:notes.org::24][description]]\n",
        "- [X] note :: [cite:see; @paper p. 2;also]\n\n",
        "| α | |\n|---+---|\n",
        "* TODO\n* :tag:\n",
    ));
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn reports_unreadable_inputs_and_continues_the_batch() {
    // A directory cannot be read as an Org file, even when running as root.
    let output = run(&["-", ".", "-"], "* First\n");
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8(output.stdout).unwrap();
    let mut lines = stdout.lines();
    assert_eq!(lines.next(), Some("ok\t-"));
    assert!(lines.next().unwrap().starts_with("input error\t.: "));
    assert_eq!(lines.next(), Some("ok\t-"));
    assert_eq!(lines.next(), None);
}

#[test]
#[ignore = "requires org-emacs from nix-shell"]
fn skips_excessive_depth_and_continues_the_batch() {
    let limit = org_parser_rs::Config::default().max_headline_depth;
    let text: String = (1..=limit + 1)
        .map(|n| format!("{} H\n", "*".repeat(n)))
        .collect();
    let reason = org_parser_rs::ParseError::HeadlineDepthExceeded { limit };
    // The second read of stdin at EOF is an empty, valid document.
    let output = run(&["-", "-"], &text);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!("skipped\t-: {reason}\nok\t-\n")
    );
}

fn check_stdin(input: &str) {
    let output = run(&[], input);
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "ok\t-\n");
    assert!(output.status.success());
}

fn run(paths: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_org-dft"))
        .args(paths)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}
