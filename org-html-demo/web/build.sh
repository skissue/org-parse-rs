#!/usr/bin/env bash
# Build from the repo root: nix-shell --run ./org-html-demo/web/build.sh
# Preview: python3 -m http.server -d target/org-html-demo-web
set -eu

web=org-html-demo/web
out=target/org-html-demo-web
cargo build --locked -p org-html-demo --lib --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir "$out" \
  target/wasm32-unknown-unknown/release/org_html_demo.wasm
npm ci --prefix "$web"
esbuild "$web/main.js" "$web/style.css" --bundle --format=esm --external:./org_html_demo.js \
  --loader:.woff2=file --outdir="$out"
cp "$web/node_modules/@fontsource/stix-two-math/LICENSE" "$out/STIX-LICENSE.txt"
cp "$web/index.html" "$out"
