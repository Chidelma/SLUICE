#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

stage_files() {
  local root="$1"
  local target="$2"
  install -Dm755 "${target}/release/sluice" "${root}/usr/bin/sluice"
  install -Dm644 packaging/linux/com.chidelma.Sluice.desktop \
    "${root}/usr/share/applications/com.chidelma.Sluice.desktop"
  install -Dm644 packaging/linux/com.chidelma.Sluice.svg \
    "${root}/usr/share/icons/hicolor/scalable/apps/com.chidelma.Sluice.svg"
  install -Dm644 LICENSE "${root}/usr/share/doc/sluice/copyright"
}

write_control() {
  local root="$1"
  local version="$2"
  local architecture="$3"
  mkdir -p "${root}/DEBIAN"
  sed -e "s/@VERSION@/${version}/" -e "s/@ARCHITECTURE@/${architecture}/" packaging/linux/control \
    > "${root}/DEBIAN/control"
}

release_runtime() {
  local architecture="$1"
  if [[ "${architecture}" == amd64 ]]; then
    echo linux-x64
    return
  fi
  echo "linux-${architecture}"
}

write_archive() {
  local root="$1"
  local name="$2"
  local folder="dist/linux/${name}"
  rm -rf "${folder}"
  install -Dm755 "${root}/usr/bin/sluice" "${folder}/sluice"
  install -Dm644 packaging/linux/com.chidelma.Sluice.desktop packaging/linux/com.chidelma.Sluice.svg LICENSE \
    -t "${folder}"
  tar -czf "dist/${name}.tar.gz" -C dist/linux "${name}"
  tar -tzf "dist/${name}.tar.gz"
}

main() {
  cd "$(repository_root)"
  local version architecture target root name
  version="$(release_version)"
  architecture="$(dpkg --print-architecture)"
  target="${CARGO_TARGET_DIR:-target}"
  root="dist/linux/sluice_${version}_${architecture}"
  name="Sluice-v${version}-$(release_runtime "${architecture}")"
  rm -rf "${root}" "dist/${name}.deb" "dist/${name}.tar.gz"
  run_step release-build cargo build --release --locked -p sluice-gtk --bin sluice
  run_step stage stage_files "${root}" "${target}"
  run_step control write_control "${root}" "${version}" "${architecture}"
  run_step deb dpkg-deb --build --root-owner-group "${root}" "dist/${name}.deb"
  run_step check dpkg-deb --info "dist/${name}.deb"
  run_step archive write_archive "${root}" "${name}"
}

main "$@"
