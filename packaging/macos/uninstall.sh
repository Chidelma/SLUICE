#!/bin/sh
set -e

[ "$(id -u)" = 0 ] || { echo "run with sudo: sudo $0 [--remove-settings]" >&2; exit 1; }

stop_service() {
  launchctl bootout system/io.github.chidelma.sluice 2> /dev/null || true
  rm -f /Library/LaunchDaemons/io.github.chidelma.sluice.plist
}

remove_program() {
  pkgutil --forget io.github.chidelma.sluice > /dev/null 2>&1 || true
  rm -rf /usr/local/sluice
}

remove_settings() {
  [ "$1" = --remove-settings ] || return 0
  rm -rf '/Library/Application Support/Sluice' /Library/Logs/Sluice
  dscl . -delete /Users/_sluice 2> /dev/null || true
  dscl . -delete /Groups/_sluice 2> /dev/null || true
}

stop_service
remove_program
remove_settings "${1:-}"
echo "Sluice is removed."
