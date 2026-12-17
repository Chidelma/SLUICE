#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

LAUNCH_WAIT_SECONDS=3
PACKAGE_IDENTIFIER=com.chidelma.Sluice

launch_check() {
  local app=$1 pid
  "${app}/Contents/MacOS/Sluice" &
  pid=$!
  sleep "${LAUNCH_WAIT_SECONDS}"
  if ! kill -0 "${pid}" 2>/dev/null; then
    echo "Sluice.app stopped right after it started"
    return 1
  fi
  kill "${pid}"
}

check_architectures() {
  local binary=$1
  lipo -verify_arch arm64 x86_64 "${binary}"
  lipo -archs "${binary}"
}

stage_app() {
  local app=$1 work=$2
  rm -rf "${work}"
  mkdir -p "${work}/root"
  ditto "${app}" "${work}/root/Sluice.app"
  pkgbuild --analyze --root "${work}/root" "${work}/components.plist"
  plutil -replace 0.BundleIsRelocatable -bool NO "${work}/components.plist"
}

build_component() {
  local work=$1 version=$2
  pkgbuild --root "${work}/root" --component-plist "${work}/components.plist" \
    --identifier "${PACKAGE_IDENTIFIER}" --version "${version}" --install-location /Applications \
    "${work}/Sluice-component.pkg"
}

build_product() {
  local work=$1 version=$2 package=$3
  sed "s/@VERSION@/${version}/" packaging/macos/distribution.xml > "${work}/distribution.xml"
  productbuild --distribution "${work}/distribution.xml" --package-path "${work}" "${package}"
}

check_package() {
  local package=$1
  pkgutil --payload-files "${package}" | grep -x './Sluice.app/Contents/MacOS/Sluice'
}

main() {
  cd "$(repository_root)"
  local version marketing derived app work package
  version="$(release_version)"
  marketing="$(numeric_version "${version}")"
  derived="${SLUICE_DERIVED_DATA:?set SLUICE_DERIVED_DATA}"
  app="${derived}/Build/Products/Release/Sluice.app"
  work="dist/macos"
  package="dist/Sluice-v${version}-macos-universal.pkg"
  mkdir -p dist
  rm -f "${package}"
  run_step bridge env SLUICE_RUST_PROFILE=release SLUICE_UNIVERSAL=1 scripts/macos-bridge.sh
  run_step project xcodegen generate --spec apps/macos/project.yml
  run_step release-build xcodebuild -project apps/macos/Sluice.xcodeproj -scheme Sluice -configuration Release \
    -destination 'generic/platform=macOS' -derivedDataPath "${derived}" ARCHS='arm64 x86_64' ONLY_ACTIVE_ARCH=NO \
    MARKETING_VERSION="${marketing}" CURRENT_PROJECT_VERSION="${SLUICE_BUILD_NUMBER:-1}" \
    ENABLE_HARDENED_RUNTIME=NO build
  run_step architectures check_architectures "${app}/Contents/MacOS/Sluice"
  run_step verify codesign --verify --deep --strict --verbose=2 "${app}"
  run_step launch launch_check "${app}"
  run_step stage stage_app "${app}" "${work}"
  run_step component build_component "${work}" "${version}"
  run_step product build_product "${work}" "${version}" "${package}"
  run_step check check_package "${package}"
  ls -l "${package}"
}

main "$@"
