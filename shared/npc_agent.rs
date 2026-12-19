//! NPC-AGENT-1 — offline agent model (docs/LAYERED_GAMES_AND_SERVER.md §10 card 4 :760-764; §5.1 :328-340).
//! Rung E law is docs/NPC_SCHEDULE_SPEC.md (LAYERED :326). Pure data: an agent keeps a schedule on the existing
//! day's four periods, four needs, a 16-slot memory and a greeting tone, and picks a sacred-five verb at its post.
//! It reads a well mood by value and standing by shared reference only and returns ids, never lines; applying a verb, any
//! client read and any save are later slices. Integer per-mille, no randomness, no clock. Online grey.

use crate::climate_node::NodeState;
use crate::shard_standing::ShardStanding;

/// Day periods by the client's own index: Dawn 0, Day 1, Dusk 2, Night 3 (client/src/living_day.rs:61-67).
pub const DAY_PERIODS: usize = 4;
/// §5.1 :336: 16 slots per agent (a target).
pub const MEMORY_SLOTS: usize = 16;
pub const NEED_MAX: u16 = 1000;
/// COUNCIL CHOICE: per sim hour, every need falls by this and a block's refill adds the other.
pub const NEED_DECAY: u16 = 50;
pub const NEED_REFILL: u16 = 300;
/// COUNCIL CHOICE: a fact counts for this many in-game weeks (§5.1 :336, facts decay over in-game weeks).
pub const FACT_WEEKS: u32 = 4;
/// COUNCIL CHOICE: greeting tone bands on standing peace, per-mille.
pub const WARM_PM: i32 = 600;
pub const COOL_PM: i32 = 400;
/// COUNCIL CHOICE: how much a Resting well pulls toward Mend (a Stressed one pulls `NEED_MAX`).
pub const MEND_RESTING: u16 = 600;

/// The four posts, in the client stub's order (client/src/living_day.rs:176-181; spec :24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Post { SanctuaryWell, HeartwoodWards, ThresholdPipe, DepthsLanding }

impl Post {
    /// Place-honest (spec :71): Threshold pipe is Tend-not-Take, Depths landing is restore-not-Take.
    pub fn may_take(self) -> bool { !matches!(self, Post::ThresholdPipe | Post::DepthsLanding) }
}

/// §5.1 :332 schedule blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block { Rest, Work, Meal, Gather, Home }

/// The sacred five (spec :24), in the client stub's order (living_day.rs:206-212). Declaration order is the goal id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verb { Tend, Take, Flow, Reserve, Mend }

/// §5.1 :333 (each 0..1 there), held as per-mille 0..=`NEED_MAX`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Needs { pub rest: u16, pub supply: u16, pub belonging: u16, pub purpose: u16 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactKind { Restored, TookFromStressed }

/// §5.1 :336: a House restored my well, or a House took from a Stressed node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fact { pub house: u64, pub kind: FactKind, pub week: u32 }

/// A tone id for the client to dress later (spec :25, :75). No line, no counter, no meter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone { Warm, Even, Cool }

/// What a greeting is keyed on (spec :25: Place + well mood) plus the tone standing and memory pick (§5.1 :337).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Greet { pub post: Post, pub mood: NodeState, pub tone: Tone }

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub id: u64,
    pub post: Post,
    pub schedule: [Block; DAY_PERIODS],
    pub needs: Needs,
    memory: Vec<Fact>,
}

/// Utility pick (§5.1 :334): Tend scores the purpose gap, Mend a tired well, Take the supply gap on a Glowing well
/// at a post that allows it. Flow and Reserve are not picked in this slice. Highest wins; a tie goes to the lower goal
/// id (no target entity yet for §5.1 :334's entity id), never to hash order. Needs above `NEED_MAX` read as `NEED_MAX`.
pub fn pick(needs: &Needs, post: Post, well: NodeState) -> Verb {
    let gap = |n: u16| NEED_MAX - n.min(NEED_MAX);
    let mend = match well { NodeState::Stressed => NEED_MAX, NodeState::Resting => MEND_RESTING, _ => 0 };
    let take = if post.may_take() && well == NodeState::Glowing { gap(needs.supply) } else { 0 };
    [(Verb::Tend, gap(needs.purpose)), (Verb::Take, take), (Verb::Mend, mend)]
        .into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|(v, _)| v).unwrap_or(Verb::Tend)
}

impl Agent {
    /// Starts with every need full and an empty memory.
    pub fn new(id: u64, post: Post, schedule: [Block; DAY_PERIODS]) -> Self {
        Self { id, post, schedule, needs: Needs { rest: NEED_MAX, supply: NEED_MAX, belonging: NEED_MAX, purpose: NEED_MAX }, memory: Vec::new() }
    }

    /// The block for a day-period index; `None` past Night, never a wrap.
    pub fn block(&self, period: u8) -> Option<Block> { self.schedule.get(usize::from(period)).copied() }

    pub fn memory(&self) -> &[Fact] { &self.memory }

    /// One sim hour: every need decays, then the block refills (Rest and Home rest, Meal supply and belonging,
    /// Gather belonging). A Work block picks a verb, which refills purpose (Tend, Mend) or supply (Take), and
    /// returns it. `None` for any other block (needs still move); a bad period returns `None` and changes nothing.
    pub fn hour(&mut self, period: u8, well: NodeState) -> Option<Verb> {
        let block = self.block(period)?;
        let n = &mut self.needs;
        for x in [&mut n.rest, &mut n.supply, &mut n.belonging, &mut n.purpose] { *x = (*x).min(NEED_MAX).saturating_sub(NEED_DECAY); }
        let fill = |x: &mut u16| *x = x.saturating_add(NEED_REFILL).min(NEED_MAX);
        let verb = (block == Block::Work).then(|| pick(n, self.post, well));
        match (block, verb) {
            (Block::Rest | Block::Home, _) => fill(&mut n.rest),
            (Block::Meal, _) => { fill(&mut n.supply); fill(&mut n.belonging) }
            (Block::Gather, _) => fill(&mut n.belonging),
            (_, Some(Verb::Take)) => fill(&mut n.supply),
            _ => fill(&mut n.purpose),
        }
        verb
    }

    /// Stores a fact in the 16 slots. The same fact twice is stored once, so repeating a deed in one week can't stack.
    /// Once full it overwrites, in order: a fact already out of its window at the new fact's week, then the oldest
    /// restore, then the oldest take. A restore, or a take older than its victim, never overwrites a live take; it is dropped, so good deeds by
    /// other Houses can't wash out a harm, though 16 live takes still can. `week` must be now: a later week expires older facts. Returns whether it was stored.
    pub fn remember(&mut self, fact: Fact) -> bool {
        if self.memory.contains(&fact) { return false; }
        if self.memory.len() < MEMORY_SLOTS { self.memory.push(fact); return true; }
        let live = |f: &Fact| u64::from(f.week) + u64::from(FACT_WEEKS) > u64::from(fact.week);
        let harm = |f: &Fact| f.kind == FactKind::TookFromStressed;
        let Some((slot, old)) = self.memory.iter().copied().enumerate().min_by_key(|(i, f)| (live(f), harm(f), f.week, *i)) else { return false };
        if live(&old) && harm(&old) && (!harm(&fact) || fact.week < old.week) { return false; }
        self.memory[slot] = fact;
        true
    }

    /// The greeting for `house` in `week`. Standing peace is floored to per-mille (non-finite reads 0). Facts about
    /// the house in the last `FACT_WEEKS` weeks, none from later weeks, net +1 per restore and -1 per take from a
    /// Stressed node. Any net harm or low peace reads Cool; Warm needs net good and high peace.
    pub fn greet(&self, house: u64, standing: &ShardStanding, well: NodeState, week: u32) -> Greet {
        let peace = if standing.peace.is_finite() { (standing.peace.clamp(0.0, 1.0) * 1000.0).floor() as i32 } else { 0 };
        let net: i32 = self.memory.iter().filter(|f| f.house == house && f.week <= week && u64::from(f.week) + u64::from(FACT_WEEKS) > u64::from(week))
            .map(|f| if f.kind == FactKind::Restored { 1 } else { -1 }).sum();
        let tone = if net < 0 || peace < COOL_PM { Tone::Cool } else if net > 0 && peace >= WARM_PM { Tone::Warm } else { Tone::Even };
        Greet { post: self.post, mood: well, tone }
    }
}

/// §5.3 :348-353 level-of-detail tiers, nearest first. Declaration order is the tier id; a demotion moves to the next id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier { Near, Place, Hex, Aggregate }

impl Tier {
    /// One tier further (§5.4 :370); `Aggregate` stays `Aggregate`.
    pub fn demoted(self) -> Tier { match self { Tier::Near => Tier::Place, Tier::Place => Tier::Hex, _ => Tier::Aggregate } }
}

/// What the caller saw this tick: the tier an agent qualifies for by §5.3's Who column, and its distance rank
/// (0 nearest). The caller owns both; this file reads no view, camera, position or client state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen { pub id: u64, pub house: u64, pub want: Tier, pub rank: u32 }

/// §5.4 :361-367 count rows. The µs and ms rows are not modelled here and nothing claims them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Budget { Medium, Low }

impl Budget {
    /// Caps on L0, L1 and L2 agents and on L3 Houses (§5.4 :364-367).
    pub fn caps(self) -> [usize; 4] { match self { Budget::Medium => [32, 256, 2000, 64], Budget::Low => [16, 128, 1000, 32] } }
}

/// One tier assignment. `slot` is the agent's place in its tier's (rank, id) order; L3 Houses get theirs in `houses`. `demoted` counts tier steps, not agents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan { pub tiers: Vec<(u64, Tier, usize)>, pub houses: Vec<u64>, pub demoted: usize, pub houses_over: bool }

/// Deterministic promote and demote (§5.3 :355, §5.4 :370). Each id is kept once, at its furthest want and rank
/// (then its lowest House), so a repeated entry can't buy a nearer tier and input order never matters. No agent is
/// placed nearer than it wants. Each tier keeps its nearest `cap` by (rank, id) and demotes the rest one tier, so ties
/// go to the lower entity id (§5.1 :334). Nobody is dropped: L3 holds every remaining agent, grouped by House, and
/// `houses_over` says the House cap is passed.
pub fn plan(seen: &[Seen], budget: Budget) -> Plan {
    let mut v = seen.to_vec();
    v.sort_by(|a, b| a.id.cmp(&b.id).then(b.want.cmp(&a.want)).then(b.rank.cmp(&a.rank)).then(a.house.cmp(&b.house)));
    v.dedup_by_key(|s| s.id);
    v.sort_by_key(|s| (s.rank, s.id));
    let caps = budget.caps();
    let mut demoted = 0;
    for (t, tier) in [Tier::Near, Tier::Place, Tier::Hex].into_iter().enumerate() {
        for s in v.iter_mut().filter(|s| s.want == tier).skip(caps[t]) { s.want = tier.demoted(); demoted += 1; }
    }
    let mut seen_at = [0usize; 4];
    let tiers = v.iter().map(|s| { let k = &mut seen_at[s.want as usize]; *k += 1; (s.id, s.want, *k - 1) }).collect();
    let houses: Vec<u64> = v.iter().filter(|s| s.want == Tier::Aggregate).map(|s| s.house)
        .collect::<std::collections::BTreeSet<u64>>().into_iter().collect();
    Plan { tiers, houses_over: houses.len() > caps[3], houses, demoted }
}

/// Update periods in sim ticks for L1, L2 and L3 (§5.3 :351-353). COUNCIL CHOICE, with no tick rate implied; L0
/// runs every tick it is asked. A zero period reads as 1, which counts more work, never less.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cadence { pub place: u64, pub hex: u64, pub day: u64 }

impl Cadence {
    /// Slot `k` of a tier with period `p` runs when `tick % p == k % p`, so a tier of `n` spreads to at most
    /// `ceil(n / p)` a tick, and while the plan holds each slot runs once in any `p` ticks in a row.
    pub fn due(self, tier: Tier, slot: usize, tick: u64) -> bool {
        let p = match tier { Tier::Near => 1, Tier::Place => self.place, Tier::Hex => self.hex, Tier::Aggregate => self.day }.max(1);
        tick % p == slot as u64 % p
    }
}

/// Updates due on one tick, per tier: agents for L0-L2, Houses for L3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Work { pub near: u64, pub place: u64, pub hex: u64, pub houses: u64 }

/// The per-tick work counter (card :770): how many slots `Cadence::due` runs on `tick`. L3 counts Houses, not agents.
pub fn work(plan: &Plan, cadence: Cadence, tick: u64) -> Work {
    let due = |tier: Tier| plan.tiers.iter().filter(|t| t.1 == tier && cadence.due(tier, t.2, tick)).count() as u64;
    let houses = (0..plan.houses.len()).filter(|&k| cadence.due(Tier::Aggregate, k, tick)).count() as u64;
    Work { near: due(Tier::Near), place: due(Tier::Place), hex: due(Tier::Hex), houses }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shard_sim::snapshot_digest;
    use crate::stranger_loop_proof::{climate_week_fixture, hour_three_held_fixture};

    const DAY: [Block; DAY_PERIODS] = [Block::Meal, Block::Work, Block::Gather, Block::Rest];

    fn standing(peace: f32) -> ShardStanding { ShardStanding { peace, ..ShardStanding::default() } }

    #[test]
    fn npc_agent_1_the_hour_finishes_with_zero_agents() {
        let alone = hour_three_held_fixture();
        assert!(alone.complete && alone.hour_three_complete && alone.ledger_settled(), "spec :27: the hour finishes with no person in it");
        let (climate, s, week) = climate_week_fixture();
        let before = snapshot_digest(&climate, &s, &week);
        let posts = [Post::SanctuaryWell, Post::HeartwoodWards, Post::ThresholdPipe, Post::DepthsLanding];
        let mut town: Vec<Agent> = posts.into_iter().zip(1..).map(|(p, id)| Agent::new(id, p, DAY)).collect();
        let (mut worked, mut mended) = (0, 0);
        for h in 0..96u8 {
            for a in &mut town {
                let v = a.hour(h % 4, NodeState::Stressed);
                (worked, mended) = (worked + usize::from(v.is_some()), mended + usize::from(v == Some(Verb::Mend)));
                assert_eq!(a.greet(1, &s, NodeState::Stressed, 0).post, a.post);
            }
        }
        assert_eq!((worked, mended, town[0].needs), (96, 96, Needs { rest: 1000, supply: 850, belonging: 950, purpose: 900 }), "the agents really ran 24 days");
        assert_eq!(hour_three_held_fixture(), alone, "structural until wiring: no agent API reaches the pack (test 6)");
        assert_eq!(snapshot_digest(&climate, &s, &week), before, "agents read climate and standing, never write them");
    }

    #[test]
    fn npc_agent_1_schedule_rides_the_four_periods() {
        let mut a = Agent::new(7, Post::HeartwoodWards, DAY);
        assert_eq!((a.block(0), a.block(1), a.block(3), a.block(4), a.block(u8::MAX)), (Some(Block::Meal), Some(Block::Work), Some(Block::Rest), None, None));
        let start = a.clone();
        assert_eq!(a.hour(4, NodeState::Glowing), None);
        assert_eq!(a, start, "a period past Night changes nothing");
        let day: Vec<_> = (0..4).map(|p| a.hour(p, NodeState::Idle)).collect();
        assert_eq!(day, [None, Some(Verb::Tend), None, None]);
        assert_eq!(a.needs, Needs { rest: 1000, supply: 850, belonging: 950, purpose: 900 }, "decay 50 an hour, refill 300, capped at 1000");
        let mut b = start.clone();
        for p in 0..4 { b.hour(p, NodeState::Idle); }
        assert_eq!((b, a.post), (a.clone(), Post::HeartwoodWards), "a replay is exact, and the post is the same post twice");
        let half = Needs { rest: 500, supply: 500, belonging: 500, purpose: 500 };
        let mut c = Agent::new(8, Post::DepthsLanding, [Block::Meal, Block::Home, Block::Home, Block::Home]);
        c.needs = half;
        assert_eq!((c.hour(0, NodeState::Idle), c.needs), (None, Needs { rest: 450, supply: 750, belonging: 750, purpose: 450 }), "Meal feeds supply and belonging");
        assert_eq!((c.hour(2, NodeState::Idle), c.needs), (None, Needs { rest: 700, supply: 700, belonging: 700, purpose: 400 }), "Home rests");
    }

    #[test]
    fn npc_agent_1_goal_pick_is_place_honest_with_id_tie_break() {
        let hungry = Needs { rest: 0, supply: 0, belonging: 0, purpose: NEED_MAX };
        assert_eq!(pick(&hungry, Post::SanctuaryWell, NodeState::Glowing), Verb::Take);
        assert_eq!(pick(&hungry, Post::HeartwoodWards, NodeState::Glowing), Verb::Take);
        for post in [Post::ThresholdPipe, Post::DepthsLanding] {
            assert_eq!(pick(&hungry, post, NodeState::Glowing), Verb::Tend, "spec :71: no Take at the pipe or the landing");
        }
        assert_eq!(pick(&hungry, Post::SanctuaryWell, NodeState::Stressed), Verb::Mend, "a Stressed well is never taken from");
        assert_eq!(pick(&hungry, Post::SanctuaryWell, NodeState::Resting), Verb::Mend);
        let idle = Needs { purpose: 0, ..hungry };
        assert_eq!(pick(&idle, Post::DepthsLanding, NodeState::Stressed), Verb::Tend, "1000 against 1000: the lower goal id wins");
        let some = Needs { purpose: 300, ..hungry };
        assert_eq!((pick(&some, Post::ThresholdPipe, NodeState::Stressed), pick(&some, Post::ThresholdPipe, NodeState::Resting)), (Verb::Mend, Verb::Tend), "a gap of 700 beats a Resting pull of 600, never a Stressed one");
        let mut t = Agent::new(2, Post::SanctuaryWell, [Block::Work; DAY_PERIODS]);
        t.needs = hungry;
        assert_eq!((t.hour(1, NodeState::Glowing), t.needs.supply, t.needs.purpose), (Some(Verb::Take), NEED_REFILL, 950), "Take refills supply, not purpose");
        let full = Needs { rest: u16::MAX, supply: u16::MAX, belonging: u16::MAX, purpose: u16::MAX };
        assert_eq!(pick(&full, Post::SanctuaryWell, NodeState::Glowing), Verb::Tend, "needs past the cap read as full; nothing underflows");
        let mut a = Agent::new(1, Post::SanctuaryWell, [Block::Work; DAY_PERIODS]);
        a.needs = full;
        assert_eq!((a.hour(0, NodeState::Idle), a.needs.purpose, a.needs.rest), (Some(Verb::Tend), NEED_MAX, 950));
    }

    #[test]
    fn npc_agent_1_memory_ring_keeps_16_and_a_repeat_never_stacks() {
        let mut a = Agent::new(1, Post::SanctuaryWell, DAY);
        let fact = |week| Fact { house: 9, kind: FactKind::Restored, week };
        assert!(a.remember(fact(0)) && !a.remember(fact(0)), "the same deed in one week is stored once");
        for w in 1..20 { assert!(a.remember(fact(w))); }
        assert_eq!(a.memory().len(), MEMORY_SLOTS);
        assert_eq!(a.memory().iter().map(|f| f.week).min(), Some(4), "the four oldest were overwritten");
        assert!(a.remember(fact(0)), "an overwritten fact is new again");
    }

    #[test]
    fn npc_agent_1_greeting_is_a_tone_id_from_standing_and_memory() {
        let mut a = Agent::new(1, Post::ThresholdPipe, DAY);
        let tone = |a: &Agent, peace: f32, week| a.greet(9, &standing(peace), NodeState::Tended, week).tone;
        assert_eq!(a.greet(9, &standing(0.72), NodeState::Tended, 0), Greet { post: Post::ThresholdPipe, mood: NodeState::Tended, tone: Tone::Even });
        a.remember(Fact { house: 9, kind: FactKind::Restored, week: 2 });
        assert_eq!((tone(&a, 0.72, 2), tone(&a, 0.5999, 2), tone(&a, 0.6, 2)), (Tone::Warm, Tone::Even, Tone::Warm), "peace floors: 599 is not warm");
        assert_eq!(a.greet(8, &standing(0.72), NodeState::Tended, 2).tone, Tone::Even, "a fact about House 9 says nothing about House 8");
        assert_eq!((tone(&a, 0.72, 1), tone(&a, 0.72, 5), tone(&a, 0.72, 6)), (Tone::Even, Tone::Warm, Tone::Even), "a fact counts from its week for four weeks");
        assert_eq!((tone(&a, f32::NAN, 2), tone(&a, f32::INFINITY, 2), tone(&a, 0.399, 2), tone(&a, 0.4, 2)), (Tone::Cool, Tone::Cool, Tone::Cool, Tone::Even), "a bad or low peace reads cool; 400 does not");
        assert!(!a.remember(Fact { house: 9, kind: FactKind::Restored, week: 2 }));
        a.remember(Fact { house: 9, kind: FactKind::TookFromStressed, week: 2 });
        assert_eq!((tone(&a, 1.0, 2), a.greet(8, &standing(1.0), NodeState::Tended, 2).tone), (Tone::Even, Tone::Even), "a repeated restore can't outweigh a take; other Houses are unaffected");
        a.remember(Fact { house: 9, kind: FactKind::TookFromStressed, week: 3 });
        assert_eq!((tone(&a, 1.0, 3), tone(&a, 1.0, u32::MAX)), (Tone::Cool, Tone::Even), "net harm reads cool at any peace, and fades");
        let mut late = Agent::new(3, Post::SanctuaryWell, DAY);
        late.remember(Fact { house: 9, kind: FactKind::Restored, week: u32::MAX - 3 });
        assert_eq!((tone(&late, 1.0, u32::MAX - 4), tone(&late, 1.0, u32::MAX - 1), tone(&late, 1.0, u32::MAX)), (Tone::Even, Tone::Warm, Tone::Warm), "the window neither wraps nor shortens at the top of u32");
    }

    #[test]
    fn npc_agent_1_writes_no_line_no_book_and_no_client() {
        let code = include_str!("npc_agent.rs").split("\n#[cfg(test)]\nmod tests").next().unwrap();
        assert!(!code.contains('"'), "no string literal: tones are ids, lines are for the client and Sherif");
        for wire in ["hour_two", "HourTwoPack", "&mut Shard", "&mut crate", "WeekAudit", "embassy", "ledger_", "client::", "powrush", "serde", "std::fs", "std::time", "Instant"] {
            assert!(!code.contains(wire), "{wire}");
        }
    }

    #[test]
    fn npc_agent_1_a_harm_outlasts_other_houses_good_deeds() {
        let mut a = Agent::new(1, Post::SanctuaryWell, DAY);
        let fact = |house, kind, week| Fact { house, kind, week };
        assert!(a.remember(fact(9, FactKind::TookFromStressed, 0)));
        for h in 100..140 { assert!(a.remember(fact(h, FactKind::Restored, 1)), "a restore overwrites the oldest restore"); }
        assert!(a.memory().contains(&fact(9, FactKind::TookFromStressed, 0)), "40 good deeds by others can't evict House 9's take");
        assert_eq!((a.memory().len(), a.greet(9, &standing(1.0), NodeState::Idle, 3).tone), (MEMORY_SLOTS, Tone::Cool));
        let mut b = Agent::new(2, Post::SanctuaryWell, DAY);
        for h in 200..216 { b.remember(fact(h, FactKind::TookFromStressed, 2)); }
        assert!(!b.remember(fact(9, FactKind::Restored, 5)) && !b.remember(fact(9, FactKind::TookFromStressed, 1)), "a restore, or an older take, never overwrites a live take");
        assert!(b.remember(fact(9, FactKind::TookFromStressed, 5)) && !b.memory().contains(&fact(200, FactKind::TookFromStressed, 2)), "a take overwrites the oldest take, lowest slot first");
        assert!(b.remember(fact(9, FactKind::Restored, 6)) && !b.memory().contains(&fact(201, FactKind::TookFromStressed, 2)), "a take out of its window goes first");
        let mut c = Agent::new(3, Post::SanctuaryWell, DAY);
        c.remember(fact(9, FactKind::TookFromStressed, 2));
        for h in 300..315 { c.remember(fact(h, FactKind::Restored, 8)); }
        assert!(c.remember(fact(400, FactKind::Restored, 10)) && !c.memory().contains(&fact(9, FactKind::TookFromStressed, 2)) && c.remember(fact(401, FactKind::Restored, 11)) && c.memory().contains(&fact(400, FactKind::Restored, 10)), "an expired take goes first, then the oldest week, not the lowest slot");
    }

    fn flood(n: u64, want: Tier) -> Vec<Seen> { (0..n).map(|i| Seen { id: (i * 7919) % n, house: i % 100, want, rank: u32::try_from(i).unwrap() }).collect() }

    #[test]
    fn npc_lod_1_a_flood_fills_each_tier_to_its_cap_and_drops_nobody() {
        for (budget, near, place, hex, demoted) in [(Budget::Medium, 32, 256, 2000, 6392), (Budget::Low, 16, 128, 1000, 7696)] {
            let p = plan(&flood(3000, Tier::Near), budget);
            let count = |t| p.tiers.iter().filter(|x| x.1 == t).count();
            assert_eq!((count(Tier::Near), count(Tier::Place), count(Tier::Hex), count(Tier::Aggregate)), (near, place, hex, 3000 - near - place - hex));
            let mut ids: Vec<u64> = p.tiers.iter().map(|x| x.0).collect();
            ids.sort_unstable();
            assert_eq!(ids, (0..3000).collect::<Vec<_>>(), "every agent is placed exactly once");
            assert_eq!((p.demoted, p.houses.len(), p.houses_over), (demoted, 100, true), "100 far Houses pass the House cap; none is dropped");
            assert!(p.tiers.iter().take(near).all(|x| x.1 == Tier::Near) && p.tiers[near].1 == Tier::Place, "the nearest keep L0");
            for t in [Tier::Near, Tier::Place, Tier::Hex, Tier::Aggregate] {
                assert!(p.tiers.iter().filter(|x| x.1 == t).map(|x| x.2).eq(0..count(t)), "slots run 0.. in each tier, in (rank, id) order");
            }
        }
        let at_cap = plan(&flood(32, Tier::Near), Budget::Medium);
        let over = plan(&flood(33, Tier::Near), Budget::Medium);
        assert_eq!((at_cap.demoted, over.demoted, over.tiers[32].1, over.tiers[31].1), (0, 1, Tier::Place, Tier::Near), "exactly the cap stays; one more demotes the furthest");
        let far = plan(&flood(64, Tier::Aggregate), Budget::Medium);
        let low = |n| plan(&flood(n, Tier::Aggregate), Budget::Low).houses_over;
        assert_eq!((far.houses.len(), far.houses_over, low(32), low(33)), (64, false, false, true), "the House caps are 64 and 32");
        assert_eq!(plan(&[], Budget::Low), Plan { tiers: Vec::new(), houses: Vec::new(), demoted: 0, houses_over: false });
    }

    #[test]
    fn npc_lod_1_never_promotes_and_ties_go_to_the_lower_id() {
        let mut seen = flood(300, Tier::Place);
        let p = plan(&seen, Budget::Medium);
        assert!(p.tiers.iter().all(|x| x.1 >= Tier::Place), "no agent is placed nearer than it wants");
        seen.reverse();
        assert_eq!(plan(&seen, Budget::Medium), p, "input order changes nothing");
        let tie: Vec<Seen> = (0..40).rev().map(|id| Seen { id, house: 1, want: Tier::Near, rank: 0 }).collect();
        let t = plan(&tie, Budget::Medium);
        assert!(t.tiers.iter().all(|x| (x.1 == Tier::Near) == (x.0 < 32)), "equal ranks: the lower entity id keeps L0");
        let twice = [Seen { id: 5, house: 1, want: Tier::Hex, rank: 9 }, Seen { id: 5, house: 1, want: Tier::Near, rank: 0 }];
        assert_eq!(plan(&twice, Budget::Medium).tiers, [(5, Tier::Hex, 0)], "a repeated id is kept once, at its furthest want");
        let mut near: Vec<Seen> = (1..=32).map(|r| Seen { id: 100 + u64::from(r), house: 1, want: Tier::Near, rank: r }).collect();
        near.extend([Seen { id: 5, house: 1, want: Tier::Near, rank: 40 }, Seen { id: 5, house: 1, want: Tier::Near, rank: 0 }]);
        assert_eq!(plan(&near, Budget::Medium).tiers.last(), Some(&(5, Tier::Place, 0)), "a repeated id is kept at its furthest rank");
        let split = [Seen { id: 5, house: 8, want: Tier::Aggregate, rank: 0 }, Seen { id: 5, house: 3, want: Tier::Aggregate, rank: 0 }];
        assert_eq!((plan(&split, Budget::Low).houses, plan(&[split[1], split[0]], Budget::Low).houses), (vec![3], vec![3]), "one id, two Houses: the lower House, in either order");
        let far = [Seen { id: 1, house: 1, want: Tier::Near, rank: u32::MAX }, Seen { id: u64::MAX, house: u64::MAX, want: Tier::Near, rank: 0 }];
        assert_eq!(plan(&far, Budget::Low).tiers, [(u64::MAX, Tier::Near, 0), (1, Tier::Near, 1)]);
        assert_eq!((Tier::Near.demoted(), Tier::Place.demoted(), Tier::Hex.demoted(), Tier::Aggregate.demoted()), (Tier::Place, Tier::Hex, Tier::Aggregate, Tier::Aggregate));
    }

    #[test]
    fn npc_lod_1_work_counter_spreads_each_tier_and_runs_each_member_once() {
        let p = plan(&flood(3000, Tier::Near), Budget::Medium);
        let c = Cadence { place: 10, hex: 100, day: 2400 };
        let mut sum = [0u128; 4];
        for tick in 0..2400u64 {
            let w = work(&p, c, tick);
            assert!(w.near == 32 && w.place <= 26 && w.hex <= 20 && w.houses <= 1, "at most ceil(n / p) a tick");
            for (s, x) in sum.iter_mut().zip([w.near, w.place, w.hex, w.houses]) { *s = s.saturating_add(u128::from(x)); }
        }
        assert_eq!(sum, [32 * 2400, 256 * 240, 2000 * 24, 100], "each member runs exactly once per period");
        assert_eq!((work(&p, c, 0), work(&p, c, 9)), (Work { near: 32, place: 26, hex: 20, houses: 1 }, Work { near: 32, place: 25, hex: 20, houses: 1 }));
        assert_eq!(work(&p, Cadence { place: 0, hex: 0, day: 0 }, u64::MAX), Work { near: 32, place: 256, hex: 2000, houses: 100 }, "a zero period counts every member every tick");
        assert_eq!(work(&p, Cadence { place: u64::MAX, hex: u64::MAX, day: u64::MAX }, u64::MAX - 1).place, 0, "slot 255 is not due at tick u64::MAX - 1");
        assert_eq!(work(&plan(&[], Budget::Low), c, 7), Work::default());
        assert!((0..10).all(|t| c.due(Tier::Place, 13, t) == (t == 3)) && (0..5).all(|t| c.due(Tier::Near, 99, t)), "slot 13 of a 10-tick tier runs on tick 3");
    }

    #[test]
    fn npc_lod_1_an_agent_fits_the_memory_row() {
        let mut a = Agent::new(1, Post::SanctuaryWell, DAY);
        for w in 0..40 { a.remember(Fact { house: u64::from(w), kind: FactKind::TookFromStressed, week: w }); }
        let bytes = std::mem::size_of::<Agent>() + a.memory.capacity() * std::mem::size_of::<Fact>();
        assert_eq!((a.memory.capacity(), bytes <= 1024), (MEMORY_SLOTS, true), "§5.4 :368: at most 1 KiB per agent");
    }
}
