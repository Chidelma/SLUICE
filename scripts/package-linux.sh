#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

build_server() {
  cargo build --release --locked -p sluice-server
}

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

fill_tree() {
  local tree="$1"
  install -D -m 0755 "$(target_folder)/release/sluice-server" "${tree}/usr/lib/sluice/sluice-server"
  mkdir -p "${tree}/usr/lib/sluice/web"
  cp -R "$(web_folder)/." "${tree}/usr/lib/sluice/web/"
  install -D -m 0644 packaging/linux/sluice.service "${tree}/usr/lib/systemd/system/sluice.service"
  install -D -m 0644 LICENSE "${tree}/usr/share/doc/sluice/copyright"
}

fill_control() {
  local tree="$1"
  mkdir -p "${tree}/DEBIAN"
  sed -e "s/@VERSION@/$(numeric_version "$(release_version)")/" -e "s/@ARCH@/$(dpkg --print-architecture)/" \
    packaging/linux/control > "${tree}/DEBIAN/control"
  install -m 0755 packaging/linux/postinst packaging/linux/prerm packaging/linux/postrm "${tree}/DEBIAN/"
}

build_package() {
  local tree
  tree="$(target_folder)/package/tree"
  rm -rf "${tree}"
  fill_tree "${tree}"
  fill_control "${tree}"
  dpkg-deb --root-owner-group --build "${tree}" "$(target_folder)/package/sluice_$(numeric_version "$(release_version)")_$(dpkg --print-architecture).deb"
}

main() {
  cd "$(repository_root)"
  run_step package-web check_web
  run_step package-build build_server
  run_step package-deb build_package
}

main "$@"
