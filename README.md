# SENTRY-VISIBLE-1 — Hands stills (evidence only; not part of the PR commit)

PR #1433 (draft) head `6d683f99af1c58ba347fd164f106abccb2c8a436` (tree bcc64919…), parent/main `8c256b8c0553b95c7f149e9f177bf9aea7d3f682`.
Nothing here is pushed to `cursor/sentry-visible-1`. Every file is a real-client still (Xvfb + lavapipe, UI on, 1280x800, real xdotool keys/clicks); no frame is edited or faked.

## Build and setup
- Build: cargo `dev` profile (debug), rustc 1.100.0, shared target, -j2; binaries `objcopy --strip-debug`.
  - head `powrush-client` md5 `dfe53af74d37d7753450456e3412eec7` (stripped copy); main md5 `b5f4d8783720bede376c638bd79c36dd`.
- Driver: Lead's `gameplay-audit-1/sentry-visible-1/tools/drive2.sh`, copied to `tools/drive.sh` with only the repo root pointed at my own clones (`BEVY_ASSET_ROOT`, `tests`, user dir). Action scripts and run lists are in `tools/`; `runs.log` lists run times.
- Display :231 (my own). Early on I started on :211 by mistake while Core's sv1-boxrun was on it, killed my processes at once and moved to :231; the batches kept here ran on :231.
- **Heartwood is a fixture save, not a played arrival:** the `f-book` fixture JSONs from the checkout plus `powrush_hex_current.json` = `{"v":1,"hex_id":"heartwood"}`. Nothing else was seeded or edited. `powrush_settings.json` written before boot: `graphics_preset` low|medium|high, `hud_preset` classic|minimal, `age_confirmed`, `graphics_banner_seen`, `brightness` 1.0.
- Boot clicks (name/continue buttons), then 40 s settle, then the `01-arrive` frame. Walks are `hold s 0.6` steps (south from the arrival spot). Timing differs a little by preset (lavapipe frame rate), so the same step number is not the same distance at Low/Medium/High; the frame choices below are per run.
- Hero is the same blue Human body in every frame; no leaf, bark, green or jade on any body (the hero turns amber under Plate, key 2: the Bulwark tint, not green).
- Presets: `t-*` runs show Esc → Comfort (`Graphics · Low/Medium/High`) and Esc → HUD (`HUD layout · Classic`). Every p-/h- run also has its own `99-hudtab` frame (Classic or Minimal; at High the first click lands on Comfort and shows `Graphics · High`).

## Frames (a–k): file prefix `p-` = prompt up (guidance shown), `h-` = guidance hidden (H pressed), `head`=after, `main`=before
| Frame | After (head) | Before (main) | Result |
|---|---|---|---|
| a Sentry through the prompt, out of reach, Classic | `p-head-low-s02`, `p-head-medium-s03` (+s04), `p-head-high-s04` | `p-main-low-s02`, `p-main-medium-s03`, `p-main-high-s04` | grey cube on screen, "Walk to a glow" up, no shot, hero unhurt (no health bar shown until hurt); before: no cube |
| b In reach, prompt up | `p-head-{low,medium,high}-c01`/`-c02`/`-c03` (white tell ring at Low and High c01; amber Wall ring in the k frames) | `p-main-*-c02` | tell ring, "Took 25", health bar down, "Walk to a glow" still at the bottom. The body flashes (lighter, bigger) when a strike lands (`p-head-high-c02`, `s-head-*-c03`). **The strike's own hit text ("Threshold Sentry n / 200") never appeared in any frame, and no "+10 XP" text appears anywhere.** Before: nothing |
| c Wall-dim, guidance hidden | `h-head-{low,medium,high}-k08` (Wall span and "·" grey, Wall ring up); `-rest` (Wall ended, bright) | `h-main-medium-k08` | tip `2 Plate · 3 Wall` dims Wall in the tell and is bright after. Note main also dims in the same frames (`h-main-medium-k08`, with a cube) because H already shows the body on main; the PR changes visibility under a prompt, not the dim |
| d Key 3 with prompt up, Medium | `p-head-medium-k08`, `-k14` | `p-main-medium-k08` | "Walk to a glow" up, Wall ring (amber dots), "Miss Threshold Sentry" |
| e Minimal at Medium | out of reach `p-head-medium-minimal-s02`/`s03` (s04 on is already hurt); in reach `-c02`; Wall-dim `h-head-medium-minimal-k08`; `99-hudtab` reads "HUD layout · Minimal" | `p-main-medium-minimal-*`, `h-main-medium-minimal-*` | met (same tip slab and positions as Classic) |
| f Tip yields | `p-head-medium-k08` (tip hidden) vs `h-head-medium-k08` (tip shown) | | met |
| g Arrival and tend-first | `p-head-medium-01-arrive`; walk `g2-head-medium-g02…g07` (three glows, "hold E tend", no Sentry, no health bar) | `p-main-medium-01-arrive` | met (Sentry off screen at arrival) |
| h Body solid | `w-head-medium-m01…m06` (six pushes, the hero stays at the cube's edge) | | met |
| i No tree people | all frames | | met |
| j Sentry struck down | `j-head-medium-*` | | **not met**: hero died to the Sentry's shots (100 → 75 → … → respawn at the yard, `j-after2`) before the Sentry went down. Optional |
| k Plate dim in reach | `h-head-{low,medium,high}-p03`/`-p08`, `h-head-medium-minimal-p03`/`-p08`; before `h-main-medium-p03` | | met (`2 Plate` grey, hero amber) |

`s-head-{medium,low,high}` are extra strike runs (`s-reach`, `c01…`) kept for the b frames.
