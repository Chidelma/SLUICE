#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  cd "$(repository_root)"
  run_step fmt cargo fmt --all --check
  run_step clippy cargo clippy --workspace --all-targets --locked -- -D warnings
  run_step test cargo nextest run --workspace --locked --no-fail-fast
  run_step doc env RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
}

main "$@"
