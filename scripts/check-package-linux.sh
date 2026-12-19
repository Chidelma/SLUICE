#!/usr/bin/env bash
set -euo pipefail
source "$(dirname "$0")/lib/steps.sh"

package_file() {
  ls "${CARGO_TARGET_DIR:-target}"/package/sluice_*.deb
}

mode_of() {
  stat -c '%U %a' "$1"
}

expect() {
  [ "$1" = "$2" ] && return 0
  echo "expected '$2', found '$1'" >&2
  return 1
}

check_install() {
  dpkg -i "$(package_file)"
  getent passwd sluice
  expect "$(mode_of /var/lib/sluice)" "sluice 700"
  expect "$(mode_of /var/lib/sluice/server.json)" "sluice 600"
  expect "$(mode_of /usr/lib/sluice/sluice-server)" "root 755"
}

wait_for_page() {
  local tries
  for tries in $(seq 1 30); do
    curl -fsS -o /dev/null http://127.0.0.1:8080/ && return 0
    sleep 1
  done
  return 1
}

check_server() {
  local server status=0
  runuser -u sluice -- /usr/lib/sluice/sluice-server --web /usr/lib/sluice/web --config /var/lib/sluice/server.json &
  server=$!
  wait_for_page || status=1
  curl -fsS http://127.0.0.1:8080/api/drives > /dev/null || status=1
  kill "${server}"
  wait "${server}" || true
  return "${status}"
}

check_remove() {
  dpkg -r sluice
  expect "$(test -e /usr/lib/sluice/sluice-server && echo present || echo gone)" "gone"
  expect "$(test -e /var/lib/sluice/server.json && echo kept || echo gone)" "kept"
}

check_purge() {
  dpkg -P sluice
  expect "$(test -e /var/lib/sluice && echo present || echo gone)" "gone"
  expect "$(getent passwd sluice > /dev/null && echo present || echo gone)" "gone"
}

main() {
  cd "$(repository_root)"
  run_step package-install check_install
  run_step package-run check_server
  run_step package-remove check_remove
  run_step package-purge check_purge
}

main "$@"
