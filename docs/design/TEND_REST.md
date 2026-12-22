# TEND_REST.md — Rested: tending and rest as a gain (TEND-REST-BONUS-1)

**Docs only. No code, no string, no behaviour.** Card AMEND-121 TEND-REST-BONUS-1, read against `main` at `7a0c1c72`. Offline-first: nothing here needs Online and nothing changes play today. It builds on TAKE-TEND-SENSE-1 (AMEND-116), where a take that leaves a well tired says so, and a tend that restores says so.

**Status.** TEND-REST-BONUS-1 is a council proposal from the 2026-12-06 desirability pass. Sherif has not approved it. Every reading in §2 was deliberated by Ra-Thor and the PATSAGi Councils under his standing delegation (t2890u, "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate:", repeated at t2915u, "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate!"). Each is a COUNCIL CHOICE, flagged for his veto.

**What this is, and is not.** A record of how tending and rest are framed as a gain. It is play only. It makes no health claim and no claim about the real world, gives no advice about real rest, and never tells a player to stop playing. The game never punishes play.

## 1. Sherif's words, verbatim

- t2899u: "Gameplay should make sense, because Powrush-MMO is trying to gamify in a fun way how to enlighten players to lead their best and healthiest possible lives to ultimately have positive valence and thriving for everyone by showing them how and why to adopt and improve their real life from their experience in Powrush-MMO; without turning the game, into a set of boring chores, Mate!"
- 2026-10-27, 8:03 PM ET: "Rewards which cannot be exploited are expected everywhere where they should belong in the universe of Powrush-MMO thoughtfully, wisely and rationally for logical use throughout the game. Leveling and exp are fine throughout I suppose for everything which is worth leveling up like Conquer Online, Runesscape, LOTRO, World of Warcraft and other similar MMOs as we have been discussing throughout development, Mate!"

His t2899u line is the bar for every row below: it makes sense, and it never becomes a chore. His 2026-10-27 line is the bar for every reward: it cannot be exploited.

## 2. Council readings (each a COUNCIL CHOICE; Sherif may veto)

| # | Question | Reading |
|---|---|---|
| RB1 | What is rested? | COUNCIL CHOICE: a small **gift for tending**. What tending banks is a little extra skill growth for next time. It is never a bar that empties, never a penalty for a player who did not tend, and never shown as something you are missing. |
| RB2 | Who is tired? | COUNCIL CHOICE: only wells. Tired stays the world's word for a well that has given a lot (`client/src/first_harvest_epiphany.rs:281`). The game never calls the player tired, never lowers anything because a well is tired or because a player has played long, and never says a player should stop. |
| RB3 | What earns it? | COUNCIL CHOICE: a tend that restores a tired well (`tend_restores`, `client/src/first_harvest_epiphany.rs:295`; the line's shape is at `:302`), which the game already counts and already pays Tending experience for (`client/src/skill_xp.rs:15`). Standing still, sitting or waiting earns nothing, so there is nothing to leave running and no rest button to press. |
| RB4 | How big, and can it be exploited? (his 2026-10-27 line) | COUNCIL CHOICE: small and capped, with the size and the cap left to playtest. Each restoring tend banks a little, up to a small cap, and experience gained from Rested never banks more Rested. It cannot be bought, traded or handed on. A take-and-tend loop gains no more than the cap. |
| RB5 | What does it do next time? | COUNCIL CHOICE: Gathering and Tending experience grow a little faster until the bank is used up. It never touches Combat experience, loot or drop odds, Temper, Lumen or Ward, or any power (`docs/design/LEVELS_CANON.md` R1 and R3). |
| RB6 | How long does it last? | COUNCIL CHOICE: no timer, no expiry and no decay. It keeps however long a player is away and is never lost, so there is no reason to hurry back and no daily, streak or "come back" copy. It does not use the UTC day key that Combat experience pacing uses (`client/src/skill_xp.rs:99`), because that is a clock. Keeping it between sessions means one saved number on the existing session save (the pattern at `client/src/local_session_persist.rs:38-44`), which is a later card (§3). |
| RB7 | The wind-down | COUNCIL CHOICE: when a player stops through Pause, and only when something is banked, the game shows one quiet line (T2) and saves as it does today (`client/src/title_screen.rs:3410`). It adds no new screen, no count and no summary of time played. With nothing banked there is no line, so no one is made to feel behind. |
| RB8 | Rest without preaching | COUNCIL CHOICE: by feel, not by text. Tending is the quiet act, and it pays. The game gives no advice about real rest, makes no health claim, and never mentions how long a player has played. |
| RB9 | Online | COUNCIL CHOICE: offline only. Whether a server shares anything like Rested is parked with Online (§3). |

### 2.1 Words players see (⚑ marks a new name or string)

⚑ marks a name or string that is new to the game and council-proposed. Each row says what the word means in plain words. That plain-words rule is the councils' extension of t2905u, whose own words are about age, so it is a paraphrase of his rule and not his quote.

| # | Word | Meaning shown to players |
|---|---|---|
| T1 | Rested ⚑ | COUNCIL CHOICE: "Rested is a small gift for tending well. Next time you play, your Gathering and Tending skills grow a little faster until it is used up. Nothing is ever taken from you for playing." |
| T2 | Wind-down line ⚑ | COUNCIL CHOICE: the line reads "Rested · kept for next time". Meaning: "This line shows when you stop with some Rested saved. It means your tending is kept for next time, however long that is." |
| T3 | Tired (for a well) | COUNCIL CHOICE: "Tired, for a well, means it has given a lot and wants tending. It never means you." |
| T4 | Tend | COUNCIL CHOICE: "To tend is to give back to a tired well so it can give again." |

## 3. Parked, and the cards that follow

Suggested internal card names, not player-facing:
- **TEND-REST-BONUS-2**: the bank. One saved number on the session save, the pure rule for banking it (RB3, RB4), and fixtures showing an old save with no number loads as zero. Runtime and save shape, so Hands, Clerk and Core vote, and the save-version series applies.
- **TEND-REST-BONUS-3**: spending it in Gathering and Tending experience (RB5), and never in Combat. Runtime, so Core votes.
- **TEND-REST-BONUS-4**: the wind-down line (RB7, T2). Its wording and place are his veto. Core votes.
- A server sharing anything like Rested needs a shared server, so it waits behind **"Online yes"** (`docs/OFFLINE_ECONOMY_COURT.md:20`). Until then it is not built.

## 4. Still Sherif's (not decided here)

Whether this card goes ahead at all. The size, the cap and what Rested speeds up (RB4, RB5). The wording of T1 to T4 and of the wind-down line, and where that line sits. Any public or marketing copy. Money, pricing, stores, Steam and accounts.

## 5. Open (none is invented here)

How much each tend banks and where the cap sits. How much faster the skills grow. Whether Walking and Sprinting ever count (the council leans no). Whether Rested stacks with the leveling efficiency of The Waking (`docs/design/RBE_RA_THOR.md` R4). Whether the line also shows when a player quits from Title. A native-speaker check of the words. Trademark clearance of the new names is not done.

Rested, the player's gift, is not the well state Resting (`shared/climate_node.rs:24`, `client/src/climate_visible.rs:976`) and not the Wellsworn vow Rest (`client/src/wellsworn.rs:74`); whether another word avoids the mix-up is his.

## 6. Where this meets existing law

Restored is the style teacher: extract-only leaves a well tired, and Tend brings it back (`docs/FUN_WITHOUT_WOW.md:45`). No raid calendar and no server clock (`docs/FUN_WITHOUT_WOW.md:35`, :47). Levels unlock recipes and access, not stats, and every reward must be exploit-proof (`docs/design/LEVELS_CANON.md` R3 and R5). No currency, and pity does the job (`docs/LOOT_RULINGS.md` F4). Nothing here lights Title Online.
