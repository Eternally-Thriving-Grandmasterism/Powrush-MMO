#!/usr/bin/env bash
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
for k in $(env | cut -d= -f1 | grep '^POWRUSH_' || true); do unset "$k"; done
G=/workspace/reports/salvage-1/gates
export CARGO_TARGET_DIR=/workspace/fd1-target
if pgrep -x cargo >/dev/null 2>&1 || pgrep -x rustc >/dev/null 2>&1; then echo "ABORT: cargo running"; pgrep -af 'cargo|rustc'; exit 1; fi
rustc --version | tee "$G/rustc.txt"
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
cd /workspace/cook/sv1
git checkout -q --detach 3eff4d1c5c346f0946e8ce63103fa58a5f6d5fd4
echo "=== BUILD HEAD ==="
touch -c "${FILES[@]}"
cargo build -j2 -p powrush-client > "$G/build-head.log" 2>&1; echo "build rc=$?"
cp /workspace/fd1-target/debug/powrush-client /workspace/cook/sv1-bins/head
echo "=== HEAD TESTS ==="
cargo test -j2 -p powrush-client --lib > "$G/head-lib.log" 2>&1; echo "lib rc=$?"
cargo test -j2 --workspace > "$G/head-ws-off.log" 2>&1; echo "ws rc=$?"
POWRUSH_AUDIO=on cargo test -j2 --workspace > "$G/head-ws-on.log" 2>&1; echo "wson rc=$?"
for t in sv1_ordinary_plus1_salvages_in_one_click_and_awards_scrap sv1_high_quality_requires_two_step_distinct_style_confirmation sv1_setting_modes_control_double_confirm_threshold sv1_cap_full_does_not_consume_item_and_toasts_pass_clean_hud sv1_zero_greyed_buttons_gate_and_priority_order sv1_i1_inventory_salvage_and_distinct_double_confirm_ui sv1_bandages_roundtrip_and_old_save_loads_zero; do
  cargo test -j2 -p powrush-client --lib "$t" > "$G/head-$t.log" 2>&1; echo "$t rc=$?"
done
cargo test -j2 -p powrush-shared --lib sv1_salvage_double_confirm_setting_roundtrips_and_defaults > "$G/head-sv1_salvage_double_confirm_setting_roundtrips_and_defaults.log" 2>&1; echo "shared sv1 rc=$?"
cargo test -j2 --workspace sv1_ > "$G/head-sv1_all.log" 2>&1; echo "sv1 all rc=$?"
for p in lp1_ gf1_ fg1_ ov1_ inv1_; do
  cargo test -j2 --workspace "$p" > "$G/head-$p.log" 2>&1; echo "$p rc=$?"
done
echo "=== HEAD CLIPPY + FMT ==="
cargo clippy -j2 -p powrush-client --lib --tests > "$G/head-clippy.log" 2>&1; echo "clippy rc=$?"
cargo fmt --all -- --check > "$G/head-fmt.log" 2>&1; echo "fmt rc=$?"
git status --short > "$G/head-status.txt"
echo done > "$G/head.done"
echo "HEAD GATES DONE"
