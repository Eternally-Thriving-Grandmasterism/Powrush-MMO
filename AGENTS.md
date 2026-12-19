# AGENTS.md — Powrush-MMO seats and slices

**Contact:** [info@Rathor.ai](mailto:info@Rathor.ai)

Independent of xAI. No certification or warranty claims. Do not email anyone from this repo’s agent seats.

Law for anyone coding, reviewing, or steering this tree. Point: [`docs/PATSAGI_MERGE_COURT.md`](docs/PATSAGI_MERGE_COURT.md). Fill the PR ballot in [`.github/pull_request_template.md`](.github/pull_request_template.md).

README **Agent landing** is canon for walked slices: U0–U8 (and related stamps listed there), do not rebuild those. Do not continue HOLD PRs.

## Inner-loop brief

Cursor / PATSAGi inner-loop agents start at [`docs/AGENT_RUN_BRIEF.md`](docs/AGENT_RUN_BRIEF.md).
The outer loop does not write code. This seat codes one named slice on a feature branch.
**Fetch `origin/main` at the start of every seat.** Never trust a tip SHA written in this file. Cite [`docs/AGENT_AUTONOMY_COURT_2026-09-22.md`](docs/AGENT_AUTONOMY_COURT_2026-09-22.md) §3 CARD Q3 + [`docs/CURSOR_GROK_MODEL_SEAT.md`](docs/CURSOR_GROK_MODEL_SEAT.md).
BRIEF-P1 locks walked Hour 2/3 fail verbs in `--lib` tests. PLAYTEST-1 locks the stranger hour note in [`docs/FIRST_HOUR_PLAYTEST.md`](docs/FIRST_HOUR_PLAYTEST.md). A human fills OS / GPU / minutes (felt column only).
Title Online stays grey. `playable-preview` stays `11c577e`. Floor `2163551`.
Rathor.ai does not drive WASD. Powrush-MMO-Simulator is a third repo.
Do not rebuild U0–U8 or H-2026-09-15-H2-TAB / Q / L / RESUME / H3-FAB / H3-SEAT.
Core gate: `cargo test -p shared -p rsil-identity` then `cargo test -p powrush-client --lib`.
Default play: `cargo run -p powrush-client`. Contact: [info@Rathor.ai](mailto:info@Rathor.ai).

**Standing runner (CARD Q3):** After merge, the inner loop may continue to the next named CARD when that CARD already names exact PATHS — no new steward interview. If it has no PATHS, HOLD that card; do not invent PATHS. The live queue is #738 Lead posts. [`docs/GROK_BOT_TODO.md`](docs/GROK_BOT_TODO.md) and [`docs/NEXT_NAMED_CARDS.md`](docs/NEXT_NAMED_CARDS.md) "Next" sections are history.

Any card touching locomotion must run the MOVE-FEEL fixtures. Any card spawning a mesh must add an ENTITY-CONTRACT policy row. Any card placing world objects must place them from an authored table and show they sit on the visible ground (mesh tread, not circle). See [`docs/MOVEMENT_STANDARD.md`](docs/MOVEMENT_STANDARD.md).

## Seats

| Seat | Does | Does not |
|------|------|----------|
| **Steward (Sherif)** | Steers STEER and **HOLD**. One-liner, then continue or stop. Fills **felt** playtest blanks when he chooses. | Rubber-stamp AUTO. Merge law changes without a HOLD ticket. |
| **Powrush Cursor / Hands** | Codes **this** repo on a feature branch. One slice per PR. Fills the ballot. If Next already names PATHS, opens the next CARD without a new steward brief. **Model:** Agents may use Grok or Claude (or other approved models), choosing whichever is strongest for the task. If either Grok or the other models run out of tokens, agents may fall back to using only the one still available. (Old Grok-only rule was temporary; retired by Sherif 2026-10-24.) | Push `main`. Edit Ra-Thor. Enable Title Online. Add a listen or public bind. Retag `playable-preview`. Touch Pages / Deployments / Secrets. |
| **Rathor.ai Cursor** | Lattice only (Ra-Thor repo). May **read** `data/powrush_lived_tick.json`. | Drive WASD. Drive Title Online. Drive this repo’s slice PRs. Drive keys. |
| **Grok Bots** | Design + machine QA tape + **one** feature-branch PR via GitHub. Still no direct push to `main`. `patsgi-auto` only when ballot is AUTO and deny-list clean. | Push `main` directly. Invent PATHS. Light Online. |

Steward steers HOLD. Steward does not rubber-stamp AUTO.

Two agents, one file, same day → second agent **reviews**; it does **not** STOP the first unless the file is HOLD-deny.

## Core gate

Product-green for a slice is **only**:

```bash
cargo test -p shared -p rsil-identity
cargo test -p powrush-client --lib
```

Do **not** treat `cargo test --workspace` as product-green. Do not unpark `server/` as the default binary. Default play stays `cargo run -p powrush-client`.

## Slice order (one slice per PR)

1. Stranger loop.
2. Hour 2 reachability without breaking Hour 1.
3. Hour 3 only after an Hour 2 playtest note.
4. Local persist.
5. Net foundations: Offline default / LoopbackDev / Online grey; **no public listen**.
6. Real Online only on a steward **HOLD** ticket.

Feature branch. Fill the ballot. Label `patsgi-auto` only when the court verdict is AUTO.

## Do not (Hands refuse)

- Continue HOLD PRs.
- Freelance a new product.
- Enable Title Online. Add a listen or public bind.
- Widen the deny-list or auto-merge HOLD paths.
- Change `Cargo.toml` workspace members / default bins.
- Retag `playable-preview`.
- Touch GitHub Pages, Deployments, or Secrets.
- Invent PATHS · Online lit · Steam · reopen #459 · OFFER NEXT · Always-allow · `server/` unpark · MESH without Core PATHS · `client/**` edits outside a Core-named CARD · new files beyond Core-named PATHS.
- `.glb` ruling — Sherif 2026-10-28 3:18 AM ET: "Yes, lift the .glb ban, licensed assets only". Licensed glTF/`.glb` models (and their textures) may land under `assets/models/` only in a Core-named CARD and only with a row in `assets/asset-licenses.csv`. Unlicensed or unknown-source assets stay forbidden. Older lines that still ban `.glb` (docs/AGENT_RUN_BRIEF.md, docs/NEXT_NAMED_CARDS.md :8/:738, docs/AGENT_QA_TAPE.md :11, docs/L2_HOUSE_PERSONA_DRESS_REPLAY.md :11 and the dated pages) are superseded by this 2026-10-28 ruling for licensed assets only. MESH work still needs Core PATHS.
