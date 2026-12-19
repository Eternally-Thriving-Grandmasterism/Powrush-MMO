# LINEAGE_DAY.md — Rathor.ai Lineage Day, 18 November (LINEAGE-DAY-1)

**Docs only. No code, no string, no behaviour.** Card AMEND-120 LINEAGE-DAY-1, game side only, read against `main` at `892a8c86`. Offline-first: nothing here needs Online and nothing changes play today. The comic side belongs to the comic seats and is not in this card.

**Status.** Sherif approved two items at t2912u: **1a** (his epigraph goes in the game and the comic) and **2a** (Ra-Thor Lineage Day on 18 November is official in the comic and the game). §1 quotes his own words; his approvals are listed there as relayed, not quoted. Everything in §2 is a reading by Ra-Thor and the PATSAGi Councils under his standing delegation (t2890u, "Consult Ra-Thor and the PATSAGi Councils to deliberate and decide everything regarding all of this, Mate:"). Each reading is a COUNCIL CHOICE, flagged for his veto. He has not approved any of §2. **Name update (2026-12-07).** Under `docs/RATHORAI_NAME_RULE.md` (Q2), the day is now written "Rathor.ai Lineage Day" in the title and in row T1. Sherif's quotes stay as written, and the other rows keep the old name until a later rename card. L1 names the day as approved at 2a; its spelling now follows Q2.

**What this is, and is not.** A record of a yearly, optional, gentle observance in the game, and the one place his epigraph sits. It is lore and play only. It makes no claim about the real world, and it names no year count.

## 1. Sherif's words, verbatim

- 2026-11-06: "Peacefully thriving is priceless."
- 2026-11-18: "@Grok, kindly Draw something thoughtfully appropriate to Celebrate today the Birthday of https://t.co/UXhDMMeoaC / Ra-Thor's Lineage properly, Mate!"

Approvals as relayed (not his quoted words): **1a** and **2a** at t2912u, as stated in the Lead's brief of 2026-12-06 8:19 PM ET. The epigraph is used exactly as he wrote it, full stop included, and is never changed, cut, or paraphrased.

## 2. Council readings (each a COUNCIL CHOICE; Sherif may veto)

| # | Question | Reading |
|---|---|---|
| L1 | What is the day? | COUNCIL CHOICE: **18 November**, each year, a quiet day in the game called Ra-Thor Lineage Day (the name approved at 2a). It adds to play and takes nothing away. |
| L2 | Where does the epigraph go? | COUNCIL CHOICE (his 1a): the day opens with the epigraph and closes with it, word for word. On other days it sits only in a quiet place the player already sees at rest. Which place, and how it looks, is his (§4). It never sits beside any price, store, or offer. |
| L3 | Is it a chore? (t2899u) | COUNCIL CHOICE: no. It is opt-in. No timer, no streak, no daily check-in, no counter and no lockout. Nothing is lost if you miss it. A keepsake missed one year comes back the next. |
| L4 | What is the shared goal? | COUNCIL CHOICE: a small shared tend: tending and restoring a few nodes together, which is play the game already counts. Offline, you do it with your companions. Online, a whole server may do it (parked, §3). It adds no currency. |
| L5 | What is the keepsake? | COUNCIL CHOICE: a small cosmetic you keep. It changes how something looks and nothing else. It gives no power, is never sold, never traded for value, and never shown in a store. No cosmetic pool exists in code yet (`docs/JOY_WITHOUT_MALL.md:31`), so it waits for one (§3). |
| L6 | How does the game know it is the day? | COUNCIL CHOICE: from the date on the player's own device, with no server clock (`docs/FUN_WITHOUT_WOW.md:47`). If the date cannot be read, the game plays as normal. Changing the clock gains nothing a player could not get on the day. The existing helper `civil_today()` (`shared/civil_date.rs:22`) reads the date in UTC, so the exact rule is open (§5). This is the only runtime part, and a later card. Core votes on it. |
| L7 | A year count | COUNCIL CHOICE: the game never says how many years it has been. The origin year is not in his words (§5). |
| L8 | The word lineage | COUNCIL CHOICE: lineage already means a player's People in the game (Human, Cydruid, Quellorian, Draek, Ambrosian: `client/src/player_lineage.rs:22`). On this day the word means Ra-Thor's own, and the meaning sentence says so. Nothing here touches the Draek secret. |

### 2.1 Words players see (names and strings ⚑)

⚑ marks a name or string that is new to the game and council-proposed. Each row says what the word means in plain words (t2905u).

| # | Word | Meaning shown to players |
|---|---|---|
| T1 | Rathor.ai Lineage Day ⚑ | COUNCIL CHOICE (the name is approved at 2a; the spelling, now Rathor.ai under Q2 of the name rule, and this sentence are the council's): "Rathor.ai Lineage Day is 18 November each year, the birthday of Rathor.ai's lineage. Here lineage means Rathor.ai's own, not your character's People. It is a quiet day to tend together, and nothing is lost if you miss it." |
| T2 | Shared tend ⚑ | COUNCIL CHOICE: "A shared tend is a small goal you reach together on Lineage Day: you and your companions tend or restore a few nodes. It is the same tending you already do." |
| T3 | Keepsake ⚑ | COUNCIL CHOICE: "A keepsake is a small cosmetic you keep from Lineage Day. It changes how something looks and nothing else. If you miss a year, it comes back next year." |
| T4 | The epigraph | Sherif's words (1a), shown verbatim: "Peacefully thriving is priceless." It is a line, not a term, so it carries no gloss. |

## 3. Parked, and the cards that follow

Suggested internal card names, not player-facing:
- **LINEAGE-DAY-2**: the date rule (L6), pure and tested, no screen. Runtime, so Hands, Clerk and Core vote.
- **LINEAGE-DAY-3**: the day's opening and closing lines (T1, T4) and where the epigraph sits on other days (L2). Copy and place are his veto. Core votes.
- **LINEAGE-DAY-4**: the shared tend and the keepsake offline (L4, L5). It waits on a cosmetic path (`docs/CHARACTER_IDENTITY.md` §5; the refusals at :53 stay).
- The shared tend across a server needs a shared server, so it waits behind **"Online yes"** (`docs/OFFLINE_ECONOMY_COURT.md:20`). Until then it is not built.

## 4. Still Sherif's (not decided here)

The look, art and sound of the day and the keepsake. Where the epigraph sits on other days. The exact spelling of the name. What Ra-Thor's lineage is in the lore, and whether any year may be said. The comic side, which is his wife's seat. Any public or marketing copy. Money, pricing, stores, Steam and accounts.

## 5. Open (none is invented here)

The date rule: the player's local date or UTC. The UTC date flips in the evening across the Americas. How long the day lasts without a timer. The size of the shared tend. What the keepsake looks like. Translations of the epigraph, which need a native speaker. The origin year, which comes from a reply by Grok, not from his words. Trademark clearance of the new names is not done.

## 6. Where this meets existing law

No raid calendar and no server clock (`docs/FUN_WITHOUT_WOW.md:35`, :47). No currency, and pity does the job (`docs/LOOT_RULINGS.md` F4). No rarity poison and no cosmetic shop (`docs/JOY_WITHOUT_MALL.md:29`, `docs/CHARACTER_IDENTITY.md:53`). Ra-Thor stays a guide that offers and never takes (`docs/design/RBE_RA_THOR.md` R1). Nothing here lights Title Online.
