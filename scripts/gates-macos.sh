#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

main() {
  cd "$(repository_root)"
  run_step bridge scripts/macos-bridge.sh
  run_step project xcodegen generate --spec apps/macos/project.yml
  run_step lint swift format lint --strict --recursive --configuration apps/macos/.swift-format \
    apps/macos/Sources apps/macos/Tests
  run_step test xcodebuild -project apps/macos/Sluice.xcodeproj -scheme Sluice \
    -destination 'platform=macOS,arch=arm64' -derivedDataPath "${SLUICE_DERIVED_DATA:?set SLUICE_DERIVED_DATA}" test
}

main "$@"
