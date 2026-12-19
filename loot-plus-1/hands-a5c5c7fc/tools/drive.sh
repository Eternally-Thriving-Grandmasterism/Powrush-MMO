#!/usr/bin/env bash
# Hands LOOT-PLUS-1 capture harness, adapted from Core's drive-lp1x.sh (SEED=none: never copies f-book fixtures)
# usage: drive.sh <bin> <outdir> <prefix> <preset> <actions-file> <display>
set -uo pipefail
BIN="$1"; OUTD="$2"; P="$3"; PRESET="$4"; ACT="$5"; D="${6:-:335}"
SZ=1280x800
mkdir -p "$OUTD"
for k in $(env | cut -d= -f1 | grep '^POWRUSH_'); do unset "$k"; done
[ "${AUDIO_ON:-0}" = "1" ] && export POWRUSH_AUDIO=on
export POWRUSH_NET=off WGPU_BACKEND=vulkan BEVY_ASSET_ROOT="$ROOT"
if [ -n "${USERDIR:-}" ]; then mkdir -p "$USERDIR"; export POWRUSH_USER_DIR="$USERDIR"; else export POWRUSH_USER_DIR="$(mktemp -d /tmp/lp1h-user-XXXX)"; fi
[ -n "${FINDS:-}" ] && printf '%s\n' "$FINDS" > "$POWRUSH_USER_DIR/powrush_finds.json"
[ -n "${SESSION:-}" ] && cp "$SESSION" "$POWRUSH_USER_DIR/powrush_local_session.json"
printf '{"schema":"powrush_settings_v1","age_confirmed":true,"graphics_preset":"%s","brightness":1.0,"graphics_banner_seen":true,"hud_preset":"%s"}\n' "$PRESET" "${HUDP:-classic}" > "$POWRUSH_USER_DIR/powrush_settings.json"
export XDG_RUNTIME_DIR=/tmp/xdg-runtime-lp1h; mkdir -p "$XDG_RUNTIME_DIR"; chmod 700 "$XDG_RUNTIME_DIR"
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
Xvfb "$D" -screen 0 "${SZ}x24" -ac +extension GLX +render -noreset >/dev/null 2>&1 & XP=$!
sleep 2; export DISPLAY="$D"
( cd "$ROOT" && exec "$BIN" ) > "$OUTD/$P.client.log" 2>&1 & CP=$!
for i in $(seq 1 120); do xdotool search --name Powrush >/dev/null 2>&1 && break; kill -0 $CP 2>/dev/null || { echo "client died"; kill $XP; exit 1; }; sleep 1; done
wid=$(xdotool search --name Powrush | head -1)
xdotool windowmove "$wid" 0 0 windowsize --sync "$wid" 1280 800
xdotool windowfocus --sync "$wid" 2>/dev/null || true
xdotool mousemove 640 400
sleep 12
while read -r a b c; do
  [ -z "$a" ] && continue
  case "$a" in
    sleep) sleep "$b";;
    key) xdotool key "$b";;
    down) xdotool keydown "$b";;
    up) xdotool keyup "$b";;
    hold) xdotool keydown "$b"; sleep "$c"; xdotool keyup "$b";;
    click) xdotool mousemove "$b" "$c" click 1;;
    shot) ffmpeg -loglevel error -y -f x11grab -video_size "$SZ" -i "$D" -frames:v 1 "$OUTD/$P-$b.jpg";;
  esac
  kill -0 $CP 2>/dev/null || { echo "client died at $a $b"; break; }
done < "$ACT"
sleep 1
cp "$POWRUSH_USER_DIR/powrush_local_session.json" "$OUTD/$P.session.json" 2>/dev/null || true
ls "$POWRUSH_USER_DIR" > "$OUTD/$P.userdir.txt" 2>/dev/null || true
kill $CP 2>/dev/null || true; sleep 1; kill $XP 2>/dev/null || true; wait 2>/dev/null || true
[ -n "${USERDIR:-}" ] || rm -rf "$POWRUSH_USER_DIR"
echo "done $P ($PRESET)"
