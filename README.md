# GUILD-COMMAND-DECK-1 r2 — Hands real-client stills (PR #1484, Phase C Card 2)

## Pins
- Head: `0d28b8dd80cc5b0c4ddcec7a3e25a1e3cbbdc5cc` (`origin/guild-command-deck-1-r2`)
- Base / parent: `e8110f680ca53ba4ae0546374d62ca5ba2791214`
- Tree: `31ebd3ca7662e1bc70ab0e607137825e01a10479`
- Binary: `powrush-client` debug, sha256 `7fe7c30f8724486912b9605f0ead6ce236718cc28573eaec24f333e325f85953`
- `strings`: "Welcome back, Commander." 2, "Crystal Spires" 10 (substring count, includes "Crystal Spires Carrier"), "Crystal Spires Carrier" 1, "Home +25%" 1, "Crystalline Spire" 0, lowercase "crystalline spire" 0

## Verification (rustc 1.100.0, CARGO_TARGET_DIR=/workspace/fd1-target)
- `cargo test -p powrush-client --lib guild_command_deck::` x3 unset: 21/0/0 each; with `POWRUSH_AUDIO=on`: 21/0/0
- `cargo test -p powrush-client --lib` unset: 3,562/0/4
- `cargo test --workspace` unset: client lib 3,562/0/4, workspace 4,686/0/4
- `POWRUSH_AUDIO=on cargo test --workspace`: client lib 3,562/0/4, workspace 4,686/0/4
- `cargo clippy --workspace --all-targets`: exit 0, 0 errors, 1,207 `warning` lines; 0 diagnostics in guild_command_deck.rs or guild_group.rs
- `cargo fmt --all -- --check`: exit 1, 6,405 "Diff in" lines workspace-wide (pre-existing drift). Changed files: `guild_command_deck.rs` 0 diffs, `guild_group.rs` 0 diffs; `lib.rs` 5,126 diffs at head and 5,126 at base `e8110f68`, and the only difference between the two fmt diffs is the new `pub mod guild_command_deck;` line, so no new drift. Nothing reformatted.

## Capture
Hands Xvfb `:291` 1280x800x24, lavapipe software Vulkan (`LIBGL_ALWAYS_SOFTWARE=1`), Graphics Medium, real built client. Isolated HOME + user dir per run: `/tmp/hands-gcd1-r2-classic`, `/tmp/hands-gcd1-r2-minimal`.

Seeded before boot (only these three files, confirmed by directory listing):
- `powrush_persona.json` from `/tmp/pr1456-complete-classic/powrush_persona.json` (Human, Legionnaire)
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}`
- `powrush_settings.json` with `"hud_preset": "Classic"` / `"Minimal"`

`powrush_guild_command_deck.json` and `powrush_guild_group.json` were NOT seeded. The Command Deck was earned live through real UI clicks and keys.

## Route (both presets)
`1` Play → `'` Group → `Tab` `Tab` Charter & Treasury (01: tracker locked, 250/300 Reserve, "Commission Command Deck (Locked)") → click `Deposit 10` x5 (250 → 300) → click Diplomacy tab → `Down` `Right` (Cydruids of Heartwood Neutral → Enemy, sets the diplomatic survey) → click Charter & Treasury tab (Step 3 Ready) → click `Commission Command Deck` → click `Open Command Deck (\)` (02 / 05).
Classic only: `Space` Dispatch Cycle (03) → click `Rank View` x4 (Live Leader → Preview Leader → Deputy → Lieutenant → Member) (04) → `Esc` closes the deck → `\` reopens it.
Minimal only: `Esc` closes the deck → `Esc` opens pause → click HUD tab (06).

## Stills
| File | Content |
|---|---|
| `01-classic-commissioning-locked.png` | Charter & Treasury, 3-step Command Deck Commissioning tracker locked: [1/3] 250/300 Reserve, [2/3] Diplomatic Survey, [3/3], "Commission Command Deck (Locked)" |
| `02-classic-commissioned-welcome.png` | Command Deck: "Welcome back, Commander.", "Rank View: Live (Leader)", Crystal Spires rows, "Crystal Spires Carrier", "Home +25%", single-line fleet summary "Fleet: 3/8 Droids · Idle: 0 · +Droid: 20 · Treasury: 300 Reserve" |
| `03-classic-dispatch-cycle.png` | After `Space`: "Cycle #1: +54 Reserve net (66 gross - 12 upkeep) across 3 routes" newest-first in Operations Log; treasury 354 Reserve |
| `04-classic-rank-preview-member.png` | "Rank View: Preview (Member)", Member badge, "Command Deck — Officer Clearance Only" banner |
| `05-minimal-command-deck.png` | Minimal HUD, Command Deck earned and open: "Welcome back, Commander.", Crystal Spires, "Home +25%" |
| `06-minimal-esc-hud-proof.png` | Minimal HUD, pause HUD tab: "HUD layout · Minimal", "Online — off (no listen)" grey |
| `sheet-2x3.png` | labelled 2x3 contact sheet |

## Rank View Esc + \ reopen check
After 04 (Preview Member), `Esc` closed the Command Deck back to the yard (`[\] Command` badge visible). `\` reopened the deck cleanly at "Rank View: Live (Leader)" with "Welcome back, Commander." and no lockout (extra still `c-reopen-backslash.png`, kept locally, not pushed).

## Saved files written by the client
Classic `powrush_guild_command_deck.json`:
```
{"v":1,"commissioned":true,"owned_droids":3,"routes":[{"active":true,"droids":1,"id":"sanctuary_ore_shuttle"},{"active":true,"droids":1,"id":"heartwood_timber_line"},{"active":true,"droids":1,"id":"threshold_relay_convoy"},{"active":false,"droids":0,"id":"crystal_spires_carrier"}],"dispatch_cycles":1,"ops_log":[{"at":1797934082,"line":"Cycle #1: +54 Reserve net (66 gross - 12 upkeep) across 3 routes"},{"at":1797934075,"line":"Command Deck commissioned by Leader (Coalition Reach) — 3 Worker Droids online"}]}
```
Classic `powrush_guild_group.json`:
```
{"v":1,"name":"Coalition Reach","charter":"guild","roster":[{"name":"Unnamed House","rank":"leader","role":"Founder","contribution":50,"you":true},{"name":"Sanctuary Marshal","rank":"deputy","role":"Officer","contribution":120,"you":false},{"name":"Prism Choir Liaison","rank":"lieutenant","role":"Officer","contribution":80,"you":false},{"name":"Frame Steward","rank":"member","role":"Member","contribution":40,"you":false}],"treasury":354,"purse":50,"stances":[["independent_earth_coalition","ally"],["cydruids_of_heartwood","enemy"],["quellorian_alliance","neutral"],["draek_dominion","enemy"],["prism_choir","neutral"]],"log":[{"at":1797934072,"line":"Declared Enemy stance toward Cydruids of Heartwood"},{"at":1797934027,"line":"Declared Enemy stance toward Draek Dominion"},{"at":1797934027,"line":"Declared Ally with Independent Earth Coalition"}],"peoples":"human","diplomacy_surveyed":true}
```
Minimal `powrush_guild_command_deck.json`:
```
{"v":1,"commissioned":true,"owned_droids":3,"routes":[{"active":true,"droids":1,"id":"sanctuary_ore_shuttle"},{"active":true,"droids":1,"id":"heartwood_timber_line"},{"active":true,"droids":1,"id":"threshold_relay_convoy"},{"active":false,"droids":0,"id":"crystal_spires_carrier"}],"dispatch_cycles":0,"ops_log":[{"at":1797934157,"line":"Command Deck commissioned by Leader (Coalition Reach) — 3 Worker Droids online"}]}
```

## Logs
`gcd1-classic.log`: 0 panics / 0 ERROR. `gcd1-minimal.log`: 0 panics / 0 ERROR. (Lines containing lowercase "error": two startup WARNs, XSETTINGS and software-rendering adapter; classic also one INFO steam_autocloud "No such file or directory".)

## sha256
- `01-classic-commissioning-locked.png` sha256 `a673d152dc938ff5f483ab347de1f574f7786f80b96fa90c07d90ae049972161`
- `02-classic-commissioned-welcome.png` sha256 `bab3ccb0c106de2799774f90dc74a87806e1fdecc9bf74178fca18f85939c532`
- `03-classic-dispatch-cycle.png` sha256 `33a11e5f6e5b336becde2b8e2929298bcb8c9cdd6bec6485cb9d44afc2dbe4f9`
- `04-classic-rank-preview-member.png` sha256 `838af8856cc92551700dfb8a178f8d1ea62ca2995059facb6b6e874d78a123fb`
- `05-minimal-command-deck.png` sha256 `87faf0758bb7653262cbe2d72fe8d883d5520b941be473c783f2e9cf6e7f3e9f`
- `06-minimal-esc-hud-proof.png` sha256 `7571e60258ccdd171ed52e9c20045484ca17796a70acdb5bf85389f8d2aa9931`
- `sheet-2x3.png` sha256 `4d483dc6ab21496c87d05d2e8de06f8a351fae003d380be08a7666234443c021`
