run_step() {
  local name="$1"
  shift
  local status=0
  echo "=== ${name} $(date '+%F %T')"
  "$@" || status=$?
  echo "=== ${name} rc=${status}"
  return "${status}"
}

repository_root() {
  cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd
}
