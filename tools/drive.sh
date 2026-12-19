#!/usr/bin/env bash
# usage: drive.sh <bin> <outdir> <prefix> <seed: fresh|book|heartwood|depths> <actions-file> [display]
# Real client under Xvfb+lavapipe WITH UI (no POWRUSH_CAPTURE_NO_UI). Actions file lines:
#   sleep N | key K | down K | up K | hold K SECS | click X Y | shot NAME | type TEXT
set -uo pipefail
BIN="$1"; OUTD="$2"; P="$3"; SEED="$4"; ACT="$5"; D="$6"; [ -z "$D" ] && D=:187
SZ=1280x800; PRESET=${PRESET:-medium}
mkdir -p "$OUTD"
for k in $(env | grep -o "^POWRUSH_[A-Z_]*"); do unset $k; done
export WGPU_BACKEND=vulkan BEVY_ASSET_ROOT=$ROOT
export XDG_DATA_HOME="$(mktemp -d /tmp/hs1h-xdg-XXXX)"; UD="$XDG_DATA_HOME/powrush"; mkdir -p "$UD"
[ "$SEED" = lvl ] && printf '{"schema":"powrush_local_session_v1","vitality":0.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":null,"first_harvest_lived":false,"whisper_lived":false,"combat_xp":%s%s}' "${LVLXP:-92}" "${SESS:-}" > "$UD/powrush_local_session.json"
[ "$SEED" = lvlk ] && printf '{"schema":"powrush_local_session_v1","vitality":0.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":null,"first_harvest_lived":false,"whisper_lived":false,"combat_xp":%s,"kit_keys_kept":false}' "${LVLXP:-92}" > "$UD/powrush_local_session.json"
case "$SEED" in book|jc|heartwood|depths) cp $ROOT/tests/fixtures/f-book/data/*.json "$UD/";; esac
[ "$SEED" = jc ] && cp /workspace/reports/foundation-order-1/gameplay-audit-1/journey-clean-1/tools/jc-journey.json "$UD/powrush_abundance_journey.json"
if [ "$SEED" = heartwood ] && [ -n "${HWLVLXP:-}" ]; then printf '{"schema":"powrush_local_session_v1","vitality":0.0,"harmony":0.0,"joy":0.0,"harvests":0,"tends":0,"realm":null,"first_harvest_lived":false,"whisper_lived":false,"combat_xp":%s%s}' "$HWLVLXP" "${SESS:-}" > "$UD/powrush_local_session.json"; fi
case "$SEED" in heartwood|depths) printf '{"v":1,"hex_id":"%s"}' "$SEED" > "$UD/powrush_hex_current.json";; esac
printf '{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"'"$PRESET"'","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"'"${HUDP:-classic}"'"}\n' > "$UD/powrush_settings.json"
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
    shot) ffmpeg -loglevel error -y -f x11grab -video_size "$SZ" -i "$D" -frames:v 1 "$OUTD/$P-$b.png"; echo "$b $(date +%s.%N)" >> "$OUTD/$P.times";;
    approach) for i in $(seq 1 $c); do ffmpeg -loglevel error -y -f x11grab -video_size "$SZ" -i "$D" -frames:v 1 /tmp/hs1-appr.png; r=$(python3 /workspace/reports/hunt-skin-1/v2/tools/walktip.py /tmp/hs1-appr.png); echo "approach $i $r" >> "$OUTD/$P.approach.log"; case "$r" in walk*) xdotool keydown "$b"; sleep 0.3; xdotool keyup "$b"; sleep 0.3;; *) break;; esac; done;;
    escmenu) xdotool key Escape; sleep 1.5; for t in 1 2 3; do ffmpeg -loglevel error -y -f x11grab -video_size "$SZ" -i "$D" -frames:v 1 /tmp/hs1-esc.png; m=$(python3 -c "from PIL import Image;im=Image.open('/tmp/hs1-esc.png').convert('RGB');p=[im.getpixel((x,y)) for x in range(560,720,8) for y in range(110,126,4)];print(sum(1 for r,g,b in p if 40<r<60 and 15<g<30 and 60<b<90))"); echo "escmenu try $t purple=$m" >> "$OUTD/$P.approach.log"; [ "$m" -gt 20 ] && break; xdotool key Escape; sleep 1.5; done;;
    spam) ( end=$(( $(date +%s) + c )); while [ $(date +%s) -lt $end ]; do xdotool key ${b//,/ }; echo "spam $(date +%s.%N)" >> "$OUTD/$P.spam"; sleep 0.1; done ) &;;
    type) xdotool type "$b";;
    rel) xdotool mousemove_relative -- "$b" "$c";;
    wheel) for i in $(seq 1 $b); do xdotool click 4; sleep 0.05; done;;
    wheelout) for i in $(seq 1 $b); do xdotool click 5; sleep 0.05; done;;
    rec) ffmpeg -loglevel error -y -f x11grab -framerate 12 -video_size "$SZ" -i "$D" -t "$c" -vf scale=960:-2 -c:v libx264 -preset veryfast -crf 30 -pix_fmt yuv420p "$OUTD/$P-$b.mp4" </dev/null >/dev/null 2>&1 &;;
  esac
  kill -0 $CP 2>/dev/null || { echo "client died at $a $b"; break; }
done < "$ACT"
kill $CP 2>/dev/null; sleep 1; kill $XP 2>/dev/null; wait 2>/dev/null
ls "$UD" > "$OUTD/$P.userdir.txt"; env | grep -c "^POWRUSH_" > "$OUTD/$P.powrush_env_count" || true; cp "$UD/powrush_local_session.json" "$OUTD/$P.session.json" 2>/dev/null; echo done "$P"
