# WORLD-STREAM-LOD-1 r2 — Hands live-client stills (PR #1487, Merge 94)

## Pins
- Head: `4671db046a0612a009db317c6926dada45d83fd8` (`origin/world-stream-lod-1-r2`)
- Base / single parent: `86914644931e26dcf485b68b7f9c604a54a824d3`
- Tree: `7d1c29ac2da7e2ee5e8e3591bc407e14213e409a`
- Patch-id (stable): `d391ddd1865cf1133f1047b5e08761bb3f4cc815`
- Diff: 2 files, +2,625/−0 (`client/src/world_stream_lod.rs` +2,623, `client/src/lib.rs` +2); 0 deleted, 0 new `#[allow(`, 0 `"Satchel"`, 0 trailers, `git diff --check` clean
- `SQUASH.txt` sha256 `5c990569aeb41095e19acd3088ab46667165687e24c81bc610de5677467d5b64` = sha256 of PR #1487 title + blank line + body + trailing newline; title and body match verbatim
- `rustfmt --edition 2021 --check client/src/world_stream_lod.rs`: exit 0, clean
- Binary: `powrush-client` debug, sha256 `2b97b6a64fad63e8f05fe13662d08bc7fea7650859a9b0d8c27611bf2116f422`
- `strings`: "World Streaming & LOD" 1, "powrush_world_stream_lod.json" 1, "Sanctuary Perimeter Ridge" 2, "Sanctuary Shoreline Shelf" 2, "Sanctuary Forest Belt" 2, "Crystal Spires Horizon" 2, "Detail Budget" 1, "Biome-Logical" 2, "Hysteresis bands active" 1, "StreamedCluster:" 1, "Crystalline Spire" 0

## Verification (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target, -j2)
- `cargo clippy -p powrush-client --lib --tests --no-deps -j2`: exit 0, 0 errors, 1,087 `warning` lines (611 lib, 997 lib test incl. 518 duplicates); 0 diagnostics in world_stream_lod.rs
- `world_stream_lod::` x3 (`--test-threads=16`): 11/0/0 each; `POWRUSH_AUDIO=on`: 11/0/0
- client lib, `env -u POWRUSH_AUDIO -u POWRUSH_HUD -u POWRUSH_SEED`: 3,583/0/4
- client lib, `POWRUSH_AUDIO=on`: 3,583/0/4
- `cargo test --workspace -j2`: client lib 3,583/0/4, workspace 4,707/0/4

## Capture
Hands Xvfb `:291` 1280x800x24, lavapipe software Vulkan (`LIBGL_ALWAYS_SOFTWARE=1`), `POWRUSH_NET=off`, SEED=none, Graphics Medium, real built client.
Isolated HOME + `POWRUSH_USER_DIR` per run: `/tmp/hands-wsl1-r2-classic/.local/share/powrush`, `/tmp/hands-wsl1-r2-minimal/.local/share/powrush`.

Seeded before boot (only these three files, confirmed by directory listing):
- `powrush_persona.json` from `/tmp/pr1456-complete-classic/powrush_persona.json` (Human, Legionnaire)
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}`
- `powrush_settings.json` with `"hud_preset": "classic"` (Classic run) / `"minimal"` (Minimal run)

`powrush_world_stream_lod.json` was NOT seeded; the client started on the Balanced default.

## Live key actions
Classic: `1` Play → `/` opens the overlay on Balanced (02) → `3` Performance (03) → `1` High (04) → `/` closes overlay → hold `D` 7 s, hold `W` 8 s (east then north to the court edge / moat, about X 24 Z -38) → scroll wheel out → right-drag tilt camera up → hold `W` 3 s (01). Overlays 02–04 were taken at spawn (X 0 Z 0) so the drawn-part counts match the spawn figures in the brief. The biome still 01 was taken last in the same run.
Minimal: `1` Play → `/` opens overlay (05) → `Esc` (06).

## Stills
| File | Content |
|---|---|
| `01-classic-world-biomes.png` | Classic HUD, no overlay, right rail shows the 4 chips ([;] Aim, ['] Group, [\] Command, [=] War & Endgame), no 5th chip. Player on the forest-belt grass past the paved court (court edge at bottom), moat, forest-belt trees, mushroom groves (purple/gold caps) and shoreline ore rocks beyond the court, Crystal Spires and horizon mountains in the distance. X 24.1 Z -37.9 |
| `02-classic-lod-balanced.png` | Overlay "World Streaming & LOD": Active: Balanced, Near <= 22m, Mid <= 68m, Far <= 195m, Hysteresis +/-2.5m, Detail Budget 75% (70 of 144 parts drawn); Near 0 / Mid 9 / Far 9 / Culled 0; 14 Active Chunks; habitat rows; "Hysteresis bands active" |
| `03-classic-lod-performance.png` | After `3`: Active: Performance, 50% (23 of 144 parts drawn); Near 0 / Mid 0 / Far 16 / Culled 2; 12 Active Chunks; "LOD Preset set to Performance" |
| `04-classic-lod-high.png` | After `1`: Active: High, 100% (76 of 144 parts drawn); Near 0 / Mid 12 / Far 6 / Culled 0; "LOD Preset set to High" |
| `05-minimal-lod-overlay.png` | Minimal HUD, overlay open on Balanced 75% (70 of 144 parts drawn), clean render |
| `06-minimal-after-esc.png` | Minimal HUD after `Esc`: overlay closed cleanly back to the world view, no pause menu, no trap |
| `sheet-2x3.png` | labelled 2x3 contact sheet |

All 6 PNGs are 1280x800 and non-blank (luminance stddev 42–48).

## Saved powrush_world_stream_lod.json
- Classic: absent at boot, still absent on Balanced (the default is not written); after `3` `{"v":1,"preset":"performance"}`; after `1` and at end: `{"v": 1, "preset": "high"}`
- Minimal: absent throughout (overlay opened and closed, preset never changed)

## Logs
`wsl1-classic.log`: 0 panics / 0 ERROR. `wsl1-minimal.log`: 0 panics / 0 ERROR. (Each log has two startup WARN lines containing lowercase "error": XSETTINGS and the software-rendering adapter.)

## sha256
- `01-classic-world-biomes.png` sha256 `50a157a1d2dec3133817e9c387bd1757f4f37baf86d6270c6b556ec6ea4dce07`
- `02-classic-lod-balanced.png` sha256 `7838b3735f97773f221eca965e748e6a4f91a6661baa4766e3825032f4a3e4a5`
- `03-classic-lod-performance.png` sha256 `a689205e4978521e85bc9ff7cbfc9290b2630cea8a53502bb006332c0e507632`
- `04-classic-lod-high.png` sha256 `c767cf8addc76441a806df813390b24971f5002cf302b51d30ed0748ce5982c5`
- `05-minimal-lod-overlay.png` sha256 `bcbdc96fc98a4924c23c9051691d891f9a11f9c9ecf9aaf7cb0a518737776d52`
- `06-minimal-after-esc.png` sha256 `6c1f13dca8c281a296d31886241ea94e496aaec4b596aebd48cf1f594536d0ae`
- `sheet-2x3.png` sha256 `eaf2419430e68030a5a2271b5dfaf11a8837ba46c2f5e9ab6cff23cb85aa1930`
