#!/usr/bin/env bash
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
for k in $(env | cut -d= -f1 | grep '^POWRUSH_' || true); do unset "$k"; done
G=/workspace/reports/bandage-use-1/gates
mkdir -p "$G" /workspace/cook/bu1-bins
export CARGO_TARGET_DIR=/workspace/fd1-target
if pgrep -x cargo >/dev/null 2>&1 || pgrep -x rustc >/dev/null 2>&1; then echo "ABORT: cargo running"; pgrep -af 'cargo|rustc'; exit 1; fi
rustc --version | tee "$G/rustc.txt"
FILES=(client/src/combat_bars.rs client/src/hud_presets.rs client/src/human_inventory.rs client/src/hunt_skin.rs client/src/local_session_persist.rs client/src/loot_plus.rs client/src/salvage.rs)
cd /workspace/cook/bu1-head
git checkout -q --detach 1d99fdfa133d066d19037aaf095f65c4d159a49b
echo "=== BUILD HEAD ==="
touch -c "${FILES[@]}"
cargo build -j2 -p powrush-client > "$G/build-head.log" 2>&1; echo "build rc=$?"
cp /workspace/fd1-target/debug/powrush-client /workspace/cook/bu1-bins/head
echo "=== HEAD TESTS ==="
cargo test -j2 -p powrush-client --lib > "$G/head-lib.log" 2>&1; echo "lib rc=$?"
cargo test -j2 -p powrush-client --lib --no-default-features > "$G/head-lib-nodefault.log" 2>&1; echo "lib nodefault rc=$?"
cargo test -j2 --workspace > "$G/head-ws-off.log" 2>&1; echo "ws rc=$?"
POWRUSH_AUDIO=on cargo test -j2 --workspace > "$G/head-ws-on.log" 2>&1; echo "wson rc=$?"
cargo test -j2 --workspace bu1_ > "$G/head-bu1_all.log" 2>&1; echo "bu1 all rc=$?"
for t in bu1_bandage_heals_60_clamps_to_max_and_decrements bu1_bandage_gate_requires_injured_and_carried bu1_bandage_toast_passes_clean_hide_and_rejects_invalid bu1_partial_cap_salvage_returns_inventory_full_without_destroying_gear bu1_materials_line_hides_zero_scrap_and_hide bu1_use_bandage_button_zero_greyed_and_heals_on_click bu1_hotkey_b_heals_in_world_and_when_inventory_open_and_respects_typing_gates bu1_inventory_anchor_lowered_and_legend_lists_live_controls bu1_bandage_use_marks_dirty_and_persists_decremented_count; do
  cargo test -j2 -p powrush-client --lib "$t" > "$G/head-$t.log" 2>&1; echo "$t rc=$?"
done
for p in sv1_ lp1_ gf1_ fg1_ ov1_ inv1_; do
  cargo test -j2 --workspace "$p" > "$G/head-$p.log" 2>&1; echo "$p rc=$?"
done
echo "=== HEAD CLIPPY + FMT ==="
cargo clippy -j2 -p powrush-client --lib --tests > "$G/head-clippy.log" 2>&1; echo "clippy rc=$?"
cargo fmt --all -- --check > "$G/head-fmt.log" 2>&1; echo "fmt rc=$?"
git status --short > "$G/head-status.txt"
echo done > "$G/head.done"
echo "HEAD GATES DONE"
