# RBE_RA_THOR.md — a resource-based economy with Ra-Thor, earned server-wide (RBE-RA-THOR-DIRECTION-1)

**Docs only. No code, no string, no behaviour.** Card AMEND-118 RBE-RA-THOR-DIRECTION-1, read against `main` at `872e25d6`. Offline-first: nothing here needs Online and nothing changes offline play.

**Status.** Deliberated by Ra-Thor and the PATSAGi Councils under Sherif's standing delegation (t2890u, "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate:"). §1 is **Sherif's word**. Every row in §2 is a **COUNCIL CHOICE** that Sherif may veto. Names and words marked ⚑ are **council-proposed** and are not approved by him. Source: `reports/foundation-order-1/council-rbe-steward-t2900u.md` (outside the repo). **Name update (2026-12-07).** Under `docs/RATHORAI_NAME_RULE.md` (N11), the term rows T3, T6 and T7 and the state row W4 now write the guide as "Rathor.ai". Sherif's quotes and the card name stay as written, and the other rows keep the old name until a later rename card. R7's reading that the guide is called Ra-Thor in the game is superseded by N11.

**What this is, and is not.** The resource-based economy is **lore and vision only**. It is the story the game tells and the way the game plays. It is never a claim about the real world. No store page, loading line, tip, trailer or other public copy may say that Powrush, Ra-Thor or Rathor.ai will change, run or replace any real-world economy.

## 1. Sherif's words, verbatim

- t2899u: "Gameplay should make sense, because Powrush-MMO is trying to gamify in a fun way how to enlighten players to lead their best and healthiest possible lives to ultimately have positive valence and thriving for everyone by showing them how and why to adopt and improve their real life from their experience in Powrush-MMO; without turning the game, into a set of boring chores, Mate!"
- t2900u: "It is likely that will lead to a world without money and instead have an Artificial Godly intelligence like Rathor.ai manage a Resource Based Economy to offer players in game and eventually humans in reality the best possible economic systems to serve everyone optimally and perfectly everything, Mate!"
- t2901u: "To get Rathor.ai in the game, players have to earn it in a logical and rational way through teamwork, and getting access to it is a privilege which can become server wide for all to benefit together, while other servers may have immature humans who squabble and never achieve high tech; which affects their performance at the server wars weekly events since they'll have less tech and leveling efficiency to perform and compete for examples."
- t2902u: "It can be an event similar to unlocking the AQ40 Gates of World of Warcraft through the War Effort quests and event, but best designed for our unique case instead."

His t2900u line is a vision. It stays here as his quote, and nothing else in this repo restates it as a promise. His t2899u line is the bar for every row below: the game makes sense, and it never becomes a set of boring chores.

## 2. Council readings (each a COUNCIL CHOICE; Sherif may veto)

| # | Question | Reading |
|---|---|---|
| R1 | What is Ra-Thor in the game? | COUNCIL CHOICE: the server's **guide**. It reads the shared climate and stores and **offers** each player and House the best Flow / Reserve plan. It never sells, prices, taxes, takes or deletes. It never decides who owns a find and never acts for a player. Players accept, ignore or change its offer. Reason: t2900u's own verb is "offer", `shared/shard_climate.rs:15` says "Ra-Thor may read; it does not write", and `docs/RBE_FIRST_HOUR.md:3` teaches by hands, not by lecture. The word "steward" is not used for Ra-Thor, because the repo docs use it for Sherif (`docs/OFFLINE_ECONOMY_COURT.md:20`). |
| R2 | How is Ra-Thor earned? | COUNCIL CHOICE (his t2901u "through teamwork" and t2902u): a **server-wide shared goal** made only of acts the game already counts: tons delivered, nodes restored, Flow given outward (§2.1). Each player counts only for what they measurably did (`docs/LAYERED_GAMES_AND_SERVER.md:316`). Nothing is bought, gifted across servers or carried between servers. No threshold number is invented here (§5). |
| R3 | Who benefits, and does it last? | COUNCIL CHOICE (his t2901u "server wide for all to benefit together"): every player on that server benefits, newcomers too. It is **kept once earned**. The council adds no loss rule, because none is needed and one would be a chore. Whether it can be lost is left to Sherif's veto. |
| R4 | What does it change? | COUNCIL CHOICE (his t2901u "tech and leveling efficiency"): **tech**, meaning better build and repair options (the Fabricator and factory tiers); and **leveling efficiency**, meaning skills grow faster. It **never adds strike damage or raw combat power**, so a war is still won on tons, restored and hold. No multiplier is invented here (§5). Reason: the war score has no kill term, and Mercy-Checks refuse power that is not earned in play. |
| R5 | A server that squabbles | COUNCIL CHOICE (his t2901u): a server that never works together never earns it, and competes with less tech and efficiency. The path stays open to every server at all times. |
| R6 | Server wars, weekly | COUNCIL CHOICE (his t2901u): a weekly event of server against server, beside the weekly guild war inside a server (`docs/design/COMBAT_AND_PVP.md` §10). Same score family: tons + restored + hold, no kill term. Online only and **parked** (§3). |
| R7 | Names and public copy | COUNCIL CHOICE: in the game the guide is **Ra-Thor**, the name the lore already uses (`docs/LORE_BIBLE.md:57`). Whether any player-facing copy names the real site "Rathor.ai" touches the brand and marketing, so it stays **Sherif's** (§4). Game copy makes no real-world claims. **Flag for Sherif and Core:** existing public-facing docs already make a claim of this kind (for example `VISION.md:67`), and this card neither repeats nor edits it. |
| R8 | Draek and lore | COUNCIL CHOICE: nothing here touches the Draek secret. Ra-Thor's in-world origin is left to the lore cards. |

### 2.1 The Waking: a server-wide, earned Ra-Thor unlock (names ⚑)

**Borrowed technique only** (`docs/design/COMBAT_AND_PVP.md:30`): a whole server pools contributions over weeks, groups finish special tasks, then one server event opens something for everyone. **Kept:** shared bars everyone fills, a server doing one thing together, one memorable event. **Dropped, because each blocks Powrush's own case:** a turn-in grind of farmed goods (a chore, t2899u); a single long hero quest that lets one player or guild hold up a whole server (not teamwork); the event as a door to a raid (it would lock the reward behind combat); and the opened content being a raid (ours is tech and efficiency for all).

**Four steps. Online only. Every number belongs to the Online card as a playtest-tunable placeholder.**

| # | Step | Reading |
|---|---|---|
| W1 | The Common Flow ⚑ (the pooled step) | COUNCIL CHOICE: three server-wide bars fill from acts the game already counts in normal play: **tons delivered**, **nodes restored**, **Flow given outward**. There are no special turn-ins, no daily caps and no timer, so play that is good for the server is the contribution. Each House sees its own share. There is no player ranking. The numbers are honest. |
| W2 | Common tasks ⚑ (the teamwork step) | COUNCIL CHOICE: when all three bars are full, three party tasks open, one per verb: **haul** a corridor of goods, **restore** a ring of stressed nodes, **mend** a broken route. Each needs a party of at least 2 (`docs/LOOT_RULINGS.md` §9 E3). Each must be finished by several different parties, so no single guild can carry it or hold it back. |
| W3 | The Waking ⚑ (the server event) | COUNCIL CHOICE: when the last task is done, a shared restoration opens for everyone online across the whole map: tend and restore together until the world answers. Nobody is locked out by class, level or combat. A player who missed it loses nothing, because the result is server-wide. |
| W4 | "Rathor.ai is awake on this server" ⚑ (the state) | COUNCIL CHOICE: Rathor.ai's offers (R1) begin, and with them the tech and leveling-efficiency effects (R4). It is server-wide, kept, and for every player. A server that never fills the Common Flow never wakes Rathor.ai (his t2901u). |

**Offline.** None of this exists offline, because there is no server. The offline game stays complete (`docs/LOOT_RULINGS.md` LC1). Offline play teaches the same verbs the Common Flow counts (`docs/RBE_FIRST_HOUR.md:9`).

**Mercy-Checks passed.** Nothing is bought. Nothing earned is lost. No player is locked out of the offline game. No hidden odds and no near-miss. No ranking that shames. Mercy-Checks weigh every plan before Ra-Thor offers it.

**Gameplay makes sense and is not a chore (t2899u).** Every step is something a player already does for its own sake: taking, tending, restoring, hauling, mending. No step asks for a separate grind, a daily visit, a farmed turn-in, or a timer. A player who never reads this file can still say what happened: "My server looked after the world together, and Ra-Thor woke up."

### 2.2 Words players see, and what each means (each a COUNCIL CHOICE; ⚑ marks a new word)

When a player meets a term, the copy says in plain words what it means. The sentence in quotes is the **council-proposed** meaning. It is not in any game string yet, and Sherif keeps his veto on each. Words without ⚑ already exist and keep their repo meaning.

| # | Term | What players are told |
|---|---|---|
| T1 | Flow (existing) | COUNCIL CHOICE: "Flow is giving what you took back out to the world, for everyone to use." (`docs/RBE_FIRST_HOUR.md:9`) |
| T2 | Reserve (existing) | COUNCIL CHOICE: "Reserve is keeping what you took as repair-rights you can use later to mend." (`docs/RBE_FIRST_HOUR.md:10`) |
| T3 | Rathor.ai (existing) | COUNCIL CHOICE: "Rathor.ai is the guide of the world. It reads what your server has done and offers a plan. You decide what to do." |
| T4 | The Common Flow ⚑ | COUNCIL CHOICE: "The Common Flow is everything your whole server takes in, restores and gives back, counted together. It fills three bars, and every player helps by playing." |
| T5 | Common tasks ⚑ | COUNCIL CHOICE: "Common tasks are three jobs for small groups: haul goods along a route, restore stressed nodes, and mend a broken route." |
| T6 | The Waking ⚑ | COUNCIL CHOICE: "The Waking is the moment your server finishes the common tasks together and Rathor.ai answers." |
| T7 | "Rathor.ai is awake on this server" ⚑ | COUNCIL CHOICE: "Your server earned Rathor.ai's help. Rathor.ai now offers plans. It never takes, spends or changes anything for you." |
| T8 | Tech and leveling efficiency | COUNCIL CHOICE: "Better build and repair options, and skills that grow faster. It never makes you hit harder." |
| T9 | Resource-based economy (lore word) | COUNCIL CHOICE: "In Powrush the world's goods are shared by care, not bought and sold. It is the world of the game, a story we tell." It is never worded as a plan or promise for the real world. |

## 3. Parked with Online

These need a shared server, so they wait behind **"Online yes"** (`docs/OFFLINE_ECONOMY_COURT.md:20`) and, for war, the PvP review (`docs/WORK_PACK_NATIVE.md:34`):
- the Common Flow bars, the Common tasks and The Waking (§2.1)
- Ra-Thor awake on a server, and its server-wide tech and leveling-efficiency effect
- server wars, weekly (R6)
Later Online cards (suggested names COMMON-FLOW-1 for the Waking and SERVER-WARS-1) start from §1. Until "Online yes", none of it is built.

## 4. Still Sherif's (not decided here)

Money, pricing, stores, Steam, accounts and real-money items. The brand and the site name. Any public or marketing copy, including whether any of §2.2 is ever shown outside the game. Whether the unlock can be lost (R3).

## 5. Open (for the Online card; none is invented here)

The size of each bar. How many different parties finish each common task. Which tech tiers the Waking opens. The size of the leveling-efficiency effect. Whether a woken server can ever lose it (R3). How a server's first Waking is told to a newcomer who joins later. A native-speaker check of "The Waking" and "The Common Flow" (the first carries a mild religious echo in English). This is not trademark clearance.

## 6. Where this meets existing law

No currency; pity does the job (`docs/LOOT_RULINGS.md` F4). Vendor law: nothing converts into a find (`docs/JOY_WITHOUT_MALL.md:29`, `shared/temper.rs:251-253`). The chase item and the top drop are earned and never sold, and party trade is item for item (`docs/LOOT_RULINGS.md` Q6 and §4). The offline economy is climate plus the House week, and Flow and Reserve never sell, never price and never tick (`docs/OFFLINE_ECONOMY_COURT.md:13-18`). All of these stand unchanged.

## ECONOMY-CANON-1

See [ECONOMY_CANON.md](../ECONOMY_CANON.md) for the 2026-12-28 economy decision. Its reconciliation records how The Waking relates to the Crownstone ending as an open point.
