#!/bin/bash
# Every check of this app. GitHub and the AI run this same command, so what passes here passes there.
#   ./check.sh           everything except the search for known holes in libraries
#   ./check.sh --audit   that search only: it needs the network, and may turn red without any change of yours
set -euo pipefail
cd "$(dirname "$(realpath "$0")")"
if [ "${1:-}" = --audit ]; then
  npm audit --audit-level=high
  command -v cargo-audit > /dev/null || { echo "cargo-audit is missing: cargo install cargo-audit --locked" >&2; exit 1; }
  cd src-tauri && exec cargo audit
fi
for t in check_files check_docs check_code check_app; do python3 "tools/$t.py"; done
[ -d node_modules ] || npm ci
npm run build          # types, then the page. Rust needs dist/ to exist
npm test --if-present
cd src-tauri
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
