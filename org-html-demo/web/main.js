import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { EditorView, keymap, lineNumbers } from "@codemirror/view";
import hljs from "highlight.js/lib/common";
import lisp from "highlight.js/lib/languages/lisp";
import init, { render_editor } from "./org_html_demo.js";

hljs.registerLanguage("lisp", lisp);
hljs.registerAliases(["emacs-lisp", "elisp"], { languageName: "lisp" });

const example = String.raw`#+title: Watching the Perseids

Every August, dust from *Swift–Tuttle* produces a
meteor shower visible to the /naked eye/.

* Counting meteors
Count in four 15-minute intervals, then add them up.

#+begin_src rust
fn main() {
    let counts = [8, 12, 7, 15];
    let total: u32 = counts.iter().sum();
    println!("{total} meteors in one hour");
}
#+end_src

Read more about the [[https://science.nasa.gov/solar-system/meteors-meteorites/perseids/][Perseids]].`;

const preview = document.querySelector("article");
const download = document.querySelector("#download");

function render(doc) {
  URL.revokeObjectURL(download.href);
  let html;
  try {
    html = render_editor(doc.toString());
  } catch (error) {
    download.removeAttribute("href");
    const message = document.createElement("p");
    message.setAttribute("role", "alert");
    message.textContent = `Cannot preview: ${error.message}.`;
    preview.replaceChildren(message);
    return;
  }
  const page = new DOMParser().parseFromString(html, "text/html");
  preview.replaceChildren(...page.body.childNodes);
  for (const code of preview.querySelectorAll('pre > code[class^="language-"]')) {
    const language = code.className.slice("language-".length);
    if (hljs.getLanguage(language)) {
      code.innerHTML = hljs.highlight(code.textContent, { language }).value;
    }
  }
  download.href = URL.createObjectURL(new Blob([html], { type: "text/html" }));
}

const editor = new EditorView({
  parent: document.querySelector("#editor"),
  doc: example,
  extensions: [
    EditorView.contentAttributes.of({ "aria-labelledby": "source-label" }),
    EditorView.lineWrapping,
    lineNumbers(),
    history(),
    keymap.of([...defaultKeymap, ...historyKeymap]),
    EditorView.updateListener.of(update => {
      if (update.docChanged && ready) render(update.state.doc);
    }),
  ],
});

let ready = false;
try {
  await init();
  ready = true;
  render(editor.state.doc);
} catch (error) {
  preview.textContent = `Could not load the preview: ${error.message}`;
}
