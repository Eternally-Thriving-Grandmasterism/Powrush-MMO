#!/usr/bin/env bash
set -euo pipefail
ROOT="${1:?usage: $0 <extracted-dist-dir> [out-dir]}"
OUT="${2:-${ROOT}/media-capture-frames}"
CLIENT="${POWRUSH_MENU_BIN:-${ROOT}/powrush-client}"
[[ -x "$CLIENT" ]] || { echo "FAIL: missing $CLIENT" >&2; exit 1; }

if [[ "${POWRUSH_CAPTURE_MENU:-0}" == "1" ]]; then
  # MENU-HARNESS-1 opt-in menu-matrix capture mode (builder-run; default CI path below is unchanged).
  PRESETS="${POWRUSH_MENU_PRESETS:-classic minimal}"
  SIZES="${POWRUSH_MENU_SIZES:-1920x1080 2560x1440 3840x2160}"
  SURFACES="${POWRUSH_MENU_SURFACES:-title creator pause settings keybinds}"
  D="${POWRUSH_DISPLAY:-:219}"
  DL="${POWRUSH_CAPTURE_DEADLINE:-120}"
  SHA="${POWRUSH_CAPTURE_SHA:-unknown}"
  mkdir -p "$OUT"
  if [[ -z "${VK_ICD_FILENAMES:-}" ]]; then
    for icd in /usr/share/vulkan/icd.d/lvp_icd*.json; do [[ -f "$icd" ]] && export VK_ICD_FILENAMES="$icd" && break; done
  fi
  [[ -n "${VK_ICD_FILENAMES:-}" && -f "${VK_ICD_FILENAMES}" ]] || { echo "FAIL: lavapipe ICD missing (set VK_ICD_FILENAMES)" >&2; exit 1; }
  USE_IM=0
  if command -v import >/dev/null && command -v identify >/dev/null && command -v convert >/dev/null; then
    USE_IM=1
  elif command -v ffmpeg >/dev/null && command -v python3 >/dev/null; then
    USE_IM=0
  else
    echo "FAIL: need imagemagick (import/identify/convert) or ffmpeg+python3" >&2; exit 1
  fi
  MH_XVFB_PID=""
  MH_CLIENT_PID=""
  MH_TMP_DIRS=()
  mh_cleanup() {
    if [[ -n "$MH_CLIENT_PID" ]]; then kill "$MH_CLIENT_PID" 2>/dev/null || true; wait "$MH_CLIENT_PID" 2>/dev/null || true; MH_CLIENT_PID=""; fi
    if [[ -n "$MH_XVFB_PID" ]]; then kill "$MH_XVFB_PID" 2>/dev/null || true; wait "$MH_XVFB_PID" 2>/dev/null || true; MH_XVFB_PID=""; fi
    for d in "${MH_TMP_DIRS[@]:-}"; do [[ -n "$d" && -d "$d" ]] && rm -rf "$d"; done
  }
  trap mh_cleanup EXIT INT TERM
  mh_grab() {
    local dst="$1" w="$2" h="$3"
    if [[ "$USE_IM" -eq 1 ]]; then
      DISPLAY="$D" import -window root "$dst"
    else
      ffmpeg -nostdin -loglevel error -y -f x11grab -video_size "${w}x${h}" -i "$D" -frames:v 1 "$dst"
    fi
  }
  mh_inspect() {
    # Prints: W H COLOURS UNIFORM_EDGES
    local img="$1" w="$2" h="$3"
    if [[ "$USE_IM" -eq 1 ]]; then
      local dims k edges="" e c
      dims="$(identify -format '%wx%h' "$img")"
      k="$(convert "$img" -format %k info:)"
      for e in "East:8x${h}" "South:${w}x8" "West:8x${h}" "North:${w}x8"; do
        c="$(convert "$img" -gravity "${e%%:*}" -crop "${e#*:}+0+0" +repage -format %k info:)"
        [[ "$c" -le 1 ]] && edges="${edges:+${edges},}${e%%:*}"
      done
      printf '%s %s %s\n' "$dims" "$k" "${edges:-none}"
    else
      python3 - "$img" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("RGB")
w, h = im.size
colors = im.getcolors(maxcolors=257)
k = 257 if colors is None else len(colors)
edges = []
for name, box in [("East", (max(0, w - 8), 0, w, h)), ("South", (0, max(0, h - 8), w, h)), ("West", (0, 0, min(8, w), h)), ("North", (0, 0, w, min(8, h)))]:
    ec = im.crop(box).getcolors(maxcolors=2)
    if ec is not None and len(ec) <= 1:
        edges.append(name)
print(f"{w}x{h} {k} {','.join(edges) if edges else 'none'}")
PY
    fi
  }
  mh_start_xvfb() {
    local w="$1" h="$2"
    if [[ -n "$MH_XVFB_PID" ]]; then kill "$MH_XVFB_PID" 2>/dev/null || true; wait "$MH_XVFB_PID" 2>/dev/null || true; MH_XVFB_PID=""; fi
    Xvfb "$D" -screen 0 "${w}x${h}x24" -ac +extension GLX +render -noreset >/dev/null 2>&1 &
    MH_XVFB_PID=$!
    sleep 2
    export DISPLAY="$D"
  }
  mh_stop_client() {
    if [[ -n "$MH_CLIENT_PID" ]]; then kill "$MH_CLIENT_PID" 2>/dev/null || true; wait "$MH_CLIENT_PID" 2>/dev/null || true; MH_CLIENT_PID=""; fi
  }
  mh_tap() {
    local key="$1" wait_s="${2:-$MH_NAV_WAIT}" wid
    wid="$(DISPLAY="$D" xdotool search --name Powrush 2>/dev/null | head -1 || true)"
    [[ -z "$wid" ]] || DISPLAY="$D" xdotool windowfocus --sync "$wid"
    DISPLAY="$D" xdotool keydown "$key"; sleep 0.5; DISPLAY="$D" xdotool keyup "$key"; sleep "$wait_s"
  }
  mh_seed_dir() {
    local preset="$1" mode="$2" dir extra=""
    dir="$(mktemp -d)"
    if [[ -n "${POWRUSH_MENU_HUD_SCALE:-}" ]]; then extra="${extra},\"hud_scale\":${POWRUSH_MENU_HUD_SCALE}"; fi
    if [[ -n "${POWRUSH_MENU_HUD_AUTO:-}" ]]; then extra="${extra},\"hud_scale_auto\":${POWRUSH_MENU_HUD_AUTO}"; fi
    if [[ -n "${POWRUSH_MENU_TEXT_SCALE:-}" ]]; then extra="${extra},\"text_scale\":${POWRUSH_MENU_TEXT_SCALE}"; fi
    # The caller registers this directory: command substitution runs in a subshell.
    if [[ "$mode" == "returning" ]]; then
      printf '{"schema":"powrush_settings_v1","age_confirmed":true,"hud_preset":"%s","graphics_preset":"medium","show_gameplay_tips":false,"comfort_graphics_banner_dismissed":true%s}\n' "$preset" "$extra" >"$dir/powrush_settings.json"
      printf '%s\n' '{"schema":"powrush_persona_v1","persona":{"mechanical_race":"Human","body_kit":{"height_band_min":0.85,"height_band_max":1.15,"reach":1.0},"presentation":{"given_name":"Mate","pronouns":"","people":"Unset","class":"Legionnaire","gear_cut":"FollowBuild","phenotype":{"skin_melanin":0.5,"undertone":0.5,"hair_curl":0.5,"hair_density":0.5,"hair_color":0.5,"eye_fold":0.5,"iris_color":0.5,"nose_scale":0.5,"lip_scale":0.5,"jaw_scale":0.5,"height_within_band":0.5,"build_within_band":0.5,"age_presentation":0.5,"scars":false,"vitiligo":false,"freckles":false,"assistive_cane":false,"residual_limb":false},"story":{"player_text":"","ai_assist_used":false,"model_id":null,"player_accepted":false,"shared_in_world":"Private"},"dress_intent":null}}}' >"$dir/powrush_persona.json"
      printf '%s\n' '{"v":1,"seen":["Human"]}' >"$dir/powrush_racial_intro.json"
    else
      printf '{"schema":"powrush_settings_v1","age_confirmed":true,"hud_preset":"%s","graphics_preset":"medium","comfort_graphics_banner_dismissed":true%s}\n' "$preset" "$extra" >"$dir/powrush_settings.json"
    fi
    printf '%s\n' "$dir"
  }
  mh_wait_rendered() {
    local w="$1" h="$2" end_s=$((SECONDS + DL)) k=""
    while (( SECONDS < end_s )); do
      kill -0 "$MH_CLIENT_PID" 2>/dev/null || return 1
      mh_grab "${OUT}/.probe.png" "$w" "$h"
      read -r _dims k _edges < <(mh_inspect "${OUT}/.probe.png" "$w" "$h")
      [[ -n "$k" && "$k" -gt 256 ]] && return 0
      sleep 2
    done
    return 1
  }
  mh_launch() {
    local udir="$1" w="$2" h="$3" log="$4" q2="$5"
    local xdg; xdg="$(mktemp -d)"; chmod 700 "$xdg"; MH_TMP_DIRS+=("$xdg")
    export POWRUSH_NET=off POWRUSH_AUDIO=off POWRUSH_USER_DIR="$udir" WGPU_BACKEND=vulkan XDG_RUNTIME_DIR="$xdg"
    if [[ "$q2" == "1" ]]; then export POWRUSH_Q2_FRAME="${OUT}/.q2skip.png"; else unset POWRUSH_Q2_FRAME || true; fi
    (cd "$ROOT" && exec "$CLIENT") >"$log" 2>&1 &
    MH_CLIENT_PID=$!
    local start_s="$SECONDS" end_s=$((SECONDS + DL)) wid=""
    while (( SECONDS < end_s )); do
      kill -0 "$MH_CLIENT_PID" 2>/dev/null || return 1
      wid="$(DISPLAY="$D" xdotool search --name Powrush 2>/dev/null | head -1 || true)"
      [[ -n "$wid" ]] && break
      sleep 1
    done
    [[ -n "$wid" ]] || return 1
    DISPLAY="$D" xdotool windowmove "$wid" 0 0 windowsize --sync "$wid" "$w" "$h" windowfocus --sync "$wid" || return 1
    DISPLAY="$D" xdotool mousemove 5 5
    # The first non-uniform frame can contain only the pointer. Allow startup to finish.
    local remaining=$((MH_START_WAIT - (SECONDS - start_s)))
    (( remaining <= 0 )) || sleep "$remaining"
    mh_wait_rendered "$w" "$h" || return 1
    sleep 3
    kill -0 "$MH_CLIENT_PID" 2>/dev/null
  }
  MANIFEST="${OUT}/MANIFEST.tsv"
  printf 'sha\tpreset\tresolution\tsurface\tfile\tstatus\tcolours\tmanual_review\tnote\n' >"$MANIFEST"
  FAILS=0
  mh_record() {
    local preset="$1" w="$2" h="$3" surface="$4" dst="$5" note="${6:-ok}"
    mh_wait_rendered "$w" "$h" || true
    mh_grab "$dst" "$w" "$h"
    read -r dims k edges < <(mh_inspect "$dst" "$w" "$h")
    local status="pass" review="none" saved
    saved="$(sed -n 's/.*"hud_preset"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' "$POWRUSH_USER_DIR/powrush_settings.json" | head -1)"
    note="${note};saved_preset=${saved:-missing};hud_scale=${POWRUSH_MENU_HUD_SCALE:-default};hud_auto=${POWRUSH_MENU_HUD_AUTO:-default}"
    if [[ "$dims" != "${w}x${h}" ]]; then
      status="fail_size"; FAILS=$((FAILS + 1))
    elif [[ "$k" -le 256 ]]; then
      status="fail_blank"; FAILS=$((FAILS + 1))
    elif [[ "$saved" != "$preset" ]]; then
      status="fail_preset"; FAILS=$((FAILS + 1))
    elif [[ "$edges" != "none" ]]; then
      review="uniform_outer_edge:${edges}"
    fi
    printf '%s\t%s\t%sx%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$SHA" "$preset" "$w" "$h" "$surface" "$(basename "$dst")" "$status" "$k" "$review" "$note" >>"$MANIFEST"
  }
  for sz in $SIZES; do
    W="${sz%x*}"; H="${sz#*x}"
    MH_START_WAIT=30; MH_NAV_WAIT=4; MH_YARD_WAIT=12
    if (( W * H > 1920 * 1080 )); then
      MH_START_WAIT=40; MH_NAV_WAIT=5; MH_YARD_WAIT=16
    fi
    if (( W * H >= 3840 * 2160 )); then
      MH_START_WAIT=60; MH_NAV_WAIT=8; MH_YARD_WAIT=25
    fi
    mh_start_xvfb "$W" "$H"
    for preset in $PRESETS; do
      if [[ " $SURFACES " == *" splash "* ]]; then
        udir="$(mh_seed_dir "$preset" returning)"; MH_TMP_DIRS+=("$udir")
        xdg_s="$(mktemp -d)"; chmod 700 "$xdg_s"; MH_TMP_DIRS+=("$xdg_s")
        export POWRUSH_NET=off POWRUSH_AUDIO=off POWRUSH_USER_DIR="$udir" WGPU_BACKEND=vulkan XDG_RUNTIME_DIR="$xdg_s"
        unset POWRUSH_Q2_FRAME POWRUSH_CAPTURE_NO_UI || true
        (cd "$ROOT" && exec "$CLIENT") >"${OUT}/.client-${preset}-${sz}-splash.log" 2>&1 &
        MH_CLIENT_PID=$!
        end_s=$((SECONDS + DL)); wid=""; grabbed=0
        while (( SECONDS < end_s )); do
          kill -0 "$MH_CLIENT_PID" 2>/dev/null || break
          wid="$(DISPLAY="$D" xdotool search --name Powrush 2>/dev/null | head -1 || true)"
          if [[ -n "$wid" ]]; then
            DISPLAY="$D" xdotool windowmove "$wid" 0 0 windowsize --sync "$wid" "$W" "$H" || true
            break
          fi
          sleep 0.2
        done
        if [[ -n "$wid" ]]; then
          DISPLAY="$D" xdotool mousemove 5 5 || true
          for _ in $(seq 1 60); do
            kill -0 "$MH_CLIENT_PID" 2>/dev/null || break
            mh_grab "${OUT}/menu-${preset}-${sz}-splash.png" "$W" "$H"
            read -r _dims k _edges < <(mh_inspect "${OUT}/menu-${preset}-${sz}-splash.png" "$W" "$H")
            if [[ -n "$k" && "$k" -gt 8 ]]; then grabbed=1; break; fi
            sleep 0.2
          done
        fi
        if [[ "$grabbed" == "1" ]]; then
          printf '%s\t%s\t%sx%s\tsplash\tmenu-%s-%s-splash.png\tpass\t%s\tnone\tearly_splash;hud_scale=%s;hud_auto=%s\n' "$SHA" "$preset" "$W" "$H" "$preset" "$sz" "$k" "${POWRUSH_MENU_HUD_SCALE:-default}" "${POWRUSH_MENU_HUD_AUTO:-default}" >>"$MANIFEST"
        else
          printf '%s\t%s\t%sx%s\tsplash\tmenu-%s-%s-splash.png\tfail_blank\t0\tsplash_missed\tearly_splash\n' "$SHA" "$preset" "$W" "$H" "$preset" "$sz" >>"$MANIFEST"
          FAILS=$((FAILS + 1))
        fi
        mh_stop_client
      fi
      if [[ " $SURFACES " == *" creator "* ]]; then
        udir="$(mh_seed_dir "$preset" fresh)"; MH_TMP_DIRS+=("$udir")
        if mh_launch "$udir" "$W" "$H" "${OUT}/.client-${preset}-${sz}-creator.log" 0; then
          mh_record "$preset" "$W" "$H" creator "${OUT}/menu-${preset}-${sz}-creator.png" "first_run_creator"
        else
          printf '%s\t%s\t%s\tcreator\tmenu-%s-%s-creator.png\tfail_launch\t0\tlaunch_failed\tsession_failed\n' "$SHA" "$preset" "$sz" "$preset" "$sz" >>"$MANIFEST"
          FAILS=$((FAILS + 1))
        fi
        mh_stop_client
      fi
      if [[ " $SURFACES " == *" title "* || " $SURFACES " == *" settings "* || " $SURFACES " == *" settings-hud "* || " $SURFACES " == *" pause "* || " $SURFACES " == *" keybinds "* ]]; then
      udir="$(mh_seed_dir "$preset" returning)"; MH_TMP_DIRS+=("$udir")
      if mh_launch "$udir" "$W" "$H" "${OUT}/.client-${preset}-${sz}-main.log" 1; then
        if [[ " $SURFACES " == *" title "* ]]; then
          mh_record "$preset" "$W" "$H" title "${OUT}/menu-${preset}-${sz}-title.png" "title_before_return"
        fi
        if [[ " $SURFACES " == *" settings "* ]]; then
          mh_tap 3
          mh_record "$preset" "$W" "$H" settings "${OUT}/menu-${preset}-${sz}-settings.png" "title_digit3_settings"
          mh_tap Escape
        fi
        if [[ " $SURFACES " == *" settings-hud "* ]]; then
          mh_tap 3
          mh_tap Tab
          mh_tap Tab
          mh_record "$preset" "$W" "$H" settings-hud "${OUT}/menu-${preset}-${sz}-settings-hud.png" "title_digit3_tab2_hud"
          mh_tap Escape
        fi
        if [[ " $SURFACES " == *" pause "* || " $SURFACES " == *" keybinds "* ]]; then
          mh_tap Return "$MH_YARD_WAIT"
          if [[ " $SURFACES " == *" pause "* ]]; then
            mh_tap Escape
            mh_record "$preset" "$W" "$H" pause "${OUT}/menu-${preset}-${sz}-pause.png" "yard_esc_pause"
            mh_tap Escape
          fi
          if [[ " $SURFACES " == *" keybinds "* ]]; then
            mh_tap o
            mh_record "$preset" "$W" "$H" keybinds "${OUT}/menu-${preset}-${sz}-keybinds.png" "yard_o_keybinds"
          fi
        fi
      else
        for s in title settings settings-hud pause keybinds; do
          [[ " $SURFACES " == *" $s "* ]] || continue
          printf '%s\t%s\t%s\t%s\tmenu-%s-%s-%s.png\tfail_launch\t0\tlaunch_failed\tsession_failed\n' "$SHA" "$preset" "$sz" "$s" "$preset" "$sz" "$s" >>"$MANIFEST"
          FAILS=$((FAILS + 1))
        done
      fi
      mh_stop_client
      fi
    done
  done
  rm -f "${OUT}/.probe.png" "${OUT}/.q2skip.png"
  [[ "$FAILS" -eq 0 ]] || { echo "FAIL: ${FAILS} menu-matrix captures failed (see $MANIFEST)" >&2; exit 1; }
  echo "PASS: menu-matrix captures written to $OUT (manifest: $MANIFEST)"
  exit 0
fi
command -v import >/dev/null && command -v identify >/dev/null && command -v convert >/dev/null \
  || { echo "FAIL: need imagemagick import/identify/convert" >&2; exit 1; }
grab() { import -window root "$1"; }; mkdir -p "$OUT"
export POWRUSH_NET=off POWRUSH_USER_DIR="$(mktemp -d)" WGPU_BACKEND=vulkan
mkdir -p "$POWRUSH_USER_DIR"; printf '%s\n' '{"schema":"powrush_settings_v1","age_confirmed":true}' >"$POWRUSH_USER_DIR/powrush_settings.json"
export POWRUSH_Q2_FRAME="${OUT}/.q2skip.png"
D="${POWRUSH_DISPLAY:-:199}"; W="${POWRUSH_CAPTURE_W:-1920}" H="${POWRUSH_CAPTURE_H:-1080}" N="${POWRUSH_CAPTURE_N:-6}" DL="${POWRUSH_CAPTURE_DEADLINE:-150}"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/tmp/xdg-runtime}"; mkdir -p "$XDG_RUNTIME_DIR" && chmod 700 "$XDG_RUNTIME_DIR"
for icd in /usr/share/vulkan/icd.d/lvp_icd*.json; do [[ -f "$icd" ]] && export VK_ICD_FILENAMES="$icd" && break; done
[[ -n "${VK_ICD_FILENAMES:-}" ]] || { echo "FAIL: lavapipe ICD missing" >&2; exit 1; }
if ! DISPLAY="$D" xdpyinfo >/dev/null 2>&1; then Xvfb "$D" -screen 0 "${W}x${H}x24" -ac +extension GLX +render -noreset >/dev/null 2>&1 & sleep 2; fi
export DISPLAY="$D"
(cd "$ROOT" && exec ./powrush-client) > >(tee "${OUT}/.client.log") 2>&1 & pid=$!
end=$((SECONDS + DL)); up=0
while ((SECONDS < end )); do
  kill -0 "$pid" 2>/dev/null || { echo "FAIL: client died before window" >&2; exit 1; }
  xwininfo -root -tree 2>/dev/null | grep -qi Powrush && { up=1; break; }
  sleep 1
done
[[ "$up" -eq 1 ]] || { echo "FAIL: Powrush window missing" >&2; exit 1; }
wid=$(xdotool search --name Powrush 2>/dev/null | head -1 || true); [[ -n "$wid" ]] || { echo "FAIL: no Powrush window id" >&2; exit 1; }
xdotool windowmove "$wid" 0 0 windowsize --sync "$wid" "$W" "$H" windowfocus --sync "$wid" || { echo "FAIL: xdotool resize/focus" >&2; exit 1; }
echo "window ${wid} resized to $(xwininfo -id "$wid" | awk '/Width:/{w=$2} /Height:/{h=$2} END{print w "x" h}')" >&2
settle_end=$end; ready=0; sleep 2
while (( SECONDS < settle_end )); do
  kill -0 "$pid" 2>/dev/null || { echo "FAIL: client died before settle" >&2; exit 1; }
  grab "${OUT}/.probe.png"
  k=$(convert "${OUT}/.probe.png" -format %k info:); echo "probe colours=${k}" >&2
  [[ "$k" -gt 1 ]] && { ready=1; break; }
  (( SECONDS + 3 < settle_end )) || break; sleep 3
done
[[ "$ready" -eq 1 ]] || { echo "FAIL: never got a multi-colour frame" >&2; exit 1; }
until grab "${OUT}/.pre.png"; (( $(convert "${OUT}/.pre.png" -format %k info:) > 256 )); do (( SECONDS + 2 < end )) || { echo "FAIL: no rendered pre-Return frame" >&2; exit 1; }; sleep 2; done
echo "pre frame $(identify -format '%wx%h' "${OUT}/.pre.png") colours=$(convert "${OUT}/.pre.png" -format %k info:); sending XTEST Return" >&2; xdotool key Return; sleep 3
# CI-CAPTURE-LETTERBOX-1: since RACIAL-STARTERS-1 the first yard entry plays the
# letterboxed homeland flyover intro, whose solid bottom bar (214 px) blanks the
# South edge (frame 1, or frame 2 on 57197ed9). If a captured frame shows that
# blank South edge while the intro can still be skipped, press Space (the
# intro's own "Skip Intro (Space / Esc)" key), wait out the 1.1 s handoff and
# grab the same frame again. Every check below still runs on the final grab.
bar_k() { convert "$1" -gravity "$2" -crop "${W}x8+0+0" +repage -format %k info:; }
# The intro is up while either letterbox bar leaves its edge blank.
bars_blank() { (( $(bar_k "$1" South) <= 1 || $(bar_k "$1" North) <= 1 )); }
skipped=0
for n in $(seq 1 "$N"); do
  (( SECONDS < end )) || { echo "FAIL: deadline before frame $n" >&2; exit 1; }
  kill -0 "$pid" 2>/dev/null || { echo "FAIL: client died before frame $n" >&2; exit 1; }
  f="${OUT}/frame-$(printf '%02d' "$n").png"; grab "$f"
  if (( skipped == 0 )) && [[ "$(identify -format '%wx%h' "$f")" == "${W}x${H}" ]] && bars_blank "$f"; then
    skipped=1
    echo "frame ${n} South/North edge colours=$(bar_k "$f" South)/$(bar_k "$f" North): letterboxed homeland flyover intro; sending XTEST space to Skip Intro" >&2
    xdotool key space; sleep 2
    while bars_blank "$f" && (( SECONDS + 1 < end )); do sleep 1; grab "$f"; done
    grab "$f"; echo "frame ${n} after Skip Intro South/North edge colours=$(bar_k "$f" South)/$(bar_k "$f" North)" >&2
  fi
  [[ "$(identify -format '%wx%h' "$f")" == "${W}x${H}" ]] || { echo "FAIL: not ${W}x${H}: $f" >&2; exit 1; }
  [[ "$(convert "$f" -format %k info:)" -gt 1 ]] || { echo "FAIL: single colour: $f" >&2; exit 1; }
  for e in "East:8x${H}" "South:${W}x8" "West:8x${H}" "North:${W}x8"; do c=$(convert "$f" -gravity "${e%%:*}" -crop "${e#*:}+0+0" +repage -format %k info:); echo "frame ${n} $(identify -format '%wx%h' "$f") ${e%%:*} edge colours=${c}" >&2; [[ "$c" -gt 1 ]] || { echo "FAIL: blank ${e%%:*} edge (window not ${W}x${H}?): $f" >&2; exit 1; }; done
  (( n < N && SECONDS + 3 < end )) && sleep 3
done
ae=$(compare -metric AE "${OUT}/.pre.png" "${OUT}/frame-01.png" null: 2>&1 | awk '{printf "%d", $1}' || true); echo "pre/post AE=${ae}" >&2
[[ "${ae:-0}" -gt 0 ]] || { echo "FAIL: frame-01 identical to pre-Return frame" >&2; exit 1; }
nu=$(grep -cF 'lived UI camera off (POWRUSH_CAPTURE_NO_UI)' "${OUT}/.client.log" || true); echo "powrush::capture no-UI line count=${nu} (want $([[ -n "${POWRUSH_CAPTURE_NO_UI:-}" ]] && echo 1 || echo 0))" >&2; [[ "$nu" == "$([[ -n "${POWRUSH_CAPTURE_NO_UI:-}" ]] && echo 1 || echo 0)" ]] || { echo "FAIL: powrush::capture no-UI line count ${nu}" >&2; exit 1; }
printf 'sha=%s\n%sx%s lavapipe yard frames after Return%s; not a real-GPU or store claim\n' "${POWRUSH_CAPTURE_SHA:-unknown}" "$W" "$H" "${POWRUSH_CAPTURE_NO_UI:+, UI camera off}" >"$OUT/CAPTURE-ID.txt"
kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; echo "PASS: ${N} ${W}x${H} frames after Return (pre/post AE=${ae}) in $OUT"
