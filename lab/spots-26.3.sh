#!/usr/bin/env bash
# 26.3-specific movement spots under Grim, on the 26.3 lab (or another 26.x lab for comparison):
#   ./spots-26.3.sh [26.3|26.2|26.1, default 26.3] [runs per drop, default 2] [course minutes, default 3]
# 1. Idle drops (afk example, no input) from 8, 14 and 20 blocks onto a shelf_mushroom (26.3: bounces
#    with restitution 0.75 like a bed), a straw_bed (26.3: 0.25 high, no bounce) and a red_bed
#    (reference), on the free grass at x -12..-4, z 30.
# 2. The movement_course example for N minutes with a line across its home leg at x 10,
#    z -12..6: standing poplar signs (walked through), open poplar fence gates and open poplar
#    doors (walked through / along), straw beds (stepped onto and off). On 26.1 / 26.2 the 26.3
#    blocks are replaced by oak signs / gates / doors and red beds.
# PASS = 0 Grim flag lines and 0 course alerts. Starts the lab if it is not running and stops it
# again in that case. Needs: cargo build -p ghast --release --features v26_3 --example afk
#   --example movement_course
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"; . "$here/common.sh"
lab_select "${1:-26.3}"
runs=${2:-2}; minutes=${3:-3}
is_modern || { echo "spots-26.3.sh: 26.x labs only" >&2; exit 2; }
BOT=${BOT:-GhastBot6}; CBOT=${CBOT:-GhastBot2}
afk="$EXAMPLES/afk"; course="$EXAMPLES/movement_course"
for b in "$afk" "$course"; do
  [ -x "$b" ] || { echo "build it first: cargo build -p ghast --release --features v26_3 --example $(basename "$b")" >&2; exit 2; }
done
started=0
if ! lab_pid >/dev/null; then "$here/start.sh" "$VER"; started=1; fi
"$here/reset-field.sh" "$VER" >/dev/null 2>&1 || true
con() { "$here/console.sh" "$VER" "$@"; }
if [ "$VER" = 26.3 ]; then
  mush=minecraft:shelf_mushroom; straw=minecraft:straw_bed; wood=poplar
else
  mush=minecraft:red_bed; straw=minecraft:red_bed; wood=oak
fi
flags_since() { awk -v s="[$1" 'substr($0, 1, length(s)) >= s' "$DIR/logs/latest.log" | grep -ac " failed " || true; }
fail=0
# --- 1. drops -------------------------------------------------------------------------------
con "setblock -12 4 30 $mush" "setblock -8 4 30 $straw" \
    "setblock -4 4 30 minecraft:red_bed[facing=north,part=foot]" "setblock -4 4 29 minecraft:red_bed[facing=north,part=head]" \
    "execute if block -12 4 30 $mush run say spot mushroom ok" "execute if block -8 4 30 $straw run say spot straw ok" |
  grep -a "spot " || true
drop() { # drop <label> <x> <y> <z>
  local label=$1 x=$2 y=$3 z=$4 since n
  since=$(date +%H:%M:%S)
  for k in $(seq 1 "$runs"); do
    ( sleep 5; con "tp $BOT $x $y $z 0 0" >/dev/null ) &
    timeout -s TERM 60 "$afk" --host 127.0.0.1 --port "$PORT" --version "$GAME" --username "$BOT" \
      --minutes 0.4 > /dev/null 2> "$DIR/logs/spots-$label-$k.log" || true
    wait
  done
  n=$(flags_since "$since")
  echo "drop $label: $runs drops, $n Grim flag lines"
  [ "$n" = 0 ] || fail=1
}
drop mushroom8 -11.5 12 30.5
drop mushroom14 -11.5 18 30.5
drop mushroom20 -11.5 24 30.5
drop straw8 -7.5 12 30.5
drop straw14 -7.5 18 30.5
drop straw20 -7.5 24 30.5
drop bed8 -3.5 12 30.5
# --- 2. course line --------------------------------------------------------------------------
line=()
for z in $(seq -12 6); do
  case $(( (z + 12) % 4 )) in
    0) line+=("setblock 10 4 $z minecraft:${wood}_sign[rotation=4]") ;;
    1) line+=("setblock 10 4 $z minecraft:${wood}_fence_gate[facing=east,open=true]") ;;
    2) line+=("setblock 10 4 $z minecraft:${wood}_door[facing=east,half=lower,open=true]"
              "setblock 10 5 $z minecraft:${wood}_door[facing=east,half=upper,open=true]") ;;
    3) if [ "$VER" = 26.3 ]; then line+=("setblock 10 4 $z $straw"); else line+=("setblock 10 4 $z minecraft:air"); fi ;;
  esac
done
con "${line[@]}" > /dev/null
since=$(date +%H:%M:%S)
out=$(timeout -s TERM $((minutes * 60 + 60)) "$course" --host 127.0.0.1 --port "$PORT" --username "$CBOT" \
      --version "$GAME" --seed "${SEED:-26}" --minutes "$minutes" 2>&1 | grep -aE "ALERT|session ended|failed" | tail -n 12) || true
n=$(flags_since "$since")
echo "$out"
echo "course with the line: $n Grim flag lines"
echo "$out" | grep -q "ALERT" && fail=1
[ "$n" = 0 ] || fail=1
con "fill 10 4 -12 10 5 6 minecraft:air" "fill -12 4 29 -4 4 30 minecraft:air" > /dev/null
"$here/alerts.sh" "$VER" --count --since "$since" || true
[ "$started" = 1 ] && "$here/stop.sh" "$VER" >/dev/null
[ "$fail" = 0 ] && echo "PASS: 26.3 spots on $GAME, 0 flags" || echo FAIL
exit "$fail"
