use std::{env, fs, process, process::Command};

#[test]
fn exports_a_document_to_stdout() {
    let output = Command::new(env!("CARGO_BIN_EXE_org-html-demo"))
        .arg("tests/example.org")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let html = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        html,
        r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Café &amp; &lt;tea&gt;</title></head>
<body>
<h1>Café &amp; &lt;tea&gt;</h1>
<p>Before <strong>bold <em>inside</em></strong> and <code>x &lt; y</code>.
</p>
<h2>A <em>heading</em></h2>
<blockquote>
<ul>
<li><p>First
</p>
<ol>
<li><p>Nested
</p>
</li>
</ol>
</li>
<li><p>Last
</p>
</li>
</ul>
</blockquote>
<h3>Links</h3>
<p><a href="https://example.org/?a=1&amp;b=&quot;two&quot;">See <strong>this</strong></a> now.
</p>
<table>
<tr><td>Name</td><td>Value</td></tr>
<tr><td><em>A</em></td><td>&lt;&amp;&gt;</td></tr>
</table>
<pre><code class="language-rust">if x &lt; y &amp;&amp; ready { go(); }
</code></pre>
</body></html>
"#
    );
}

#[test]
fn reports_parse_errors_without_panicking_or_writing_html() {
    let path = env::temp_dir().join(format!("org-html-demo-{}.org", process::id()));
    let source: String = (1..=33)
        .map(|depth| format!("{} Heading\n", "*".repeat(depth)))
        .collect();
    fs::write(&path, source).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_org-html-demo"))
        .arg(&path)
        .output()
        .unwrap();
    fs::remove_file(&path).unwrap();

    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        format!(
            "org-html-demo: {}: headline depth exceeds the configured limit of 32\n",
            path.display()
        )
    );
}

#[test]
fn rejects_bad_arguments_and_unreadable_files_on_stderr() {
    for (args, diagnostic) in [
        (vec![], "Usage:"),
        (vec!["tests/example.org", "extra"], "Usage:"),
        (vec!["not-found.org"], "not-found.org"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_org-html-demo"))
            .args(args)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains(diagnostic)
        );
    }
}
