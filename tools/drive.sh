#!/usr/bin/env bash
# usage: drive.sh <bin> <outdir> <prefix> <seed: fresh|book|heartwood|depths> <actions-file> [display]
# Real client under Xvfb+lavapipe WITH UI (no POWRUSH_CAPTURE_NO_UI). Actions file lines:
#   sleep N | key K | down K | up K | hold K SECS | click X Y | shot NAME | type TEXT
set -uo pipefail
BIN="$1"; OUTD="$2"; P="$3"; SEED="$4"; ACT="$5"; D="$6"; [ -z "$D" ] && D=:187
SZ=1280x800; PRESET=${PRESET:-medium}
mkdir -p "$OUTD"
export POWRUSH_NET=off WGPU_BACKEND=vulkan BEVY_ASSET_ROOT=$ROOT
export POWRUSH_USER_DIR="$(mktemp -d /tmp/fe1h-user-XXXX)"
[ -n "${FINDSJ:-}" ] && printf '%s' "$FINDSJ" > "$POWRUSH_USER_DIR/powrush_finds.json"
[ "$SEED" = lvl ] && printf '{"schema":"powrush_local_session_v1","vitality":0.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":null,"first_harvest_lived":false,"whisper_lived":false,"combat_xp":%s}' "${LVLXP:-92}" > "$POWRUSH_USER_DIR/powrush_local_session.json"
case "$SEED" in book|jc|heartwood|depths) cp $ROOT/tests/fixtures/f-book/data/*.json "$POWRUSH_USER_DIR/";; esac
[ "$SEED" = jc ] && cp /workspace/reports/foundation-order-1/gameplay-audit-1/journey-clean-1/tools/jc-journey.json "$POWRUSH_USER_DIR/powrush_abundance_journey.json"
case "$SEED" in heartwood|depths) printf '{"v":1,"hex_id":"%s"}' "$SEED" > "$POWRUSH_USER_DIR/powrush_hex_current.json";; esac
printf '{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"'"$PRESET"'","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"'"${HUDP:-classic}"'"'"${RMJ:-}"'}\n' > "$POWRUSH_USER_DIR/powrush_settings.json"
export XDG_RUNTIME_DIR=/tmp/xdg-runtime; mkdir -p $XDG_RUNTIME_DIR; chmod 700 $XDG_RUNTIME_DIR
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
Xvfb "$D" -screen 0 "$SZ"x24 -ac +extension GLX +render -noreset >/dev/null 2>&1 & XP=$!
sleep 2; export DISPLAY="$D"
( cd $ROOT && exec "$BIN" ) > "$OUTD/$P.client.log" 2>&1 & CP=$!
for i in $(seq 1 120); do xdotool search --name Powrush >/dev/null 2>&1 && break; kill -0 $CP 2>/dev/null || { echo "client died"; kill $XP; exit 1; }; sleep 1; done
wid=$(xdotool search --name Powrush | head -1); xdotool windowmove "$wid" 0 0 windowsize --sync "$wid" 1280 800; xdotool windowfocus --sync "$wid" 2>/dev/null; xdotool mousemove 640 400
sleep 12
while read -r a b c; do
  case "$a" in
    sleep) sleep "$b";;
    key) xdotool key "$b";;
    down) xdotool keydown "$b";;
    up) xdotool keyup "$b";;
    hold) xdotool keydown "$b"; sleep "$c"; xdotool keyup "$b";;
    click) xdotool mousemove "$b" "$c" click 1;;
    shot) ffmpeg -loglevel error -y -f x11grab -video_size "$SZ" -i "$D" -frames:v 1 "$OUTD/$P-$b.png";;
    type) xdotool type "$b";;
    rel) xdotool mousemove_relative -- "$b" "$c";;
    wheel) for i in $(seq 1 $b); do xdotool click 4; sleep 0.05; done;;
    wheelout) for i in $(seq 1 $b); do xdotool click 5; sleep 0.05; done;;
    rec) ffmpeg -loglevel error -y -f x11grab -framerate ${RECFPS:-12} -video_size "$SZ" -i "$D" -t "$c" -vf scale=${RECW:-960}:-2 -c:v libx264 -preset veryfast -crf ${RECCRF:-30} -pix_fmt yuv420p "$OUTD/$P-$b.mp4" </dev/null >/dev/null 2>&1 &;;
  esac
  kill -0 $CP 2>/dev/null || { echo "client died at $a $b"; break; }
done < "$ACT"
kill $CP 2>/dev/null; sleep 1; kill $XP 2>/dev/null; wait 2>/dev/null
ls "$POWRUSH_USER_DIR" > "$OUTD/$P.userdir.txt"; echo done "$P"
