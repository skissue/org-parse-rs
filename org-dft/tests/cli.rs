use std::io::Write;
use std::process::{Command, Stdio};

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

fn check_stdin(input: &str) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_org-dft"))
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
    let output = child.wait_with_output().unwrap();
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "ok\t-\n");
    assert!(output.status.success());
}
