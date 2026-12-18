#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

publish_app() {
  local runtime="$1"
  local output="$2"
  rm -rf "${output}"
  dotnet publish apps/linux/Sluice/Sluice.csproj -c Release -r "${runtime}" --self-contained \
    -p:InvariantGlobalization=true \
    "-p:SluiceNativeLibrary=$(repository_root)/apps/shared/SluiceBridge/Generated/native/libsluice_ffi.so" \
    -o "${output}"
}

stage_files() {
  local root="$1"
  local published="$2"
  mkdir -p "${root}/usr/lib/sluice" "${root}/usr/bin"
  cp -R "${published}/." "${root}/usr/lib/sluice/"
  ln -s ../lib/sluice/sluice "${root}/usr/bin/sluice"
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
  mkdir -p "${folder}"
  cp -R "${root}/usr/lib/sluice/." "${folder}/"
  install -Dm644 packaging/linux/com.chidelma.Sluice.desktop packaging/linux/com.chidelma.Sluice.svg LICENSE \
    -t "${folder}"
  tar -czf "dist/${name}.tar.gz" -C dist/linux "${name}"
  tar -tzf "dist/${name}.tar.gz"
}

main() {
  cd "$(repository_root)"
  local version architecture runtime published root name
  version="$(release_version)"
  architecture="$(dpkg --print-architecture)"
  runtime="$(release_runtime "${architecture}")"
  published="dist/linux/publish-${runtime}"
  root="dist/linux/sluice_${version}_${architecture}"
  name="Sluice-v${version}-${runtime}"
  rm -rf "${root}" "dist/${name}.deb" "dist/${name}.tar.gz"
  export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
  run_step release-bridge scripts/linux-bridge.sh release
  run_step publish publish_app "${runtime}" "${published}"
  run_step stage stage_files "${root}" "${published}"
  run_step control write_control "${root}" "${version}" "${architecture}"
  run_step deb dpkg-deb --build --root-owner-group "${root}" "dist/${name}.deb"
  run_step check dpkg-deb --info "dist/${name}.deb"
  run_step archive write_archive "${root}" "${name}"
}

main "$@"
