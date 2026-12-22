# CODEX-BESTIARY-1 r1 — Hands real-client stills (PR #1479, Phase B Card 6)

- Head: `0ef111fa3631a80e9a65d2cfe4afffeb81996b55` on `origin/codex-bestiary-1`
- Tree: `52a59cebb9711eb08d978dd142e9bcf1f8441587`
- Base: `8cb286f7bd3272154dc10961650f0b23e231a4d1`
- Binary: `powrush-client` debug, sha256 `9ac0cb0dabb04abba794b01f9ba7cce1603a3ee14cbd976b5a0d3221aa8aec24`
- Capture: Hands Xvfb `:291`, 1280x800, Graphics Medium, llvmpipe Vulkan, real built client (no mocks). Each run used a fresh isolated HOME (`/tmp/cb1-home-<preset>`).

## Seeding (transparent)
Per run, before boot, in `$HOME/.local/share/powrush`:
- `powrush_settings.json` with `"hud_preset": "classic"` or `"minimal"` (graphics medium).
- `powrush_persona.json` copied from `/tmp/pr1456-complete-classic/powrush_persona.json`.
- `powrush_racial_intro.json` = `{"v":1,"seen":["Human","Cydruid","Quellorian","Draek","Ambrosian"]}` so the racial intro does not cover the yard.
- **Seeded** `powrush_codex_bestiary.json` (the real save file the client reads/writes, same format it writes itself):
  `{"v":1,"foes":["prowler","threshold_sentry"],"kills":[["prowler",3],["threshold_sentry",1]],"lore":["human","cydruid","sanctuary_prime","verdant_heartwood","coalition"]}`
  so the Bestiary detail pane shows a populated Prowler entry (Kills 3). After the run the file was unchanged.

## Route (each preset)
Title screen -> `1` (Play) -> yard -> `X` opens Codex & Bestiary on the Bestiary tab -> `Tab` switches to Lore Codex -> `Down` x5 selects Sanctuary Prime -> `Esc` closes the Codex -> `Esc` opens the pause menu -> click HUD tab.

## Stills
| File | Content |
|---|---|
| `01-classic-bestiary-tab.png` | Classic HUD, Codex & Bestiary on Bestiary: Prowler selected, detail pane (Beast, Kills 3, Habitat, Known drops, Tactics), Bestiary 2/4 · Codex 5/14 |
| `02-classic-lore-codex-tab.png` | Classic HUD, Lore Codex tab: Peoples/Places/Factions list + Sanctuary Prime detail pane |
| `03-classic-esc-hud.png` | Classic HUD, pause menu HUD tab: "HUD layout · Classic", "Online — off (no listen)" grey |
| `04-minimal-bestiary-tab.png` | Minimal HUD, Bestiary tab with Prowler detail pane |
| `05-minimal-lore-codex-tab.png` | Minimal HUD, Lore Codex tab with Sanctuary Prime detail pane |
| `06-minimal-esc-hud.png` | Minimal HUD, pause menu HUD tab: "HUD layout · Minimal", "Online — off (no listen)" grey |
| `sheet-2x3.png` | 2x3 contact sheet of the six stills |

Note: while the Codex panel is open it covers the minimap, so the `[X] Codex` minimap hint is not visible in the open-panel stills (the string is present in the binary).

Client logs: `cb1-classic.log` 0 panics / 0 ERROR; `cb1-minimal.log` 0 panics / 0 ERROR.
