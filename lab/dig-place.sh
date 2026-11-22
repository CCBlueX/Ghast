#!/usr/bin/env bash
# Held-left-click mining while turning and placing (crates/ghast/examples/dig_place.rs): the bot breaks
# the grass next to the spawn, turns down and places dirt back, over and over, for MINUTES (default 1).
#   ./dig-place.sh <1.8|1.12|1.16|26.1|26.2>      the lab must run; LAB_EXAMPLES picks another build
# PASS = 0 Grim flags, 0 bot alerts, the loop keeps going (more than 20 blocks broken).
set -uo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; . "$here/common.sh"
lab_select "${1:-}"
bin="$EXAMPLES/dig_place"; BOT=${BOT:-GhastBot2}
[ -x "$bin" ] || { echo "build it first: cargo build -p ghast --release --example dig_place" >&2; exit 2; }
lab_pid >/dev/null || { echo "lab $VER not running" >&2; exit 2; }
"$here/reset-field.sh" "$VER" >/dev/null 2>&1 || true
since=$(date +%H:%M:%S)
# The dirt once the bot is online (a give to an offline player does nothing); the loop places from
# the held slot, the first free one.
( sleep 2.5; "$here/console.sh" "$VER" "clear $BOT" "give $BOT minecraft:dirt 64" >/dev/null ) &
out=$(timeout -s TERM 200 "$bin" --host 127.0.0.1 --port "$PORT" --username "$BOT" --version "$GAME" \
      --minutes "${MINUTES:-1}" 2>&1 | grep -a "time limit:")
wait; sleep 1
flags=$("$here/alerts.sh" "$VER" --count --since "$since" | sed 's/^ *//' | paste -sd, -)
echo "$VER dig-place: ${out#*time limit: }; flags [${flags:-none}]"
broken=$(echo "$out" | grep -oE '[0-9]+ broken' | cut -d' ' -f1)
[ -z "$flags" ] && [ "${broken:-0}" -gt 20 ] && echo PASS || { echo FAIL; exit 1; }
