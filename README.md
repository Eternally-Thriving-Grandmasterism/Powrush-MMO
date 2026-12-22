# CANON-POLISH-1 r1 · PR #1478 · Hands real-client stills

- Head: `f7fa48396d49a9569526396719c2ddaece18ce0c` (tree `2f03e254b491f3c3d87fedbbbbd141c17c59d196`), base `main` `dafaecb181ac9207fbe9e8886e404f0314927d53`
- Capture: Hands Xvfb `:291`, 1280x800, Graphics Medium, `POWRUSH_AUDIO` unset, real `powrush-client` (binary sha256 `c00606d9b32aa3fedf9e349ce1df6344c122b7b3af35985b13cfcfb8fd41493e`)
- Route: fresh isolated HOME per preset, `hud_preset` set before boot (`classic` / `minimal`), `/tmp/pr1456-complete-classic/powrush_persona.json` copied in, `powrush_racial_intro.json` pre-seeded with all five peoples marked seen so the RACIAL-STARTERS-1 flyover does not cover the courtyard. Title screen → click "Play — first Hands" → courtyard → `E` (Warden Vance) → Esc (pause) → HUD tab.

| File | Shows |
|---|---|
| `01-classic-courtyard-marshal.png` | Classic HUD courtyard: Warden Vance in the flat-crowned cobalt Marshal helm with gold brow ridge (no spire), greeting, `E Talk`, tracker "Sanctuary · Talk to Warden Vance (!)" |
| `02-classic-marshal-portrait.png` | Classic HUD: Warden Vance portrait dialogue, grounded cobalt/gold Marshal bust (no candle flame/wick), Quest 1 "Sanctuary Muster", "Activate courtyard beacons (0/3)" |
| `03-classic-esc-hud.png` | Classic HUD: Esc pause → HUD tab, "HUD layout · Classic", Online grey |
| `04-minimal-courtyard-marshal.png` | Minimal HUD courtyard: Warden Vance, greeting, `E Talk`, tracker |
| `05-minimal-marshal-portrait.png` | Minimal HUD: Marshal portrait dialogue, "Sanctuary Muster", "Activate courtyard beacons (0/3)" |
| `06-minimal-esc-hud.png` | Minimal HUD: Esc pause → HUD tab, "HUD layout · Minimal", Online grey |
| `sheet-2x3.png` | Labelled 2x3 contact sheet of the six stills |

Client logs: 0 panics / 0 ERRORs in both runs (4 benign Xvfb / software-rendering WARNs each).
