#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

kwyckr_bin() {
  echo "${KWYCKR_BIN:-$HOME/Developer/AnvilTargets/kwyckr-builds/1915353e003d0505c35222a37246be66de12de0b/macos-arm64/kwyckr}"
}

main() {
  cd "$(repository_root)/web"
  run_step web-test "$(kwyckr_bin)" test --coverage
  run_step web-bundle "$(kwyckr_bin)" bundle --target web
}

main "$@"
