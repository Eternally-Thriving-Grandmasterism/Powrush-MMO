#!/usr/bin/env bash
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
for k in $(env | cut -d= -f1 | grep '^POWRUSH_' || true); do unset "$k"; done
G=/workspace/reports/salvage-1/gates
export CARGO_TARGET_DIR=/workspace/fd1-target
if pgrep -x cargo >/dev/null 2>&1 || pgrep -x rustc >/dev/null 2>&1; then echo "ABORT: cargo running"; pgrep -af 'cargo|rustc'; exit 1; fi
FILES=(
  client/src/forge.rs
  client/src/hud_presets.rs
  client/src/human_inventory.rs
  client/src/hunt_skin.rs
  client/src/lib.rs
  client/src/local_session_persist.rs
  client/src/local_settings.rs
  client/src/loot_plus.rs
  client/src/ore_vein.rs
  client/src/salvage.rs
  client/src/title_screen.rs
  shared/local_settings.rs
)
echo "=== BUILD MAIN ==="
cd /workspace/cook/sv1-main
touch -c "${FILES[@]}"
cargo build -j2 -p powrush-client > "$G/build-main.log" 2>&1; echo "build rc=$?"
cp /workspace/fd1-target/debug/powrush-client /workspace/cook/sv1-bins/main
echo "=== MAIN BASELINE ==="
cargo test -j2 -p powrush-client --lib > "$G/main-lib.log" 2>&1; echo "lib rc=$?"
cargo test -j2 --workspace > "$G/main-ws-off.log" 2>&1; echo "ws rc=$?"
POWRUSH_AUDIO=on cargo test -j2 --workspace > "$G/main-ws-on.log" 2>&1; echo "wson rc=$?"
cargo clippy -j2 -p powrush-client --lib --tests > "$G/main-clippy.log" 2>&1; echo "clippy rc=$?"
cargo fmt --all -- --check > "$G/main-fmt.log" 2>&1; echo "fmt rc=$?"
git status --short > "$G/main-status.txt"
echo "=== BINARY STRINGS ==="
python3 - <<'PY' > "$G/strings.txt"
hb = open("/workspace/cook/sv1-bins/head", "rb").read()
mb = open("/workspace/cook/sv1-bins/main", "rb").read()
for pat in ["Salvaged · ", "HIGH-QUALITY SALVAGE WARNING", "Confirm Salvage", "Guard: ", "salvage_double_confirm", "Bandage", "Inventory full"]:
    p = pat.encode()
    print(f"{pat!r}: main={mb.count(p)} head={hb.count(p)}")
PY
cat "$G/strings.txt"
sha256sum /workspace/cook/sv1-bins/head /workspace/cook/sv1-bins/main
echo done > "$G/gates.done"
