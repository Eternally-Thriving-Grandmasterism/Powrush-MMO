# ENDGAME-LOOP-1 r1 — Hands real-client stills (PR #1485, Phase C Card 3)

## Pins
- Head: `9586d06f560c72631134f05f5de8eb6f1bd424d5` (`origin/endgame-loop-1`)
- Base / parent: `87bb58c3add208d7e9dafe46eefc2777dcef2c6f`
- Tree: `71b11d23b150b28c8774cf78103f98ff8dd5fcae`
- Diff: 2 files, +2,981/−0 (`client/src/endgame_loop.rs` +2,979, `client/src/lib.rs` +2)
- Binary: `powrush-client` debug, sha256 `0909db61f2d245b8b80d8ce993bad24f911abffd4d1a32915f46e8be71d8059c`
- `strings`: "War & Endgame" 2, "Stavehold Gate" 1, "Threshold Relay Shelf" 1, "Crystal Spires Citadel" 1, "Stavehold Pack Hunt" 1, "Heartwood Canopy Breach" 1, "Threshold Sentry Vault" 1, "Crystalline Spire" 0, lowercase "crystalline spire" 0

## Verification (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target)
- `cargo test -p powrush-client --lib endgame_loop::` x3 unset: 10/0/0 each; with `POWRUSH_AUDIO=on`: 10/0/0
- `cargo test -p powrush-client --lib` unset: 3,572/0/4
- `cargo test --workspace` unset: client lib 3,572/0/4, workspace 4,696/0/4
- `POWRUSH_AUDIO=on cargo test --workspace`: client lib 3,572/0/4, workspace 4,696/0/4
- `cargo clippy --workspace --all-targets`: exit 0, 0 errors, 1,207 `warning` lines; 0 diagnostics in endgame_loop.rs
- `cargo fmt --all -- --check`: exit 1, 6,405 "Diff in" lines workspace-wide (pre-existing drift). `endgame_loop.rs` 0 diffs; `lib.rs` 5,126 diffs at head and 5,126 at base `87bb58c3`, and the only difference between the two fmt diffs is the new `pub mod endgame_loop;` line, so no new drift. Nothing reformatted.

## Capture
Hands Xvfb `:291` 1280x800x24, lavapipe software Vulkan (`LIBGL_ALWAYS_SOFTWARE=1`), Graphics Medium, real built client. Isolated HOME + user dir per run: `/tmp/hands-el1-r1-classic`, `/tmp/hands-el1-r1-minimal`.

Seeded before boot (only these three files, confirmed by directory listing):
- `powrush_persona.json` from `/tmp/pr1456-complete-classic/powrush_persona.json` (Human, Legionnaire)
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}`
- `powrush_settings.json` with `"hud_preset": "Classic"` / `"Minimal"`

`powrush_endgame_loop.json` was NOT seeded; before the first action the trace shows it absent. All state changes came from real key presses and UI clicks.

## Route
Classic: `1` Play → `=` opens War & Endgame on Tab 1 Weekly Guild War (01) → `Down` `Down` selects Crystal Spires Citadel → click `Set Priority Target` (PRIORITY tag, chronicle "War Order (Leader): Crystal Spires Citadel marked Priority Target (+5 Assault dmg).") → `Space` x3 Rally Assault (Pillar 100% → 55% → 10% → captured) (02) → `Tab` to Tab 2 Instanced Expeditions (03) → `Down` selects Heartwood Canopy Breach → `Space` Launch Expedition (04).
Minimal: `1` Play → `=` opens War & Endgame (05) → `Esc` closes the panel → `Esc` opens pause → click HUD tab (06).

## Stills
| File | Content |
|---|---|
| `01-classic-guild-war-initial.png` | Weekly Guild War: Stavehold Gate (Ally), Threshold Relay Shelf (Neutral), Crystal Spires Citadel (Enemy); 5-row Weekly War Standings (#5 Coalition Reach 0 pts); Rally Assault [Space] / Fortify Pillar / Set Priority Target; empty chronicle |
| `02-classic-guild-war-capture.png` | Crystal Spires Citadel [PRIORITY], holder Your Group, Pillar 60%; Treasury 310 Reserve; standings #1 Coalition Reach (1 held) · 205 pts; chronicle newest-first, top "Captured Crystal Spires Citadel from Draek Dominion! +60 Reserve to Treasury, +135 War Pts." |
| `03-classic-expeditions-initial.png` | Instanced Expeditions: Stavehold Pack Hunt, Heartwood Canopy Breach, Threshold Sentry Vault, each 0/1 Weekly Clear; Launch Expedition [Space] |
| `04-classic-expeditions-clear.png` | Heartwood Canopy Breach "Cleared (1x)"; Treasury 380 Reserve; header "Shards: 2 \| Crates: 1"; chronicle newest-first, top "Heartwood Canopy Breach (Weekly Clear): +70 Reserve to Treasury, +2 Temper Shard, +1 Salvage Crate." |
| `05-minimal-war-endgame.png` | Minimal HUD, War & Endgame open on Weekly Guild War, clean Minimal HUD |
| `06-minimal-esc-hud-proof.png` | Minimal HUD, pause HUD tab: "HUD layout · Minimal", "Online — off (no listen)" grey |
| `sheet-2x3.png` | labelled 2x3 contact sheet |

## Saved powrush_endgame_loop.json
Classic run, written by the client (treasury in powrush_guild_group.json ended at 380):
```
{
    "v": 1,
    "your_war_points": 205,
    "peer_war_points": [
        140,
        95,
        125,
        110,
        80
    ],
    "stronghold_captures": 1,
    "priority_target": "crystal_spires_citadel",
    "strongholds": [
        {
            "id": "stavehold_gate",
            "holder": "independent_earth_coalition",
            "integrity": 100
        },
        {
            "id": "threshold_relay_shelf",
            "holder": "quellorian_alliance",
            "integrity": 100
        },
        {
            "id": "crystal_spires_citadel",
            "holder": "your_group",
            "integrity": 60
        }
    ],
    "expeditions": [
        {
            "id": "stavehold_pack_hunt",
            "weekly_cleared": false,
            "total_clears": 0
        },
        {
            "id": "heartwood_canopy_breach",
            "weekly_cleared": true,
            "total_clears": 1
        },
        {
            "id": "threshold_sentry_vault",
            "weekly_cleared": false,
            "total_clears": 0
        }
    ],
    "temper_shards": 2,
    "salvage_crates": 1,
    "reserve_earned": 130,
    "chronicle": [
        {
            "at": 1797938270,
            "line": "Heartwood Canopy Breach (Weekly Clear): +70 Reserve to Treasury, +2 Temper Shard, +1 Salvage Crate."
        },
        {
            "at": 1797938265,
            "line": "Captured Crystal Spires Citadel from Draek Dominion! +60 Reserve to Treasury, +135 War Pts."
        },
        {
            "at": 1797938264,
            "line": "Rally Assault on Crystal Spires Citadel (Draek Dominion): -45% Pillar (10% left), +35 War Pts."
        },
        {
            "at": 1797938263,
            "line": "Rally Assault on Crystal Spires Citadel (Draek Dominion): -45% Pillar (55% left), +35 War Pts."
        },
        {
            "at": 1797938261,
            "line": "War Order (Leader): Crystal Spires Citadel marked Priority Target (+5 Assault dmg)."
        }
    ]
}
```
Minimal run: `powrush_endgame_loop.json` stayed absent, because the panel was only opened and closed with no war or expedition action. The client writes the file only when state changes.

## Logs
`el1-classic.log`: 0 panics / 0 ERROR. `el1-minimal.log`: 0 panics / 0 ERROR. (Each log has two startup WARN lines containing lowercase "error": XSETTINGS and the software-rendering adapter.)

## sha256
- `01-classic-guild-war-initial.png` sha256 `81552ddd6ae2f790cc30b89048f8ad8f3a668a360f64fb065eb658786c135628`
- `02-classic-guild-war-capture.png` sha256 `ce52c0b78f0137f65ee426177cc456d0b173c3886c546b4b82e96dfeacae3e4e`
- `03-classic-expeditions-initial.png` sha256 `d6d5bae424d7bdbc9e49ea021a4842ffa71562127bc8237129f396544524253e`
- `04-classic-expeditions-clear.png` sha256 `a6f6fd144be1a78cd2349ef1e16b4b14a0006caf83a9cc8560b8099a462369cd`
- `05-minimal-war-endgame.png` sha256 `836f72fc1e13ff79179d7c5f32f185c083355c3ec4e82c3024650a8f56d627f3`
- `06-minimal-esc-hud-proof.png` sha256 `af81d2598ae2f55e57bd132204843bf936e63f210f804ede9f766ebba2637406`
- `sheet-2x3.png` sha256 `a0df23a1bf6f6997c3895e98253ac3bf8d70251e23e7c1c1b82669f68701c55c`
