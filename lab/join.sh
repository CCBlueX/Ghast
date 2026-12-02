#!/usr/bin/env bash
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; . "$here/common.sh"
[ $# -gt 0 ] || set -- $(lab_releases)
mkdir -p "$here/results"
status=0
for v in "$@"; do
  lab_select "$v"
  out="$here/results/join-$VER.txt"
  if "$here/start.sh" "$v" > "$out" 2>&1; then
    "$EXAMPLES/join" "127.0.0.1:$PORT" "$GAME" GhastJoin "${JOIN_SECONDS:-30}" >> "$out" 2>&1 || status=1
  else
    status=1
  fi
  "$here/stop.sh" "$v" >> "$out" 2>&1 || true
  grep -E '^(protocol|FAILED)|panicked|server exited|timed out|Paperclip wrote' "$out" || tail -n 3 "$out"
done
exit $status
