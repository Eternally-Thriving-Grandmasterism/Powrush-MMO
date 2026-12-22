# GUILD-GROUP-UNIFIED-1 r2 — Hands real-client stills (PR #1482, Phase C Card 1)

## Pins
- Head: `57b5ba18e03ba75de54bee382b1689e335363928` (`origin/guild-group-unified-1-r2`)
- Base: `00fe449d94e72ed085544884387fa97423c8e02d` (`origin/main`)
- Tree: `e2236b038a0dd2c6173c4fb846e680e7bd3cc546`
- Patch-id (`git patch-id --stable`): `6ed27a84ebb5cc5ccc44e30eadf4b1ace3b82f73`
- Numstat: 2 files, +3,064 / −0; 0 new `#[allow(`; 0 trailers
- Binary: `powrush-client` debug, sha256 `0ee0074a5317fe0dfc7b4f9e69ac1d7a96a95be0ceb1a95a4bf442e7a01f99a2`; `strings` contains `powrush_guild_group.json` (1), `Command Deck: Locked` (1), `Prism Choir` (7), `['] Group` (1)

## Verification (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target)
- `cargo test -p powrush-client --lib guild_group:: -- --test-threads=16` x3: 27/0/0 each
- same with `POWRUSH_AUDIO=on`: 27/0/0
- `cargo test -j2 -p powrush-client --lib` (unset): 3,541/0/4
- `cargo test -j2 --workspace` (unset): client lib 3,541/0/4, workspace 4,665/0/4
- `POWRUSH_AUDIO=on cargo test -j2 --workspace`: client lib 3,541/0/4, workspace 4,665/0/4
- `cargo clippy -p powrush-client --lib --tests --no-deps`: exit 0, 0 errors, 0 diagnostics in `client/src/guild_group.rs`; summaries: lib 611 warnings (15 duplicates), lib test 997 warnings (518 duplicates)

## Capture
Hands Xvfb `:291` 1280x800x24, lavapipe software Vulkan (`LIBGL_ALWAYS_SOFTWARE=1`, `VK_ICD_FILENAMES=lvp_icd.json`), Graphics Medium, real built client. Isolated HOME + `POWRUSH_USER_DIR` per preset: `/tmp/hands-gg1-classic`, `/tmp/hands-gg1-minimal`. SEED=none.

Seeded before boot (only these three files, confirmed by directory listing):
- `powrush_persona.json` copied from `/tmp/pr1456-complete-classic/powrush_persona.json` (Human, Legionnaire)
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}`
- `powrush_settings.json` with `"hud_preset": "classic"` / `"minimal"`

`powrush_guild_group.json` was NOT seeded; the client created it itself on boot and updated it after real key presses.

## Route
- Classic: `1` Play → `01` → `'` → `02` (Roster) → `Tab` (Diplomacy) → `Down` (Cydruids of Heartwood) → `Right` (Neutral → Enemy) → `03` → `Tab` (Charter & Treasury) → `04` → `Esc` closes Group.
- Minimal: `1` Play → `'` → `Tab` → `05` (Diplomacy) → `Esc` closes Group → `Esc` opens pause → click HUD tab → `06`.

## Stills
| File | Content |
|---|---|
| `01-classic-hud-badge.png` | Classic HUD before `'`: `['] Group` badge stacked under `[;] Aim: Light · KBM` on the right edge. Note: no `[X] Codex` hint is drawn under the minimap in this build's HUD; only "Y / click map · World Map", the Aim badge and the Group badge appear. |
| `02-classic-roster.png` | Group modal, Roster tab: "Coalition Reach · Guild · You: Leader"; Unnamed House (You, Leader), Sanctuary Marshal (Deputy), Prism Choir Liaison (Lieutenant), Frame Steward (Member), each with Promote/Demote |
| `03-classic-diplomacy.png` | Diplomacy tab: Cydruids of Heartwood selected and changed Neutral → Enemy; log newest-first ("Declared Enemy stance toward Cydruids of Heartwood" on top) |
| `04-classic-charter.png` | Charter & Treasury tab: Guild/Corporation/Clan/Gang selector, Shared treasury 250 Reserve (Deposit 10 / Withdraw 10), rank ladder, "Command Deck: Locked — earn through group progression" |
| `05-minimal-diplomacy.png` | Minimal HUD, Diplomacy tab |
| `06-esc-hud-minimal.png` | Minimal HUD, pause menu HUD tab: "HUD layout · Minimal", "Online — off (no listen)" grey |
| `sheet-2x3.png` | labelled 2x3 contact sheet |

## powrush_guild_group.json written by the client
Classic (final, after the diplomacy change):
```
{"v":1,"name":"Coalition Reach","charter":"guild","roster":[{"name":"Unnamed House","rank":"leader","role":"Founder","contribution":0,"you":true},{"name":"Sanctuary Marshal","rank":"deputy","role":"Officer","contribution":120,"you":false},{"name":"Prism Choir Liaison","rank":"lieutenant","role":"Officer","contribution":80,"you":false},{"name":"Frame Steward","rank":"member","role":"Member","contribution":40,"you":false}],"treasury":250,"purse":100,"stances":[["independent_earth_coalition","ally"],["cydruids_of_heartwood","enemy"],["quellorian_alliance","neutral"],["draek_dominion","enemy"],["prism_choir","neutral"]],"log":[{"at":1797926177,"line":"Declared Enemy stance toward Cydruids of Heartwood"},{"at":1797926146,"line":"Declared Enemy stance toward Draek Dominion"},{"at":1797926146,"line":"Declared Ally with Independent Earth Coalition"}],"peoples":"human"}
```
Minimal (final, no stance change):
```
{"v":1,"name":"Coalition Reach","charter":"guild","roster":[{"name":"Unnamed House","rank":"leader","role":"Founder","contribution":0,"you":true},{"name":"Sanctuary Marshal","rank":"deputy","role":"Officer","contribution":120,"you":false},{"name":"Prism Choir Liaison","rank":"lieutenant","role":"Officer","contribution":80,"you":false},{"name":"Frame Steward","rank":"member","role":"Member","contribution":40,"you":false}],"treasury":250,"purse":100,"stances":[["independent_earth_coalition","ally"],["cydruids_of_heartwood","neutral"],["quellorian_alliance","neutral"],["draek_dominion","enemy"],["prism_choir","neutral"]],"log":[{"at":1797926188,"line":"Declared Enemy stance toward Draek Dominion"},{"at":1797926188,"line":"Declared Ally with Independent Earth Coalition"}],"peoples":"human"}
```

Logs: `gg1-classic.log` 0 panics / 0 ERROR; `gg1-minimal.log` 0 panics / 0 ERROR (only two startup WARN lines mentioning "error": XSETTINGS and software-rendering adapter).
