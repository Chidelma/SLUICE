#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

duvay_clone() {
  echo "${DUVAY_CLONE:-$HOME/Developer/AnvilTargets/git/DUVAY}"
}

pinned() {
  python3 -c "import json,sys; print(json.load(open('web/vendor/duvay.json'))[sys.argv[1]])" "$1"
}

unpack() {
  local work="$1"
  git -C "$(duvay_clone)" fetch origin develop
  git -C "$(duvay_clone)" archive "$(pinned commit)" | tar -x -C "${work}"
  cp web/vendor/duvay-pick.js "${work}/src/duvay-pick.js"
  (cd "${work}" && bun scripts/build.mjs)
}

bundle() {
  local work="$1"
  local out="web/client/shared/vendor/duvay"
  mkdir -p "${out}"
  (cd "${work}" && bun build src/duvay-pick.js --minify --outfile duvay-pick.min.js)
  cp "${work}/duvay-pick.min.js" "${out}/duvay.min.js"
  sed "s|^|${work}/dist/|" web/vendor/duvay-styles.txt | xargs cat | sed -E 's/@import "[^"]*";//g' > "${out}/duvay.min.css"
  cp "${work}/LICENSE" "${out}/LICENSE"
}

pin_sources() {
  python3 scripts/web-pin-sources.py web/client/manifest.json web/vendor/duvay.json
}

main() {
  cd "$(repository_root)"
  local work
  work="$(mktemp -d)"
  run_step duvay-unpack unpack "${work}"
  run_step duvay-bundle bundle "${work}"
  run_step duvay-pin pin_sources
  rm -rf "${work}"
}

main "$@"
