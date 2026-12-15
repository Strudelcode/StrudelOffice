#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"
APP="${1:-text}"
PROFILE="${2:-debug}"
MODE="${3:-run}"
command -v cargo >/dev/null 2>&1 || { echo "Cargo missing; install Rust from https://rustup.rs/." >&2; exit 1; }
case "$APP" in
  text) PACKAGES=(strudel-text) ;;
  sheets) PACKAGES=(strudel-sheets) ;;
  slides) PACKAGES=(strudel-slides) ;;
  all) PACKAGES=(strudel-text strudel-sheets strudel-slides) ;;
  *) echo "Usage: $0 {text|sheets|slides|all} [debug|release] [run|build]" >&2; exit 2 ;;
esac
[[ "$PROFILE" == "debug" || "$PROFILE" == "release" ]] || { echo "Profile must be debug or release." >&2; exit 2; }
[[ "$MODE" == "run" || "$MODE" == "build" ]] || { echo "Mode must be run or build." >&2; exit 2; }
[[ "$APP" != "all" || "$MODE" == "build" ]] || { echo "Use all only with build; launch one GUI application per terminal." >&2; exit 2; }
for package in "${PACKAGES[@]}"; do
  args=("$MODE" -p "$package")
  [[ "$PROFILE" == "release" ]] && args+=(--release)
  echo "==> $package ($PROFILE)"
  cargo "${args[@]}"
done
