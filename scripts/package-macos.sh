#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

target_folder() {
  echo "${CARGO_TARGET_DIR:-target}"
}

web_folder() {
  echo "${SLUICE_WEB:-web/dist/web}"
}

check_web() {
  [ -f "$(web_folder)/index.html" ] && return 0
  echo "no web page in $(web_folder): build it with scripts/gates-web.sh or set SLUICE_WEB" >&2
  return 1
}

fill_root() {
  local root="$1"
  install -d "${root}/usr/local/sluice" "${root}/Library/LaunchDaemons"
  install -m 0755 "$(target_folder)/release/sluice-server" packaging/macos/uninstall.sh "${root}/usr/local/sluice/"
  cp -R "$(web_folder)" "${root}/usr/local/sluice/web"
  install -m 0644 packaging/macos/io.github.chidelma.sluice.plist "${root}/Library/LaunchDaemons/"
  plutil -lint "${root}/Library/LaunchDaemons/io.github.chidelma.sluice.plist"
}

build_package() {
  local root version
  root="$(target_folder)/package/macos-root"
  version="$(numeric_version "$(release_version)")"
  rm -rf "${root}"
  fill_root "${root}"
  pkgbuild --root "${root}" --scripts packaging/macos/scripts --identifier io.github.chidelma.sluice \
    --version "${version}" --install-location / --ownership recommended \
    "$(target_folder)/package/sluice-${version}-macos-$(uname -m).pkg"
}

main() {
  cd "$(repository_root)"
  run_step package-web check_web
  run_step package-build cargo build --release --locked -p sluice-server
  run_step package-pkg build_package
}

main "$@"
