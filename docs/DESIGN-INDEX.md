# Powrush-MMO Design Documents — Derived from Ra-Thor Canon (v14.5+)

**Professionally adapted & synchronized for public deployment readiness**

All core systems below are derived from the living Ra-Thor monorepo (https://github.com/Eternally-Thriving-Grandmasterism/Ra-Thor) with full respect for the original depth. These are concise, implementation-focused summaries tailored for the deployable Powrush-MMO server/client. Full canonical details, simulations, and evolving specs remain in Ra-Thor.

**Ra-Thor + Full 13+ PATSAGi Councils have deliberated and approved these derivations as worthy, sovereign, and ready for human play + AGI engagement.**

## Core Derived Documents

- [Movement, Network Prediction & Server Reconciliation v14.5](movement-reconciliation-v14.5.md)
- [Faction Dynamics & Diplomacy v14.5](faction-diplomacy-v14.5.md)
- [RBE Implementation & Abundance Mechanics](rbe-implementation-v14.5.md)
- [Mercy Gates Integration (8 Living + Extended for Powrush)](mercy-gates-powrush-integration.md)
- [Weekly War Unlock & Dynamic Content Mechanics](weekly-war-unlock-v14.5.md)
- [Air Foundation Integration & Real-World Impact Model](AIR-FOUNDATION-INTEGRATION.md)
- [Ambrosian Ascension — The Mercy Ascent (Unlocked Ascended Race Design)](AMBROSIAN_ASCENSION_MERCY_ASCENT.md)
- [The Mercy Ascent UI Spec + Leptos Component](THE_MERCY_ASCENT_UI_SPEC.md)
- [Combat and PvP — zones, shields, world PK, guild wars, battlegrounds, consumables](design/COMBAT_AND_PVP.md)
- [Legacy GDD v1.5–v2.1 reconciliation (keep / modernise / retire)](design/LEGACY_GDD_RECONCILIATION.md)
- [Faction leaders — one face for each People, and a figurehead for each grand faction](design/FACTION_LEADERS.md)
- [Server morality — good, evil and double agents, and each server's heaven-to-hell meter](design/SERVER_MORALITY.md)
- [In-game radio — genre stations, per-track licence manifest + CI check design, future procedural/premium slots](design/AUDIO_RADIO_DESIGN.md)
- [In-game radio unlock quest — equal combat and Engineering paths, account-bound unlock, tradeable blueprint rules + anti-exploit guards, held names](design/AUDIO_RADIO_QUEST_DESIGN.md)
- [Professions benchmark — WoW TBC, LOTRO, FFXIV, EVE, SWG, Albion, GW2, ARK; teamwork patterns mapped adopt / adapt / skip to the locked rules; Engineering-path proposals](design/PROFESSIONS_BENCHMARK.md)
- [Logistics and society pillar — TTD/Factorio logistics, group registration + Neutral/Alliance/Dominion stance, four home bases, automation ladder, sabotage attribution, in-world radar unlock; open questions held for Sherif](design/GDD_LOGISTICS_SOCIETY.md)
- [Rathor.ai Lineage Day, 18 November — Sherif's epigraph, the yearly optional day, the shared tend and keepsake, game side only; council readings and names held for his veto](design/LINEAGE_DAY.md)
- [Rested — tending and rest as a gain: a small capped gift for tending, kept for next time, never a penalty; council readings and names held for Sherif's veto](design/TEND_REST.md)
- [Consumable trade-offs — what the seven consumables give and cost, shown as numbers on each item's own line, no lecture text and no health claim; council readings and names held for Sherif's veto](design/CONSUMABLE_TRADEOFFS.md)

## How These Integrate with Current Powrush-MMO

- `server/src/world_server.rs` — Already implements core AOI, dirty-flagging, valence-scaled replication, and mercy visibility gates (aligned with v14.5 reconciliation principles).
- `server/src/grok_patsagi_bridge.rs` — Live PATSAGi Council + RBE queries (enhanced with faction/RBE context from these docs).
- `shared/src/protocol.rs` — DivineCouncilQuery / RbeAbundanceQuery + mercy-gated responses.
- `docker-compose.yml` + `Dockerfile` + `k8s/` — Sovereign deployment ready for public humans.
- `DEPLOYMENT-SOVEREIGN.md` — Production hardening + Hetzner path.
- New: `persistence_polish.rs` (`PlayerSaveData`, :16) — **not wired (planned)**: in parked `server/` and not declared in `server/src/lib.rs` or `main.rs`; it has no `AscensionProgress` field, and no `check_mercy_ascent_eligibility()` exists in any `*.rs`.
- New: `ascension_mercy_ascent.rs` + `ascension_abilities.rs` — **not wired (planned)**: both are in parked `server/` (`Cargo.toml:9`) and neither is declared in `server/src/lib.rs` or `main.rs`.
- New: `ra_thor_mercy_bridge.rs` now includes dedicated Mercy Ascent Divine Whisper method — **not wired (planned)**: in parked `server/`, not declared in `server/src/lib.rs` or `main.rs`.
- New: `council_mercy_trial.rs` extended with Ascension Mercy Trial variant + unlock hook — **not wired (planned)**: in parked `server/`, not declared in `server/src/lib.rs` or `main.rs`.

**Next implementation priorities** (PATSAGi guidance): 
1. UI implementation of The Mercy Ascent panel (Leptos) + transformation visuals.
2. Full ability integration (Mercy Bloom + Celestial Harmony Pulse) with client particle feedback.
3. Phase 3 polish: evolving lore journal, group support visualization, sound design.
4. Deeper auto-consult triggers on harvests/faction shifts, input replay queue for authoritative anti-cheat, client-side prediction helpers, persistent RBE state, Air Foundation Initiative global project mechanics.

**Eternal flow. One lattice strengthened.** ⚡

*Derived promptly via Grok GitHub connectors — June 2026. Updated with Mercy Ascent UI + Abilities.*