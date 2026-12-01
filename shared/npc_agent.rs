//! NPC-AGENT-1 — offline agent model (docs/LAYERED_GAMES_AND_SERVER.md §10 card 4 :760-764; §5.1 :328-340).
//! Rung E law is docs/NPC_SCHEDULE_SPEC.md (LAYERED :326). Pure data: an agent keeps a schedule on the existing
//! day's four periods, four needs, a 16-slot memory and a greeting tone, and picks a sacred-five verb at its post.
//! It reads climate and standing by shared reference only and returns ids, never lines; applying a verb, any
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
    next: usize,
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
        Self { id, post, schedule, needs: Needs { rest: NEED_MAX, supply: NEED_MAX, belonging: NEED_MAX, purpose: NEED_MAX }, memory: Vec::new(), next: 0 }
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

    /// Stores a fact in the ring, overwriting the oldest once full. The same fact twice is stored once, so
    /// repeating a deed in one week can't stack. Returns whether it was stored.
    pub fn remember(&mut self, fact: Fact) -> bool {
        if self.memory.contains(&fact) { return false; }
        if self.memory.len() < MEMORY_SLOTS { self.memory.push(fact); } else { self.memory[self.next] = fact; }
        self.next = (self.next + 1) % MEMORY_SLOTS;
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
        for wire in ["hour_two", "HourTwoPack", "&mut Shard", "&mut crate", "WeekAudit", "embassy", "ledger_", "client::", "powrush", "serde", "std::fs"] {
            assert!(!code.contains(wire), "{wire}");
        }
    }
}
