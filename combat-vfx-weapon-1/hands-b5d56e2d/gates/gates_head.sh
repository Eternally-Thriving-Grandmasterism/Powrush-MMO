#!/usr/bin/env bash
set -uo pipefail
export PATH="$HOME/.cargo/bin:$PATH"
for k in $(env | cut -d= -f1 | grep '^POWRUSH_' || true); do unset "$k"; done
G=/workspace/reports/combat-vfx-weapon-1/gates
mkdir -p "$G" /workspace/cook/cvw1-bins
export CARGO_TARGET_DIR=/workspace/fd1-target
if pgrep -x cargo >/dev/null 2>&1 || pgrep -x rustc >/dev/null 2>&1; then echo "ABORT: cargo running"; pgrep -af 'cargo|rustc'; exit 1; fi
rustc --version | tee "$G/rustc.txt"
FILES=(client/src/combat_vfx.rs client/src/entity_policy.rs client/src/lib.rs)
cd /workspace/cook/cvw1-head
git checkout -q --detach b5d56e2d2750dbb6e8ddcbeb23a82cf092f348b4
echo "=== BUILD HEAD ==="
touch -c "${FILES[@]}"
cargo build -j2 -p powrush-client > "$G/build-head.log" 2>&1; echo "build rc=$?"
cp /workspace/fd1-target/debug/powrush-client /workspace/cook/cvw1-bins/head
echo "=== HEAD TESTS ==="
touch -c "${FILES[@]}"
cargo test -j2 -p powrush-client --lib > "$G/head-lib.log" 2>&1; echo "lib rc=$?"
cargo test -j2 -p powrush-client --lib --no-default-features > "$G/head-lib-nodefault.log" 2>&1; echo "lib nodefault rc=$?"
cargo test -j2 --workspace > "$G/head-ws-off.log" 2>&1; echo "ws rc=$?"
POWRUSH_AUDIO=on cargo test -j2 --workspace > "$G/head-ws-on.log" 2>&1; echo "wson rc=$?"
cargo test -j2 --workspace cvw1_ > "$G/head-cvw1_all.log" 2>&1; echo "cvw1 all rc=$?"
for t in cvw1_glow_tier_mapping_plus0_plus1_2_plus3_4_plus5_9 cvw1_held_weapon_spawns_tracks_equipped_gear_and_temper_and_clears_when_unequipped cvw1_swing_arc_spawns_on_strike_sweeps_forward_and_despawns_clean cvw1_hit_sparks_burst_on_landed_hit_and_despawn_clean mesh3d_site_count_guard; do
  cargo test -j2 -p powrush-client --lib "$t" > "$G/head-$t.log" 2>&1; echo "$t rc=$?"
done
for p in bu1_ sv1_ lp1_ gf1_ fg1_ ov1_ inv1_; do
  cargo test -j2 --workspace "$p" > "$G/head-$p.log" 2>&1; echo "$p rc=$?"
done
echo "=== HEAD CLIPPY + FMT ==="
cargo clippy -j2 -p powrush-client --lib --tests > "$G/head-clippy.log" 2>&1; echo "clippy rc=$?"
cargo fmt --all -- --check > "$G/head-fmt.log" 2>&1; echo "fmt rc=$?"
git status --short > "$G/head-status.txt"
echo done > "$G/head.done"
echo "HEAD GATES DONE"
