#!/usr/bin/env bash
# Build StrudelOffice: Rust -> WebAssembly -> web/pkg
set -euo pipefail
cd "$(dirname "$0")/.."

if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

echo "==> cargo build (wasm32-unknown-unknown, release)"
cargo build -p strudel-web --target wasm32-unknown-unknown --release

mkdir -p web/pkg
echo "==> wasm-bindgen"
wasm-bindgen --target web --no-typescript --out-dir web/pkg --out-name strudel_web \
  target/wasm32-unknown-unknown/release/strudel_web.wasm

if command -v wasm-opt >/dev/null 2>&1; then
  echo "==> wasm-opt -Os"
  if wasm-opt -Os --enable-bulk-memory --enable-nontrapping-float-to-int --enable-reference-types --enable-sign-ext --enable-mutable-globals \
      web/pkg/strudel_web_bg.wasm -o web/pkg/strudel_web_bg.wasm.opt 2>/tmp/wasm-opt.log; then
    mv web/pkg/strudel_web_bg.wasm.opt web/pkg/strudel_web_bg.wasm
  else
    echo "wasm-opt failed, keeping the unoptimised module (see /tmp/wasm-opt.log)"
    cat /tmp/wasm-opt.log || true
    rm -f web/pkg/strudel_web_bg.wasm.opt
  fi
fi

# Small build-info file so the start screen can show exact package sizes
# without relying on browser timing quirks (works on every host).
# Portable file size (GNU stat uses -c%s, BSD/macOS stat uses -f%z; wc works on both).
file_size() { wc -c < "$1" | tr -d '[:space:]'; }
WASM_BYTES=$(file_size web/pkg/strudel_web_bg.wasm)
JS_BYTES=$(file_size web/pkg/strudel_web.js)
CSS_BYTES=$(file_size web/styles.css)
printf 'window.STRUDEL_BUILD = {"wasmBytes": %s, "jsBytes": %s, "cssBytes": %s};\n' "$WASM_BYTES" "$JS_BYTES" "$CSS_BYTES" > web/pkg/build-info.js

echo "==> result"
ls -la web/pkg
