#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

native_library() {
  echo "$(repository_root)/apps/shared/SluiceBridge/Generated/native/libsluice_ffi.so"
}

main() {
  cd "$(repository_root)"
  export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1
  run_step bridge scripts/linux-bridge.sh debug
  run_step format-linux dotnet format whitespace apps/linux --folder --verify-no-changes
  run_step format-shared dotnet format whitespace apps/shared --folder --verify-no-changes \
    --exclude apps/shared/SluiceBridge/Generated
  run_step kit-test dotnet test --project apps/shared/SluiceKit.Tests/SluiceKit.Tests.csproj -c Debug \
    "-p:SluiceNativeLibrary=$(native_library)"
  run_step linux-build dotnet build apps/linux/Sluice/Sluice.csproj -c Debug "-p:SluiceNativeLibrary=$(native_library)"
}

main "$@"
