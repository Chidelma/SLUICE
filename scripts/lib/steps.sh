run_step() {
  local name="$1"
  shift
  local status=0
  echo "=== ${name} $(date '+%F %T')"
  "$@" || status=$?
  echo "=== ${name} rc=${status}"
  return "${status}"
}

workspace_version() {
  sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1
}

repository_root() {
  cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd
}

release_version() {
  echo "${SLUICE_VERSION:-$(workspace_version)}"
}

numeric_version() {
  echo "${1%%-*}" | sed -E 's/(^|\.)0+([0-9])/\1\2/g'
}
