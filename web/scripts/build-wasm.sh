#!/usr/bin/env bash
# Build the Rust engine to WebAssembly and regenerate web/src/wasm-pkg.
#
#   npm run wasm            (from web/)
#   web/scripts/build-wasm.sh
#
# Needs: rustup target wasm32-unknown-unknown, and the wasm-bindgen CLI at the
# exact version pinned in engine/Cargo.lock (cargo install wasm-bindgen-cli
# --version <v>). A copy cached by wasm-pack is used when it is not on PATH.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ENGINE="$ROOT/engine"
OUT="$ROOT/web/src/wasm-pkg"
WASM="$ENGINE/target/wasm32-unknown-unknown/release/ck4_bevy.wasm"

WANT="$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[^0-9.]/, "", $3); print $3; exit }' "$ENGINE/Cargo.lock")"
if [ -z "$WANT" ]; then
  echo "build-wasm: cannot read the wasm-bindgen version from engine/Cargo.lock" >&2
  exit 1
fi

find_bindgen() {
  local c
  for c in "$(command -v wasm-bindgen || true)" \
           "$HOME"/Library/Caches/.wasm-pack/wasm-bindgen-*/wasm-bindgen \
           "$HOME"/.cache/.wasm-pack/wasm-bindgen-*/wasm-bindgen; do
    [ -n "$c" ] && [ -x "$c" ] || continue
    if [ "$("$c" --version 2>/dev/null | awk '{print $2}')" = "$WANT" ]; then
      echo "$c"
      return 0
    fi
  done
  return 1
}

BINDGEN="$(find_bindgen)" || {
  echo "build-wasm: wasm-bindgen $WANT not found." >&2
  echo "  install it with: cargo install wasm-bindgen-cli --version $WANT --locked" >&2
  exit 1
}

# --lib: the ck4-desktop binary depends on cpal, which does not build for wasm.
cargo build --release --target wasm32-unknown-unknown -p ck4-bevy --lib \
  --manifest-path "$ENGINE/Cargo.toml"

# Generate into a temporary folder and move into place, so a failed run never
# leaves glue and binary out of step.
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
"$BINDGEN" --target web --out-dir "$TMP" "$WASM"
mkdir -p "$OUT"
mv "$TMP"/ck4_bevy_bg.wasm "$TMP"/ck4_bevy_bg.wasm.d.ts "$TMP"/ck4_bevy.d.ts "$OUT"/
mv "$TMP"/ck4_bevy.js "$OUT"/

echo "build-wasm: wrote $OUT ($(du -h "$OUT/ck4_bevy_bg.wasm" | awk '{print $1}')) with wasm-bindgen $WANT"
