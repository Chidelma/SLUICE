#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

image_name() {
  echo "${SLUICE_IMAGE:-sluice}"
}

main() {
  local root
  root="$(repository_root)"
  cd "${root}/web"
  run_step web-bundle "$(kwyckr_bin)" bundle --target web
  cd "${root}"
  run_step docker-build docker build --tag "$(image_name):$(release_version)" --tag "$(image_name):latest" .
}

main "$@"
