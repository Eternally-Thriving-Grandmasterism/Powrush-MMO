#!/usr/bin/env bash
set -uo pipefail
ROOT="$1"; BIN="$2"; OUTD="$3"; P="$4"; HUD="$5"; ACT="$6"; D="${7:-:291}"
SZ=1280x800
mkdir -p "$OUTD"
for k in $(env | cut -d= -f1 | grep '^POWRUSH_' || true); do unset "$k"; done
export POWRUSH_NET=off WGPU_BACKEND=vulkan BEVY_ASSET_ROOT="$ROOT"
export POWRUSH_USER_DIR="$(mktemp -d /tmp/cmp1-user-XXXX)"
printf '{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"Vivid","brightness":1.0,"comfort_graphics_banner_dismissed":true,"hud_preset":"%s"}\n' "$HUD" > "$POWRUSH_USER_DIR/powrush_settings.json"
cp "$POWRUSH_USER_DIR/powrush_settings.json" "$OUTD/$P.settings-before.json"
export XDG_RUNTIME_DIR=/tmp/xdg-runtime-cmp1h; mkdir -p "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
Xvfb "$D" -screen 0 "${SZ}x24" -ac +extension GLX +render -noreset >/dev/null 2>&1 & XP=$!
sleep 2; export DISPLAY="$D"
( cd "$ROOT" && exec "$BIN" ) > "$OUTD/$P.client.log" 2>&1 & CP=$!
for i in $(seq 1 120); do xdotool search --name Powrush >/dev/null 2>&1 && break; kill -0 $CP 2>/dev/null || { echo "client died"; kill $XP; exit 1; }; sleep 1; done
wid=$(xdotool search --name Powrush | head -1)
xdotool windowmove "$wid" 0 0 windowsize --sync "$wid" 1280 800
xdotool windowfocus --sync "$wid" 2>/dev/null || true
xdotool mousemove 640 400
sleep 10
while read -r a b c d2; do
  [ -z "$a" ] && continue
  case "$a" in
    \#*) continue;;
    sleep) sleep "$b";;
    key) xdotool key "$b";;
    hold) xdotool keydown "$b"; sleep "$c"; xdotool keyup "$b";;
    down) xdotool keydown "$b";;
    up) xdotool keyup "$b";;
    wheel) for i in $(seq 1 "$c"); do xdotool click "$b"; sleep 0.12; done;;
    click) xdotool mousemove "$b" "$c" click 1;;
    shot) ffmpeg -loglevel error -y -f x11grab -video_size "$SZ" -i "$D" -frames:v 1 -q:v 2 "$OUTD/$P-$b.jpg";;
    burstbg) ( ffmpeg -loglevel error -y -f x11grab -framerate "${d2:-10}" -video_size "$SZ" -i "$D" -t "$c" -q:v 2 "$OUTD/$P-$b-%03d.jpg" & ) ;;
    burst) ffmpeg -loglevel error -y -f x11grab -framerate "${d2:-10}" -video_size "$SZ" -i "$D" -t "$c" -q:v 2 "$OUTD/$P-$b-%03d.jpg";;
  esac
  kill -0 $CP 2>/dev/null || { echo "client died at $a $b"; break; }
done < "$ACT"
sleep 2
cp "$POWRUSH_USER_DIR/powrush_settings.json" "$OUTD/$P.settings-after.json" 2>/dev/null || true
kill -TERM "$CP" 2>/dev/null || true; sleep 2; kill -KILL "$CP" 2>/dev/null || true
kill "$XP" 2>/dev/null || true; wait 2>/dev/null || true
rm -rf "$POWRUSH_USER_DIR"
echo "done $P ($HUD)"
