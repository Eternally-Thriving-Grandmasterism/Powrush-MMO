//! GUILD-WAR-RULES-SIM-1: unified guild diplomacy and the dedicated Guild War zone and weekly server war rules
//! (docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md §3 and §4 card 4; Sherif t3256u, 2026-12-16: one guild system run
//! like Conquer Online's guilds but better, with guilds managing their own diplomacy in real time; t3387u,
//! 2026-12-20: dedicated Guild War zones and rules for weekly server wars). The weekly window and score rules are
//! COMBAT_AND_PVP §10, which §3.2 keeps in force.
//!
//! Pure, deterministic, offline simulation only (§3.4). Time is a caller-supplied tick count: no clock, no RNG, no
//! hash order. Phase lengths, the diplomacy cooldown, the pole's strength and the tick length are caller-supplied
//! settings; no number the docs leave open is coined here. The one doc number used is the 48-hour declared window
//! (COMBAT_AND_PVP §10), kept as [`WAR_WINDOW_SECS`] for callers that count in seconds.
//! Nothing here opens a socket or wires the client. Online grey.

use crate::pk_rules::Zone;
use crate::zone_instance::{
    Diplomacy, GuildId, InstanceKind, Location, PlayerId, World, ZoneBook, ZoneId, ZoneRole,
};

/// The declared window of one cycle week: 48 real hours (COMBAT_AND_PVP §10 "Window", §22 "War window 48 h").
pub const WAR_WINDOW_SECS: u64 = 48 * 60 * 60;

/// A War calendar ballot may shift the window by two hours; it may not add a second war (COMBAT_AND_PVP §10).
pub const BALLOT_SHIFT_SECS: u64 = 2 * 60 * 60;

/// A hit on another player never pays XP, in or out of war (§3.3 "0 PvP hit XP").
pub const PVP_HIT_XP: u32 = 0;

/// The role-play label of a group. Every kind is one guild system, and the label carries no stat bonus (§3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GuildKind {
    Guild,
    Corporation,
    Clan,
    Gang,
}

impl GuildKind {
    /// Every label.
    pub const ALL: [GuildKind; 4] = [GuildKind::Guild, GuildKind::Corporation, GuildKind::Clan, GuildKind::Gang];

    /// The label's stat bonus: always none (§3.1).
    pub const fn stat_bonus(self) -> u32 {
        0
    }
}

/// One group in the unified guild system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuildRecord {
    pub id: GuildId,
    pub kind: GuildKind,
}

/// The registered guilds, one record per id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GuildRegistry {
    guilds: Vec<GuildRecord>,
}

impl GuildRegistry {
    pub fn new() -> GuildRegistry {
        GuildRegistry::default()
    }

    /// Registers a group under its label. An id registers once.
    pub fn register(&mut self, id: GuildId, kind: GuildKind) -> Result<(), GuildId> {
        if self.contains(id) {
            return Err(id);
        }
        self.guilds.push(GuildRecord { id, kind });
        self.guilds.sort_by_key(|g| g.id);
        Ok(())
    }

    pub fn contains(&self, id: GuildId) -> bool {
        self.guilds.iter().any(|g| g.id == id)
    }

    pub fn kind_of(&self, id: GuildId) -> Option<GuildKind> {
        self.guilds.iter().find(|g| g.id == id).map(|g| g.kind)
    }

    /// Every registered guild, lowest id first.
    pub fn guilds(&self) -> &[GuildRecord] {
        &self.guilds
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Diplomacy (§3.1)

/// How one guild stands toward another (§3.1: Allied, Neutral, Hostile or War).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Relation {
    Allied,
    Neutral,
    Hostile,
    War,
}

impl Relation {
    /// Every relation, in doc order.
    pub const ALL: [Relation; 4] = [Relation::Allied, Relation::Neutral, Relation::Hostile, Relation::War];
}

/// One guild's standing toward another. Diplomacy is directed: each guild manages its own side.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Standing {
    from: GuildId,
    to: GuildId,
    relation: Relation,
    changed_at: u64,
}

/// A guild fighting in a war, and the tick that war ends (or ended).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct WarLock {
    guild: GuildId,
    locked_from: u64,
    war_ends_at: u64,
}

/// Live guild diplomacy (§3.1). Changes apply at once ("in real time"), except that a guild fighting in an active
/// war, or still inside its cooldown after that war, cannot change its standing (no mid-war flip).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildDiplomacy {
    cooldown_ticks: u64,
    standings: Vec<Standing>,
    locks: Vec<WarLock>,
}

/// Why a diplomacy change or war lock was refused. A refusal changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiplomacyDenial {
    /// A guild has no standing toward itself.
    SameGuild(GuildId),
    /// One of the guilds is not registered.
    UnknownGuild(GuildId),
    /// Time went backwards.
    TimeWentBackwards { now: u64, last: u64 },
    /// The standing is already that relation.
    NoChange,
    /// The guild is fighting in an active war (§3.1).
    ActiveWar { guild: GuildId, war_ends_at: u64 },
    /// The guild is inside its cooldown after a war ended.
    WarCooldown { guild: GuildId, until: u64 },
    /// The guild is already locked in a war that has not ended, or in its cooldown.
    AlreadyInWar { guild: GuildId },
}

impl GuildDiplomacy {
    /// Empty diplomacy: every pair is Neutral. cooldown_ticks is the post-war cooldown (§3.1; its length is open,
    /// GDD_LOGISTICS_SOCIETY Q9), supplied by the caller.
    pub fn new(cooldown_ticks: u64) -> GuildDiplomacy {
        GuildDiplomacy { cooldown_ticks, standings: Vec::new(), locks: Vec::new() }
    }

    pub const fn cooldown_ticks(&self) -> u64 {
        self.cooldown_ticks
    }

    /// How from stands toward to. A guild toward itself, and any pair never set, reads Neutral.
    pub fn relation(&self, from: GuildId, to: GuildId) -> Relation {
        if from == to {
            return Relation::Neutral;
        }
        self.standings.iter().find(|s| s.from == from && s.to == to).map_or(Relation::Neutral, |s| s.relation)
    }

    /// The last tick from changed its standing toward to.
    pub fn changed_at(&self, from: GuildId, to: GuildId) -> Option<u64> {
        self.standings.iter().find(|s| s.from == from && s.to == to).map(|s| s.changed_at)
    }

    /// Two different guilds are allies only when each stands Allied toward the other.
    pub fn allied(&self, a: GuildId, b: GuildId) -> bool {
        a != b && self.relation(a, b) == Relation::Allied && self.relation(b, a) == Relation::Allied
    }

    /// The allied pairs as the ZONE-INSTANCE-CONTRACT-1 war-zone entry check reads them.
    pub fn zone_view(&self) -> Diplomacy {
        let mut pairs: Vec<(GuildId, GuildId)> = Vec::new();
        for s in &self.standings {
            let pair = if s.from <= s.to { (s.from, s.to) } else { (s.to, s.from) };
            if self.allied(s.from, s.to) && !pairs.contains(&pair) {
                pairs.push(pair);
            }
        }
        pairs.sort();
        Diplomacy::new(pairs)
    }

    /// Why guild may not change its diplomacy at now, if it is locked.
    pub fn lock_at(&self, guild: GuildId, now: u64) -> Option<DiplomacyDenial> {
        let lock = self.locks.iter().find(|l| l.guild == guild)?;
        if now < lock.locked_from {
            return None;
        }
        if now < lock.war_ends_at {
            return Some(DiplomacyDenial::ActiveWar { guild, war_ends_at: lock.war_ends_at });
        }
        let until = lock.war_ends_at.saturating_add(self.cooldown_ticks);
        if now < until {
            return Some(DiplomacyDenial::WarCooldown { guild, until });
        }
        None
    }

    /// Sets how from stands toward to, at once, unless from is locked by a war. Both guilds must be registered.
    pub fn set_relation(
        &mut self,
        registry: &GuildRegistry,
        from: GuildId,
        to: GuildId,
        relation: Relation,
        now: u64,
    ) -> Result<(), DiplomacyDenial> {
        if from == to {
            return Err(DiplomacyDenial::SameGuild(from));
        }
        for g in [from, to] {
            if !registry.contains(g) {
                return Err(DiplomacyDenial::UnknownGuild(g));
            }
        }
        let existing = self.standings.iter().find(|s| s.from == from && s.to == to).copied();
        match existing {
            Some(s) if now < s.changed_at => {
                return Err(DiplomacyDenial::TimeWentBackwards { now, last: s.changed_at });
            }
            Some(s) if s.relation == relation => return Err(DiplomacyDenial::NoChange),
            None if relation == Relation::Neutral => return Err(DiplomacyDenial::NoChange),
            _ => {}
        }
        if let Some(denial) = self.lock_at(from, now) {
            return Err(denial);
        }
        match self.standings.iter_mut().find(|s| s.from == from && s.to == to) {
            Some(s) => {
                s.relation = relation;
                s.changed_at = now;
            }
            None => self.standings.push(Standing { from, to, relation, changed_at: now }),
        }
        Ok(())
    }

    /// Locks a guild's diplomacy until war_ends_at plus the cooldown. Refused while an earlier lock still holds.
    pub fn lock_for_war(&mut self, guild: GuildId, now: u64, war_ends_at: u64) -> Result<(), DiplomacyDenial> {
        if self.lock_at(guild, now).is_some() {
            return Err(DiplomacyDenial::AlreadyInWar { guild });
        }
        self.locks.retain(|l| l.guild != guild);
        self.locks.push(WarLock { guild, locked_from: now, war_ends_at });
        self.locks.sort_by_key(|l| l.guild);
        Ok(())
    }

    /// When a war ends early, the locks of its guilds end with it; the cooldown then runs from ended_at.
    pub fn war_ended_early(&mut self, guilds: &[GuildId], ended_at: u64) {
        for l in &mut self.locks {
            if guilds.contains(&l.guild) && ended_at < l.war_ends_at {
                l.war_ends_at = ended_at;
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Weekly schedule (§3.2, COMBAT_AND_PVP §10)

/// Where a weekly war is in its week. Each phase runs from its start tick up to, not including, the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Phase {
    /// Before the announcement.
    BeforeAnnouncement,
    /// The war is announced, with a countdown to its start.
    Announcement,
    /// Guilds register to attack, and last week's holder defends.
    Registration,
    /// The declared window: the war is fought.
    ActiveWar,
    /// The window is over and the winner is settled.
    Settlement,
    /// Peacetime after settlement, until the next week's announcement.
    Peacetime,
}

impl Phase {
    /// Every phase, in week order.
    pub const ALL: [Phase; 6] = [
        Phase::BeforeAnnouncement,
        Phase::Announcement,
        Phase::Registration,
        Phase::ActiveWar,
        Phase::Settlement,
        Phase::Peacetime,
    ];
}

/// One week's phase boundaries, in caller ticks. Every length is the shard's own setting (§3.2 "configurable per
/// shard"); none is coined here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekSchedule {
    pub announce_at: u64,
    pub register_at: u64,
    pub war_starts_at: u64,
    pub war_ends_at: u64,
    pub settle_ends_at: u64,
    /// When the next week's announcement starts.
    pub next_announce_at: u64,
}

/// Why a week's boundaries are not well formed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleFault {
    /// Each boundary must be strictly after the one before it.
    OutOfOrder,
}

impl WeekSchedule {
    /// Checks that the boundaries strictly increase.
    pub fn new(
        announce_at: u64,
        register_at: u64,
        war_starts_at: u64,
        war_ends_at: u64,
        settle_ends_at: u64,
        next_announce_at: u64,
    ) -> Result<WeekSchedule, ScheduleFault> {
        let b = [announce_at, register_at, war_starts_at, war_ends_at, settle_ends_at, next_announce_at];
        if b.windows(2).any(|w| w[0] >= w[1]) {
            return Err(ScheduleFault::OutOfOrder);
        }
        Ok(WeekSchedule { announce_at, register_at, war_starts_at, war_ends_at, settle_ends_at, next_announce_at })
    }

    /// The phase at tick now.
    pub const fn phase_at(&self, now: u64) -> Phase {
        if now < self.announce_at {
            Phase::BeforeAnnouncement
        } else if now < self.register_at {
            Phase::Announcement
        } else if now < self.war_starts_at {
            Phase::Registration
        } else if now < self.war_ends_at {
            Phase::ActiveWar
        } else if now < self.settle_ends_at {
            Phase::Settlement
        } else {
            Phase::Peacetime
        }
    }

    /// The in-game countdown (§3.2): ticks until the war starts, while it is still ahead.
    pub const fn countdown_to_start(&self, now: u64) -> Option<u64> {
        if now < self.war_starts_at { Some(self.war_starts_at - now) } else { None }
    }

    /// The in-game countdown while the war runs: ticks until the declared window ends.
    pub const fn countdown_to_end(&self, now: u64) -> Option<u64> {
        if now >= self.war_starts_at && now < self.war_ends_at { Some(self.war_ends_at - now) } else { None }
    }

    /// The length of the declared window, in ticks.
    pub const fn window_ticks(&self) -> u64 {
        self.war_ends_at - self.war_starts_at
    }
}

/// The weekly prime-time window of a shard (§3.2), in seconds from the shard's cycle start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrimeTime {
    /// Seconds from the start of the cycle week to the window's start.
    pub offset_secs: u64,
    /// Seconds in one cycle week.
    pub week_secs: u64,
}

/// Why a prime-time window does not fit its week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimeTimeFault {
    ZeroWeek,
    /// The 48-hour window would run past the end of the week.
    WindowPastWeek,
}

impl PrimeTime {
    pub fn new(offset_secs: u64, week_secs: u64) -> Result<PrimeTime, PrimeTimeFault> {
        if week_secs == 0 {
            return Err(PrimeTimeFault::ZeroWeek);
        }
        if offset_secs.checked_add(WAR_WINDOW_SECS).is_none_or(|end| end > week_secs) {
            return Err(PrimeTimeFault::WindowPastWeek);
        }
        Ok(PrimeTime { offset_secs, week_secs })
    }

    /// The declared window of week index (from 0): [start, start + 48 h).
    pub fn window(&self, week_index: u64) -> (u64, u64) {
        let start = week_index.saturating_mul(self.week_secs).saturating_add(self.offset_secs);
        (start, start.saturating_add(WAR_WINDOW_SECS))
    }
}

/// Why a ballot shift was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowShiftDenial {
    OverTwoHours,
    OutsideWeek,
}

/// Moves a window by shift_secs, forward when later is true, refusing a shift over two hours or one that leaves
/// [week_start, week_end).
pub fn shift_window(
    window: (u64, u64),
    shift_secs: u64,
    later: bool,
    week: (u64, u64),
) -> Result<(u64, u64), WindowShiftDenial> {
    if shift_secs > BALLOT_SHIFT_SECS {
        return Err(WindowShiftDenial::OverTwoHours);
    }
    let moved = if later {
        (window.0.checked_add(shift_secs), window.1.checked_add(shift_secs))
    } else {
        (window.0.checked_sub(shift_secs), window.1.checked_sub(shift_secs))
    };
    match moved {
        (Some(s), Some(e)) if s >= week.0 && e <= week.1 => Ok((s, e)),
        _ => Err(WindowShiftDenial::OutsideWeek),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// War maps (COMBAT_AND_PVP §10.1)

/// The weekly war maps, which rotate one per war week, in order, then repeat (COMBAT_AND_PVP §10.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WarMap {
    PoleHold,
    CorridorCut,
    RestoreRace,
    StatueBreak,
    TwinGate,
}

impl WarMap {
    /// The rotation, in doc order.
    pub const ROTATION: [WarMap; 5] =
        [WarMap::PoleHold, WarMap::CorridorCut, WarMap::RestoreRace, WarMap::StatueBreak, WarMap::TwinGate];

    /// The map of war week index (from 0).
    pub const fn for_week(week_index: u64) -> WarMap {
        WarMap::ROTATION[(week_index % 5) as usize]
    }
}

/// The war settings the docs leave open, supplied by the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarRules {
    /// The Charter Pole's full strength. Conquer Online-style: attackers wear it down and it flips when it breaks.
    pub pole_strength: u64,
    /// Ticks in one real minute, for the §10 hold term (1 per minute).
    pub ticks_per_minute: u64,
}

/// Why war settings are not usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RulesFault {
    ZeroPoleStrength,
    ZeroTicksPerMinute,
}

impl WarRules {
    pub fn check(&self) -> Result<(), RulesFault> {
        if self.pole_strength == 0 {
            return Err(RulesFault::ZeroPoleStrength);
        }
        if self.ticks_per_minute == 0 {
            return Err(RulesFault::ZeroTicksPerMinute);
        }
        Ok(())
    }
}

/// The war map roles that belong to Class C.
pub const fn is_war_map_role(role: ZoneRole) -> bool {
    matches!(role, ZoneRole::GuildWarMap | ZoneRole::WeeklyServerWarMap)
}

// ---------------------------------------------------------------------------------------------------------------
// The weekly war

/// A guild's side in the war.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Defender,
    Attacker,
}

/// A solo player signed on for one guild for the window (COMBAT_AND_PVP §10 "Who may enter").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoloRole {
    pub player: PlayerId,
    pub guild: GuildId,
}

/// One guild's tally for the week. Scores are integers in the caller's own units.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuildScore {
    pub guild: GuildId,
    pub tons: u64,
    pub restored: u64,
    /// Ticks this guild held the Charter Pole while the war ran and was not paused.
    pub hold_ticks: u64,
    /// Statue Break: damage to the Week Figure.
    pub figure_damage: u64,
}

impl GuildScore {
    const fn zero(guild: GuildId) -> GuildScore {
        GuildScore { guild, tons: 0, restored: 0, hold_ticks: 0, figure_damage: 0 }
    }
}

/// A pause of hold time inside the window (the Day of the Broken Light, a holiday ceasefire; §10 "Window").
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pause {
    pub from: u64,
    /// None while the pause is still on.
    pub until: Option<u64>,
}

/// How the winner was picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinBy {
    /// Highest score (or, on Statue Break, most figure damage).
    HighestScore,
    /// The leaders tied, and last week's holder is one of them, so it keeps the charter.
    TieHolderKeeps,
    /// The leaders tied and last week's holder is not one of them, so the pole holder at the end wins.
    TiePoleHolder,
    /// The leaders tied, and neither last week's holder nor the pole holder is one of them: the lowest id wins.
    TieLowestId,
    /// No guild scored: last week's holder keeps the charter.
    NoScore,
}

/// The settled result of a week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settlement {
    pub winner: Option<GuildId>,
    pub by: WinBy,
}

/// Why a war action was refused. A refusal changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarDenial {
    Rules(RulesFault),
    /// The zone is not a Class C war map.
    NotAWarMap(ZoneId),
    UnknownZone(ZoneId),
    /// A guild is not registered in the unified guild system.
    UnknownGuild(GuildId),
    /// Time went backwards.
    TimeWentBackwards { now: u64, last: u64 },
    /// The action is not allowed in this phase.
    WrongPhase { phase: Phase },
    AlreadyRegistered(GuildId),
    NotRegistered(GuildId),
    /// The holder defends; it does not attack.
    HolderDefends(GuildId),
    /// A guild allied to the defender cannot attack it.
    AlliedToDefender(GuildId),
    /// The player is already signed on for a guild this window.
    SoloAlreadySigned(PlayerId),
    /// The war is paused (ceasefire).
    Paused,
    AlreadyPaused,
    NotPaused,
    /// The striker fights for no side, holds the pole, or is allied to the guild that holds it.
    MayNotStrikePole,
    /// Only the guild holding the pole, or an ally of it, may mend the pole.
    MayNotMendPole,
    ZeroAmount,
    /// Statue Break is the only map with a Week Figure.
    NotStatueBreak,
    /// The window is over.
    WarOver,
    /// The window is not over yet.
    NotEnded,
    AlreadySettled,
    Diplomacy(DiplomacyDenial),
}

/// What a strike on the Charter Pole did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoleHit {
    Damaged { left: u64 },
    /// The pole broke and flipped to by.
    Captured { by: GuildId, from: Option<GuildId> },
}

/// What a week's war is declared with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarDeclaration {
    pub zone: ZoneId,
    pub week_index: u64,
    pub schedule: WeekSchedule,
    pub rules: WarRules,
    /// Last week's holder, which defends this week.
    pub holder_last_week: Option<GuildId>,
}

/// One weekly war on one dedicated war map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeeklyWar {
    pub week_index: u64,
    pub map: WarMap,
    pub zone: ZoneId,
    pub schedule: WeekSchedule,
    pub rules: WarRules,
    /// Last week's holder: this week's defender.
    holder_last_week: Option<GuildId>,
    attackers: Vec<GuildId>,
    solos: Vec<SoloRole>,
    /// The guild holding the Charter Pole now.
    pole_holder: Option<GuildId>,
    pole_left: u64,
    scores: Vec<GuildScore>,
    pauses: Vec<Pause>,
    last_tick: u64,
    started: bool,
    settlement: Option<Settlement>,
}

impl WeeklyWar {
    /// Declares the week's war on a Class C war map, at tick now, before registration closes. Last week's holder
    /// defends, and the pole starts in its hands at full strength.
    pub fn declare(
        book: &ZoneBook,
        registry: &GuildRegistry,
        decl: WarDeclaration,
        now: u64,
    ) -> Result<WeeklyWar, WarDenial> {
        let WarDeclaration { zone, week_index, schedule, rules, holder_last_week } = decl;
        rules.check().map_err(WarDenial::Rules)?;
        let def = book.get(zone).ok_or(WarDenial::UnknownZone(zone))?;
        if def.class() != InstanceKind::WarZone || !is_war_map_role(def.role) {
            return Err(WarDenial::NotAWarMap(zone));
        }
        if let Some(h) = holder_last_week {
            if !registry.contains(h) {
                return Err(WarDenial::UnknownGuild(h));
            }
        }
        let phase = schedule.phase_at(now);
        if !matches!(phase, Phase::BeforeAnnouncement | Phase::Announcement | Phase::Registration) {
            return Err(WarDenial::WrongPhase { phase });
        }
        Ok(WeeklyWar {
            week_index,
            map: WarMap::for_week(week_index),
            zone,
            schedule,
            rules,
            holder_last_week,
            attackers: Vec::new(),
            solos: Vec::new(),
            pole_holder: holder_last_week,
            pole_left: rules.pole_strength,
            scores: holder_last_week.map(|g| vec![GuildScore::zero(g)]).unwrap_or_default(),
            pauses: Vec::new(),
            last_tick: now,
            started: false,
            settlement: None,
        })
    }

    pub fn phase(&self, now: u64) -> Phase {
        self.schedule.phase_at(now)
    }

    /// This week's defender: last week's holder.
    pub const fn defender(&self) -> Option<GuildId> {
        self.holder_last_week
    }

    pub fn attackers(&self) -> &[GuildId] {
        &self.attackers
    }

    pub const fn pole_holder(&self) -> Option<GuildId> {
        self.pole_holder
    }

    /// Strength left in the Charter Pole.
    pub const fn pole_left(&self) -> u64 {
        self.pole_left
    }

    pub fn pauses(&self) -> &[Pause] {
        &self.pauses
    }

    pub const fn settlement(&self) -> Option<Settlement> {
        self.settlement
    }

    /// True once the declared window is over.
    pub fn ended(&self, now: u64) -> bool {
        now >= self.schedule.war_ends_at
    }

    pub fn score_of(&self, guild: GuildId) -> GuildScore {
        self.scores.iter().find(|s| s.guild == guild).copied().unwrap_or(GuildScore::zero(guild))
    }

    /// Every guild with a tally, lowest id first.
    pub fn scores(&self) -> Vec<GuildScore> {
        let mut v = self.scores.clone();
        v.sort_by_key(|s| s.guild);
        v
    }

    /// True while hold time is paused.
    pub fn paused(&self) -> bool {
        self.pauses.iter().any(|p| p.until.is_none())
    }

    /// Brings the war up to tick now: locks the fighting guilds' diplomacy when the war starts, and credits the
    /// pole holder's hold time over the active, unpaused stretch since the last tick.
    pub fn advance(&mut self, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        if now < self.last_tick {
            return Err(WarDenial::TimeWentBackwards { now, last: self.last_tick });
        }
        let s = self.schedule;
        if !self.started && now >= s.war_starts_at {
            let fighters = self.fighting_guilds(dip);
            let mut trial = dip.clone();
            for &g in &fighters {
                trial.lock_for_war(g, s.war_starts_at, s.war_ends_at).map_err(WarDenial::Diplomacy)?;
            }
            *dip = trial;
            self.started = true;
        }
        let from = self.last_tick.max(s.war_starts_at);
        let to = now.min(s.war_ends_at);
        if let Some(holder) = self.pole_holder {
            if to > from {
                let held = self.unpaused_ticks(from, to);
                let e = self.score_mut(holder);
                e.hold_ticks = e.hold_ticks.saturating_add(held);
            }
        }
        if self.paused() && now >= s.war_ends_at {
            for p in &mut self.pauses {
                if p.until.is_none() {
                    p.until = Some(s.war_ends_at.max(p.from));
                }
            }
        }
        self.last_tick = now;
        Ok(())
    }

    /// Ticks in [from, to) that are not paused.
    fn unpaused_ticks(&self, from: u64, to: u64) -> u64 {
        let mut cuts: Vec<(u64, u64)> = Vec::new();
        for p in &self.pauses {
            let a = p.from.max(from);
            let b = p.until.unwrap_or(u64::MAX).min(to);
            if b > a {
                cuts.push((a, b));
            }
        }
        cuts.sort();
        let mut paused = 0u64;
        let mut covered_to = from;
        for (a, b) in cuts {
            let a = a.max(covered_to);
            if b > a {
                paused = paused.saturating_add(b - a);
                covered_to = b;
            }
        }
        to.saturating_sub(from).saturating_sub(paused)
    }

    /// Hold minutes of a guild: whole minutes of hold time (§10: 1 per minute).
    pub fn hold_minutes(&self, guild: GuildId) -> u64 {
        self.score_of(guild).hold_ticks / self.rules.ticks_per_minute
    }

    fn score_mut(&mut self, guild: GuildId) -> &mut GuildScore {
        if let Some(i) = self.scores.iter().position(|s| s.guild == guild) {
            return &mut self.scores[i];
        }
        self.scores.push(GuildScore::zero(guild));
        let last = self.scores.len() - 1;
        &mut self.scores[last]
    }

    /// The guilds signed into this war: the defender and the attackers, lowest id first.
    pub fn signed_guilds(&self) -> Vec<GuildId> {
        let mut v = self.attackers.clone();
        if let Some(d) = self.holder_last_week {
            v.push(d);
        }
        v.sort();
        v.dedup();
        v
    }

    /// Signed guilds plus every guild allied to one of them: the guilds that fight in this war.
    fn fighting_guilds(&self, dip: &GuildDiplomacy) -> Vec<GuildId> {
        let signed = self.signed_guilds();
        let mut v = signed.clone();
        for s in &dip.standings {
            for g in [s.from, s.to] {
                if !v.contains(&g) && signed.iter().any(|&w| dip.allied(g, w)) {
                    v.push(g);
                }
            }
        }
        v.sort();
        v
    }

    /// A registered guild's own side, or the side of a registered guild it is allied to. A guild allied to both
    /// sides has no side.
    pub fn side_of(&self, guild: GuildId, dip: &GuildDiplomacy) -> Option<Side> {
        if self.holder_last_week == Some(guild) {
            return Some(Side::Defender);
        }
        if self.attackers.contains(&guild) {
            return Some(Side::Attacker);
        }
        let with_def = self.holder_last_week.is_some_and(|d| dip.allied(guild, d));
        let with_att = self.attackers.iter().any(|&a| dip.allied(guild, a));
        match (with_def, with_att) {
            (true, false) => Some(Side::Defender),
            (false, true) => Some(Side::Attacker),
            _ => None,
        }
    }

    /// A guild registers to attack, during registration.
    pub fn register_attacker(
        &mut self,
        registry: &GuildRegistry,
        guild: GuildId,
        dip: &mut GuildDiplomacy,
        now: u64,
    ) -> Result<(), WarDenial> {
        self.advance(dip, now)?;
        let phase = self.phase(now);
        if phase != Phase::Registration {
            return Err(WarDenial::WrongPhase { phase });
        }
        if !registry.contains(guild) {
            return Err(WarDenial::UnknownGuild(guild));
        }
        if self.holder_last_week == Some(guild) {
            return Err(WarDenial::HolderDefends(guild));
        }
        if self.attackers.contains(&guild) {
            return Err(WarDenial::AlreadyRegistered(guild));
        }
        if self.holder_last_week.is_some_and(|d| dip.allied(guild, d)) {
            return Err(WarDenial::AlliedToDefender(guild));
        }
        self.attackers.push(guild);
        self.attackers.sort();
        self.score_mut(guild);
        Ok(())
    }

    /// A solo player signs on for one signed guild, during registration.
    pub fn sign_solo(&mut self, player: PlayerId, guild: GuildId, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        self.advance(dip, now)?;
        let phase = self.phase(now);
        if phase != Phase::Registration {
            return Err(WarDenial::WrongPhase { phase });
        }
        if !self.signed_guilds().contains(&guild) {
            return Err(WarDenial::NotRegistered(guild));
        }
        if self.solos.iter().any(|s| s.player == player) {
            return Err(WarDenial::SoloAlreadySigned(player));
        }
        self.solos.push(SoloRole { player, guild });
        Ok(())
    }

    /// The guild a solo player signed on for.
    pub fn solo_guild(&self, player: PlayerId) -> Option<GuildId> {
        self.solos.iter().find(|s| s.player == player).map(|s| s.guild)
    }

    /// Opens this war's Class C zone through ZONE-INSTANCE-CONTRACT-1, signing in the defender and attackers.
    pub fn open_zone(&self, world: &mut World, book: &ZoneBook) -> Result<Location, crate::zone_instance::Denial> {
        world.open_war(book, self.zone, self.signed_guilds())
    }

    /// The guild a player fights for: its own guild, or the guild a solo signed on for.
    pub fn fighting_guild(&self, guild: Option<GuildId>, player: PlayerId) -> Option<GuildId> {
        guild.or_else(|| self.solo_guild(player))
    }

    /// True when a player may enter the war zone: the war is active, and the player's guild (or the guild a solo
    /// signed on for) is signed in or allied to a signed guild.
    pub fn may_enter(
        &self,
        guild: Option<GuildId>,
        player: PlayerId,
        dip: &GuildDiplomacy,
        now: u64,
    ) -> bool {
        if self.phase(now) != Phase::ActiveWar {
            return false;
        }
        let Some(g) = self.fighting_guild(guild, player) else { return false };
        let signed = self.signed_guilds();
        signed.contains(&g) || signed.iter().any(|&s| dip.allied(g, s))
    }

    /// True when loc is this war's map.
    pub fn on_this_map(&self, loc: Location) -> bool {
        loc.zone == self.zone && loc.kind == InstanceKind::WarZone
    }

    fn active_check(&mut self, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        self.advance(dip, now)?;
        let phase = self.phase(now);
        if phase != Phase::ActiveWar {
            return Err(if now >= self.schedule.war_ends_at {
                WarDenial::WarOver
            } else {
                WarDenial::WrongPhase { phase }
            });
        }
        if self.paused() {
            return Err(WarDenial::Paused);
        }
        Ok(())
    }

    /// Starts a ceasefire or holiday pause at now: hold time stops accruing.
    pub fn pause(&mut self, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        self.advance(dip, now)?;
        let phase = self.phase(now);
        if phase != Phase::ActiveWar {
            return Err(WarDenial::WrongPhase { phase });
        }
        if self.paused() {
            return Err(WarDenial::AlreadyPaused);
        }
        self.pauses.push(Pause { from: now, until: None });
        Ok(())
    }

    /// Ends the pause at now.
    pub fn resume(&mut self, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        if now < self.last_tick {
            return Err(WarDenial::TimeWentBackwards { now, last: self.last_tick });
        }
        if !self.paused() || self.ended(now) {
            return Err(WarDenial::NotPaused);
        }
        self.advance(dip, now)?;
        if let Some(p) = self.pauses.iter_mut().find(|p| p.until.is_none()) {
            p.until = Some(now);
        }
        Ok(())
    }

    /// A participant strikes the Charter Pole for amount. When the pole breaks, the striker's guild takes it and
    /// it stands again at full strength (the Conquer Online-style defender flip).
    pub fn strike_pole(
        &mut self,
        guild: Option<GuildId>,
        player: PlayerId,
        amount: u64,
        dip: &mut GuildDiplomacy,
        now: u64,
    ) -> Result<PoleHit, WarDenial> {
        self.active_check(dip, now)?;
        if amount == 0 {
            return Err(WarDenial::ZeroAmount);
        }
        let g = self.fighting_guild(guild, player).ok_or(WarDenial::MayNotStrikePole)?;
        if self.side_of(g, dip).is_none() {
            return Err(WarDenial::MayNotStrikePole);
        }
        if self.pole_holder.is_some_and(|h| h == g || dip.allied(g, h)) {
            return Err(WarDenial::MayNotStrikePole);
        }
        if amount < self.pole_left {
            self.pole_left -= amount;
            return Ok(PoleHit::Damaged { left: self.pole_left });
        }
        let previous = self.pole_holder;
        self.pole_holder = Some(g);
        self.pole_left = self.rules.pole_strength;
        self.score_mut(g);
        Ok(PoleHit::Captured { by: g, from: previous })
    }

    /// The pole holder (or an ally of it) mends the Charter Pole, up to full strength.
    pub fn mend_pole(
        &mut self,
        guild: GuildId,
        amount: u64,
        dip: &mut GuildDiplomacy,
        now: u64,
    ) -> Result<u64, WarDenial> {
        self.active_check(dip, now)?;
        if amount == 0 {
            return Err(WarDenial::ZeroAmount);
        }
        if !self.pole_holder.is_some_and(|h| h == guild || dip.allied(guild, h)) {
            return Err(WarDenial::MayNotMendPole);
        }
        self.pole_left = self.pole_left.saturating_add(amount).min(self.rules.pole_strength);
        Ok(self.pole_left)
    }

    fn score_action(&mut self, guild: GuildId, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        self.active_check(dip, now)?;
        if !self.signed_guilds().contains(&guild) {
            return Err(WarDenial::NotRegistered(guild));
        }
        Ok(())
    }

    /// A guild delivers tons (logistics), during the active war.
    pub fn add_tons(&mut self, guild: GuildId, tons: u64, dip: &mut GuildDiplomacy, now: u64) -> Result<(), WarDenial> {
        self.score_action(guild, dip, now)?;
        let e = self.score_mut(guild);
        e.tons = e.tons.saturating_add(tons);
        Ok(())
    }

    /// A guild restores nodes, during the active war.
    pub fn add_restored(
        &mut self,
        guild: GuildId,
        restored: u64,
        dip: &mut GuildDiplomacy,
        now: u64,
    ) -> Result<(), WarDenial> {
        self.score_action(guild, dip, now)?;
        let e = self.score_mut(guild);
        e.restored = e.restored.saturating_add(restored);
        Ok(())
    }

    /// Statue Break: a guild damages the Week Figure, during the active war.
    pub fn add_figure_damage(
        &mut self,
        guild: GuildId,
        damage: u64,
        dip: &mut GuildDiplomacy,
        now: u64,
    ) -> Result<(), WarDenial> {
        if self.map != WarMap::StatueBreak {
            return Err(WarDenial::NotStatueBreak);
        }
        self.score_action(guild, dip, now)?;
        let e = self.score_mut(guild);
        e.figure_damage = e.figure_damage.saturating_add(damage);
        Ok(())
    }

    /// The §10 score: tons + restored + hold minutes, with tons doubled on Corridor Cut and restored doubled on
    /// Restore Race. There is no kill term.
    pub fn score(&self, guild: GuildId) -> u64 {
        let s = self.score_of(guild);
        let tons = if self.map == WarMap::CorridorCut { s.tons.saturating_mul(2) } else { s.tons };
        let restored = if self.map == WarMap::RestoreRace { s.restored.saturating_mul(2) } else { s.restored };
        tons.saturating_add(restored).saturating_add(self.hold_minutes(guild))
    }

    /// The value a guild is ranked by at settlement: figure damage on Statue Break, the §10 score otherwise.
    pub fn ranking_value(&self, guild: GuildId) -> u64 {
        if self.map == WarMap::StatueBreak { self.score_of(guild).figure_damage } else { self.score(guild) }
    }

    /// Settles the week once the window is over, during settlement or peacetime. When the war ends, the fighting
    /// guilds' diplomacy cooldown runs from the window's end.
    pub fn settle(&mut self, dip: &mut GuildDiplomacy, now: u64) -> Result<Settlement, WarDenial> {
        self.advance(dip, now)?;
        if self.settlement.is_some() {
            return Err(WarDenial::AlreadySettled);
        }
        if !self.ended(now) {
            return Err(WarDenial::NotEnded);
        }
        let s = self.rank();
        self.settlement = Some(s);
        Ok(s)
    }

    fn rank(&self) -> Settlement {
        let mut best = 0;
        let mut leaders: Vec<GuildId> = Vec::new();
        for g in self.signed_guilds() {
            let v = self.ranking_value(g);
            if v > best {
                best = v;
                leaders.clear();
                leaders.push(g);
            } else if v == best && v > 0 {
                leaders.push(g);
            }
        }
        if best == 0 {
            return Settlement { winner: self.holder_last_week, by: WinBy::NoScore };
        }
        if leaders.len() == 1 {
            return Settlement { winner: Some(leaders[0]), by: WinBy::HighestScore };
        }
        if let Some(h) = self.holder_last_week {
            if leaders.contains(&h) {
                return Settlement { winner: Some(h), by: WinBy::TieHolderKeeps };
            }
        }
        if let Some(p) = self.pole_holder {
            if leaders.contains(&p) {
                return Settlement { winner: Some(p), by: WinBy::TiePoleHolder };
            }
        }
        leaders.sort();
        Settlement { winner: leaders.first().copied(), by: WinBy::TieLowestId }
    }

    /// The charter holder for next week: the settled winner.
    pub fn next_holder(&self) -> Option<GuildId> {
        self.settlement.and_then(|s| s.winner)
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Combat rules inside the war (§3.3)

/// Where a fight happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FightPlace {
    pub zone: Zone,
    /// True inside a war zone whose war is active.
    pub war_active: bool,
}

/// What the rules say about one player hitting another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HarmRuling {
    /// Some(true) or Some(false) when the war rules decide; None when world PK rules (pk_rules) decide.
    pub allowed: Option<bool>,
    /// Always [`PVP_HIT_XP`].
    pub hit_xp: u32,
    /// False where PK infamy never applies: safe zones and active war zones (§3.3).
    pub pk_infamy_applies: bool,
}

/// Rules a hit between two players. Sanctuary Domes and the other safe zones never allow player damage. Inside an
/// active war zone, guild mates and allied guild members cannot harm each other and everyone else can, with no PK
/// infamy. Elsewhere world PK rules decide.
pub fn harm_ruling(
    place: FightPlace,
    attacker: Option<GuildId>,
    victim: Option<GuildId>,
    dip: &GuildDiplomacy,
) -> HarmRuling {
    if place.zone.is_safe() {
        return HarmRuling { allowed: Some(false), hit_xp: PVP_HIT_XP, pk_infamy_applies: false };
    }
    if place.zone == Zone::WarInstance && place.war_active {
        let same = attacker.is_some() && attacker == victim;
        let allies = match (attacker, victim) {
            (Some(a), Some(v)) => dip.allied(a, v),
            _ => false,
        };
        return HarmRuling { allowed: Some(!(same || allies)), hit_xp: PVP_HIT_XP, pk_infamy_applies: false };
    }
    HarmRuling { allowed: None, hit_xp: PVP_HIT_XP, pk_infamy_applies: !place.zone.is_consented() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zone_instance::{Caps, Denial, Entrant, Instance, ZoneDef};

    const WAR: ZoneId = ZoneId(4);
    const HUB: ZoneId = ZoneId(1);
    const NOWHERE: ZoneId = ZoneId(99);

    // Week: announce 10, register 20, war 30..130, settlement to 140, peacetime to 200.
    fn sched() -> WeekSchedule {
        WeekSchedule::new(10, 20, 30, 130, 140, 200).unwrap()
    }
    fn rules() -> WarRules {
        WarRules { pole_strength: 100, ticks_per_minute: 10 }
    }
    fn g(n: u64) -> GuildId {
        GuildId(n)
    }
    fn book() -> ZoneBook {
        let caps = Caps { players: 4, minions: 4 };
        ZoneBook::new(vec![
            ZoneDef { id: HUB, role: ZoneRole::SanctuaryHub, caps, idle_teardown_ticks: 0, safety: Zone::SanctuaryDome },
            ZoneDef { id: WAR, role: ZoneRole::GuildWarMap, caps, idle_teardown_ticks: 0, safety: Zone::WarInstance },
        ])
        .unwrap()
    }
    fn registry() -> GuildRegistry {
        let mut r = GuildRegistry::new();
        for (n, k) in [
            (1, GuildKind::Guild),
            (2, GuildKind::Corporation),
            (3, GuildKind::Clan),
            (4, GuildKind::Gang),
            (5, GuildKind::Guild),
            (6, GuildKind::Clan),
        ] {
            r.register(g(n), k).unwrap();
        }
        r
    }
    fn ally(d: &mut GuildDiplomacy, a: u64, b: u64) {
        let r = registry();
        d.set_relation(&r, g(a), g(b), Relation::Allied, 0).unwrap();
        d.set_relation(&r, g(b), g(a), Relation::Allied, 0).unwrap();
    }
    /// Guild 1 holds last week; guilds 2 and 3 attack.
    fn war(week: u64, holder: Option<u64>, d: &mut GuildDiplomacy) -> WeeklyWar {
        let decl = WarDeclaration {
            zone: WAR,
            week_index: week,
            schedule: sched(),
            rules: rules(),
            holder_last_week: holder.map(g),
        };
        let mut w = WeeklyWar::declare(&book(), &registry(), decl, 5).unwrap();
        for a in [2, 3] {
            if holder != Some(a) {
                w.register_attacker(&registry(), g(a), d, 20).unwrap();
            }
        }
        w
    }
    fn p(n: u64) -> PlayerId {
        PlayerId(n)
    }

    #[test]
    fn gwrs1_schedule_phases_countdowns_and_faults() {
        let s = sched();
        let want = [
            (0, Phase::BeforeAnnouncement),
            (9, Phase::BeforeAnnouncement),
            (10, Phase::Announcement),
            (19, Phase::Announcement),
            (20, Phase::Registration),
            (29, Phase::Registration),
            (30, Phase::ActiveWar),
            (129, Phase::ActiveWar),
            (130, Phase::Settlement),
            (139, Phase::Settlement),
            (140, Phase::Peacetime),
            (199, Phase::Peacetime),
            (200, Phase::Peacetime),
        ];
        for (t, ph) in want {
            assert_eq!(s.phase_at(t), ph, "tick {t}");
        }
        assert_eq!(Phase::ALL.len(), 6);
        assert_eq!(s.countdown_to_start(0), Some(30));
        assert_eq!(s.countdown_to_start(29), Some(1));
        assert_eq!(s.countdown_to_start(30), None);
        assert_eq!(s.countdown_to_end(29), None);
        assert_eq!(s.countdown_to_end(30), Some(100));
        assert_eq!(s.countdown_to_end(129), Some(1));
        assert_eq!(s.countdown_to_end(130), None);
        assert_eq!(s.window_ticks(), 100);
        assert_eq!(WeekSchedule::new(10, 10, 30, 130, 140, 200), Err(ScheduleFault::OutOfOrder));
        assert_eq!(WeekSchedule::new(10, 20, 30, 25, 140, 200), Err(ScheduleFault::OutOfOrder));
        assert_eq!(WeekSchedule::new(10, 20, 30, 130, 140, 140), Err(ScheduleFault::OutOfOrder));
    }

    #[test]
    fn gwrs1_prime_time_window_is_48_hours_and_ballot_shifts_two() {
        let week = 7 * 24 * 60 * 60;
        assert_eq!(WAR_WINDOW_SECS, 172_800);
        let pt = PrimeTime::new(5 * 24 * 60 * 60, week).unwrap();
        assert_eq!(pt.window(0), (432_000, 604_800));
        assert_eq!(pt.window(2), (432_000 + 2 * week, 604_800 + 2 * week));
        assert_eq!(pt.window(2).1 - pt.window(2).0, WAR_WINDOW_SECS);
        assert_eq!(PrimeTime::new(0, 0), Err(PrimeTimeFault::ZeroWeek));
        assert_eq!(PrimeTime::new(week - WAR_WINDOW_SECS + 1, week), Err(PrimeTimeFault::WindowPastWeek));
        assert!(PrimeTime::new(week - WAR_WINDOW_SECS, week).is_ok());
        assert_eq!(PrimeTime::new(u64::MAX, u64::MAX), Err(PrimeTimeFault::WindowPastWeek));
        let w = (100_000, 100_000 + WAR_WINDOW_SECS);
        let wk = (0, week);
        assert_eq!(shift_window(w, 7_200, true, wk), Ok((107_200, 107_200 + WAR_WINDOW_SECS)));
        assert_eq!(shift_window(w, 7_200, false, wk), Ok((92_800, 92_800 + WAR_WINDOW_SECS)));
        assert_eq!(shift_window(w, 7_201, true, wk), Err(WindowShiftDenial::OverTwoHours));
        assert_eq!(shift_window(pt.window(0), 1, true, wk), Err(WindowShiftDenial::OutsideWeek));
        assert_eq!(shift_window((0, WAR_WINDOW_SECS), 1, false, wk), Err(WindowShiftDenial::OutsideWeek));
    }

    #[test]
    fn gwrs1_unified_guild_registry_labels_carry_no_bonus() {
        let mut r = registry();
        assert_eq!(r.guilds().len(), 6);
        assert_eq!(r.kind_of(g(2)), Some(GuildKind::Corporation));
        assert_eq!(r.kind_of(g(4)), Some(GuildKind::Gang));
        assert_eq!(r.kind_of(g(9)), None);
        assert_eq!(r.register(g(3), GuildKind::Guild), Err(g(3)));
        assert_eq!(r.kind_of(g(3)), Some(GuildKind::Clan), "a refused register changes nothing");
        for k in GuildKind::ALL {
            assert_eq!(k.stat_bonus(), 0);
        }
        r.register(g(0), GuildKind::Gang).unwrap();
        assert_eq!(r.guilds()[0].id, g(0), "lowest id first");
    }

    #[test]
    fn gwrs1_diplomacy_changes_apply_at_once_and_alliances_need_both_sides() {
        let r = registry();
        let mut d = GuildDiplomacy::new(50);
        assert_eq!(d.cooldown_ticks(), 50);
        assert_eq!(Relation::ALL.len(), 4);
        for rel in [Relation::Hostile, Relation::War, Relation::Allied, Relation::Neutral] {
            d.set_relation(&r, g(1), g(2), rel, 1).unwrap();
            assert_eq!(d.relation(g(1), g(2)), rel);
        }
        d.set_relation(&r, g(1), g(2), Relation::Allied, 3).unwrap();
        assert_eq!(d.changed_at(g(1), g(2)), Some(3));
        assert!(!d.allied(g(1), g(2)), "one side alone is not an alliance");
        assert!(d.zone_view() == Diplomacy::new(vec![]));
        d.set_relation(&r, g(2), g(1), Relation::Allied, 4).unwrap();
        assert!(d.allied(g(1), g(2)) && d.allied(g(2), g(1)));
        assert!(!d.allied(g(1), g(1)));
        assert!(d.zone_view().allies(g(1), g(2)));
        assert_eq!(d.relation(g(2), g(1)), Relation::Allied);
        assert_eq!(d.relation(g(1), g(3)), Relation::Neutral);
        assert_eq!(d.relation(g(1), g(1)), Relation::Neutral);
        assert_eq!(d.changed_at(g(1), g(3)), None);
    }

    #[test]
    fn gwrs1_diplomacy_denials_change_nothing() {
        let r = registry();
        let mut d = GuildDiplomacy::new(5);
        assert_eq!(d.set_relation(&r, g(1), g(1), Relation::War, 0), Err(DiplomacyDenial::SameGuild(g(1))));
        assert_eq!(d.set_relation(&r, g(1), g(9), Relation::War, 0), Err(DiplomacyDenial::UnknownGuild(g(9))));
        assert_eq!(d.set_relation(&r, g(9), g(1), Relation::War, 0), Err(DiplomacyDenial::UnknownGuild(g(9))));
        assert_eq!(d.set_relation(&r, g(1), g(2), Relation::Neutral, 0), Err(DiplomacyDenial::NoChange));
        d.set_relation(&r, g(1), g(2), Relation::Hostile, 10).unwrap();
        assert_eq!(d.set_relation(&r, g(1), g(2), Relation::Hostile, 11), Err(DiplomacyDenial::NoChange));
        assert_eq!(
            d.set_relation(&r, g(1), g(2), Relation::War, 9),
            Err(DiplomacyDenial::TimeWentBackwards { now: 9, last: 10 })
        );
        assert_eq!(d.relation(g(1), g(2)), Relation::Hostile);
    }

    #[test]
    fn gwrs1_no_mid_war_flip_and_post_war_cooldown() {
        let r = registry();
        let mut d = GuildDiplomacy::new(20);
        d.lock_for_war(g(1), 30, 130).unwrap();
        assert_eq!(d.lock_at(g(1), 29), None, "a lock holds from the tick it was placed");
        assert_eq!(d.lock_at(g(1), 30), Some(DiplomacyDenial::ActiveWar { guild: g(1), war_ends_at: 130 }));
        assert_eq!(
            d.set_relation(&r, g(1), g(2), Relation::Allied, 60),
            Err(DiplomacyDenial::ActiveWar { guild: g(1), war_ends_at: 130 })
        );
        assert_eq!(
            d.set_relation(&r, g(1), g(2), Relation::Allied, 149),
            Err(DiplomacyDenial::WarCooldown { guild: g(1), until: 150 })
        );
        d.set_relation(&r, g(2), g(1), Relation::Allied, 60).unwrap();
        assert_eq!(d.relation(g(1), g(2)), Relation::Neutral, "the refused change did nothing");
        assert_eq!(d.lock_for_war(g(1), 140, 300), Err(DiplomacyDenial::AlreadyInWar { guild: g(1) }));
        d.set_relation(&r, g(1), g(2), Relation::Allied, 150).unwrap();
        assert_eq!(d.lock_at(g(1), 150), None);
        d.lock_for_war(g(1), 150, 300).unwrap();
        d.war_ended_early(&[g(1)], 200);
        assert_eq!(d.lock_at(g(1), 219), Some(DiplomacyDenial::WarCooldown { guild: g(1), until: 220 }));
        assert_eq!(d.lock_at(g(1), 220), None);
        d.war_ended_early(&[g(1)], 250);
        assert_eq!(d.lock_at(g(1), 210), Some(DiplomacyDenial::WarCooldown { guild: g(1), until: 220 }));
    }

    #[test]
    fn gwrs1_declare_checks_zone_rules_holder_and_phase() {
        let decl = |zone, rules, holder| WarDeclaration {
            zone,
            week_index: 0,
            schedule: sched(),
            rules,
            holder_last_week: holder,
        };
        let (b, r) = (book(), registry());
        assert_eq!(
            WeeklyWar::declare(&b, &r, decl(NOWHERE, rules(), None), 5).unwrap_err(),
            WarDenial::UnknownZone(NOWHERE)
        );
        assert_eq!(WeeklyWar::declare(&b, &r, decl(HUB, rules(), None), 5).unwrap_err(), WarDenial::NotAWarMap(HUB));
        assert_eq!(
            WeeklyWar::declare(&b, &r, decl(WAR, WarRules { pole_strength: 0, ticks_per_minute: 10 }, None), 5)
                .unwrap_err(),
            WarDenial::Rules(RulesFault::ZeroPoleStrength)
        );
        assert_eq!(
            WeeklyWar::declare(&b, &r, decl(WAR, WarRules { pole_strength: 5, ticks_per_minute: 0 }, None), 5)
                .unwrap_err(),
            WarDenial::Rules(RulesFault::ZeroTicksPerMinute)
        );
        assert_eq!(
            WeeklyWar::declare(&b, &r, decl(WAR, rules(), Some(g(9))), 5).unwrap_err(),
            WarDenial::UnknownGuild(g(9))
        );
        assert_eq!(
            WeeklyWar::declare(&b, &r, decl(WAR, rules(), None), 30).unwrap_err(),
            WarDenial::WrongPhase { phase: Phase::ActiveWar }
        );
        let w = WeeklyWar::declare(&b, &r, decl(WAR, rules(), Some(g(1))), 25).unwrap();
        assert_eq!(w.defender(), Some(g(1)));
        assert_eq!(w.pole_holder(), Some(g(1)));
        assert_eq!(w.pole_left(), 100);
        assert_eq!(w.signed_guilds(), vec![g(1)]);
        assert!(is_war_map_role(ZoneRole::GuildWarMap) && is_war_map_role(ZoneRole::WeeklyServerWarMap));
        assert!(!is_war_map_role(ZoneRole::Dungeon));
    }

    #[test]
    fn gwrs1_registration_roles_and_denials() {
        let mut d = GuildDiplomacy::new(5);
        ally(&mut d, 1, 4);
        let r = registry();
        let decl = WarDeclaration {
            zone: WAR,
            week_index: 0,
            schedule: sched(),
            rules: rules(),
            holder_last_week: Some(g(1)),
        };
        let mut w = WeeklyWar::declare(&book(), &r, decl, 5).unwrap();
        assert_eq!(
            w.register_attacker(&r, g(2), &mut d, 19),
            Err(WarDenial::WrongPhase { phase: Phase::Announcement })
        );
        assert_eq!(w.register_attacker(&r, g(9), &mut d, 20), Err(WarDenial::UnknownGuild(g(9))));
        assert_eq!(w.register_attacker(&r, g(1), &mut d, 20), Err(WarDenial::HolderDefends(g(1))));
        assert_eq!(w.register_attacker(&r, g(4), &mut d, 20), Err(WarDenial::AlliedToDefender(g(4))));
        w.register_attacker(&r, g(3), &mut d, 21).unwrap();
        w.register_attacker(&r, g(2), &mut d, 22).unwrap();
        assert_eq!(w.register_attacker(&r, g(2), &mut d, 23), Err(WarDenial::AlreadyRegistered(g(2))));
        assert_eq!(
            w.register_attacker(&r, g(5), &mut d, 30),
            Err(WarDenial::WrongPhase { phase: Phase::ActiveWar })
        );
        assert_eq!(w.attackers(), &[g(2), g(3)], "lowest id first");
        assert_eq!(w.signed_guilds(), vec![g(1), g(2), g(3)]);
        assert_eq!(w.side_of(g(1), &d), Some(Side::Defender));
        assert_eq!(w.side_of(g(4), &d), Some(Side::Defender), "an ally of the defender defends");
        assert_eq!(w.side_of(g(2), &d), Some(Side::Attacker));
        assert_eq!(w.side_of(g(5), &d), None);
        let mut d2 = d.clone();
        ally(&mut d2, 3, 5);
        assert_eq!(w.side_of(g(5), &d2), Some(Side::Attacker), "an ally of an attacker attacks");
        ally(&mut d2, 4, 2);
        let mut d = d2;
        assert_eq!(w.side_of(g(4), &d), None, "allied to both sides: no side");
        assert!(
            matches!(d.lock_at(g(3), 31), Some(DiplomacyDenial::ActiveWar { .. })),
            "the refused registration at 30 still brought the war to its start"
        );
        assert_eq!(w.register_attacker(&r, g(2), &mut d, 12), Err(WarDenial::TimeWentBackwards { now: 12, last: 30 }));
    }

    #[test]
    fn gwrs1_solo_sign_on_and_war_zone_entry() {
        let mut d = GuildDiplomacy::new(5);
        ally(&mut d, 3, 5);
        let mut w = war(0, Some(1), &mut d);
        let r = registry();
        assert_eq!(w.sign_solo(p(50), g(6), &mut d, 21), Err(WarDenial::NotRegistered(g(6))));
        w.sign_solo(p(50), g(2), &mut d, 21).unwrap();
        assert_eq!(w.sign_solo(p(50), g(3), &mut d, 22), Err(WarDenial::SoloAlreadySigned(p(50))));
        w.sign_solo(p(51), g(1), &mut d, 23).unwrap();
        assert_eq!(w.sign_solo(p(52), g(1), &mut d, 31), Err(WarDenial::WrongPhase { phase: Phase::ActiveWar }));
        assert_eq!(w.solo_guild(p(50)), Some(g(2)));
        assert_eq!(w.solo_guild(p(52)), None);
        assert!(!w.may_enter(Some(g(2)), p(1), &d, 29), "not before the war");
        assert!(w.may_enter(Some(g(1)), p(1), &d, 30));
        assert!(w.may_enter(Some(g(2)), p(2), &d, 100));
        assert!(w.may_enter(Some(g(5)), p(5), &d, 100), "ally of attacker 3");
        assert!(!w.may_enter(Some(g(6)), p(6), &d, 100));
        assert!(!w.may_enter(None, p(60), &d, 100), "a solo who never signed on");
        assert!(w.may_enter(None, p(50), &d, 100), "a signed-on solo enters for its guild");
        assert!(!w.may_enter(Some(g(2)), p(2), &d, 130), "not after the window");
        let _ = r;
        let mut world = World::new();
        let loc = w.open_zone(&mut world, &book()).unwrap();
        assert!(w.on_this_map(loc));
        assert!(!w.on_this_map(Location { zone: HUB, ..loc }));
        let inst: &Instance = world.instances().iter().find(|i| i.location() == loc).unwrap();
        assert_eq!(inst.war_guilds, vec![g(1), g(2), g(3)]);
        let view = d.zone_view();
        let ally5 = Entrant { player: p(5), party: None, guild: Some(g(5)), minions: 0 };
        assert!(World::signed_into_war(inst, ally5.guild, &view));
        assert!(!World::signed_into_war(inst, Some(g(6)), &view));
        let hub_open = world.open_war(&book(), HUB, vec![g(1)]);
        assert!(matches!(hub_open, Err(Denial::KindMismatch { .. })));
    }

    #[test]
    fn gwrs1_pole_damage_capture_flip_and_mend() {
        let mut d = GuildDiplomacy::new(5);
        ally(&mut d, 1, 4);
        let mut w = war(0, Some(1), &mut d);
        let r = registry();
        w.register_attacker(&r, g(6), &mut d, 22).ok();
        assert_eq!(w.strike_pole(Some(g(2)), p(2), 10, &mut d, 29), Err(WarDenial::WrongPhase { phase: Phase::Registration }));
        assert_eq!(w.strike_pole(Some(g(2)), p(2), 0, &mut d, 30), Err(WarDenial::ZeroAmount));
        assert_eq!(w.strike_pole(Some(g(1)), p(1), 10, &mut d, 30), Err(WarDenial::MayNotStrikePole), "holder");
        assert_eq!(w.strike_pole(Some(g(4)), p(4), 10, &mut d, 30), Err(WarDenial::MayNotStrikePole), "holder's ally");
        assert_eq!(w.strike_pole(Some(g(5)), p(5), 10, &mut d, 30), Err(WarDenial::MayNotStrikePole), "no side");
        assert_eq!(w.strike_pole(None, p(70), 10, &mut d, 30), Err(WarDenial::MayNotStrikePole), "no guild");
        assert_eq!(w.pole_left(), 100);
        assert_eq!(w.strike_pole(Some(g(2)), p(2), 60, &mut d, 31), Ok(PoleHit::Damaged { left: 40 }));
        assert_eq!(w.mend_pole(g(2), 10, &mut d, 32), Err(WarDenial::MayNotMendPole));
        assert_eq!(w.mend_pole(g(1), 0, &mut d, 32), Err(WarDenial::ZeroAmount));
        assert_eq!(w.mend_pole(g(4), 30, &mut d, 32), Ok(70), "the holder's ally mends");
        assert_eq!(w.mend_pole(g(1), 1_000, &mut d, 33), Ok(100), "mend caps at full strength");
        assert_eq!(w.strike_pole(Some(g(3)), p(3), 99, &mut d, 34), Ok(PoleHit::Damaged { left: 1 }));
        assert_eq!(
            w.strike_pole(Some(g(3)), p(3), 1, &mut d, 35),
            Ok(PoleHit::Captured { by: g(3), from: Some(g(1)) })
        );
        assert_eq!(w.pole_holder(), Some(g(3)));
        assert_eq!(w.pole_left(), 100, "the pole stands again at full strength");
        assert_eq!(w.strike_pole(Some(g(3)), p(3), 5, &mut d, 36), Err(WarDenial::MayNotStrikePole));
        assert_eq!(w.strike_pole(Some(g(2)), p(2), 5, &mut d, 36), Ok(PoleHit::Damaged { left: 95 }));
        assert_eq!(
            w.strike_pole(Some(g(1)), p(1), 95, &mut d, 37),
            Ok(PoleHit::Captured { by: g(1), from: Some(g(3)) }),
            "the old defender can take the pole back"
        );
        assert_eq!(w.defender(), Some(g(1)), "roles for the week stay as registered");
    }

    #[test]
    fn gwrs1_solo_strikes_for_its_guild_and_unheld_pole_can_be_taken() {
        let mut d = GuildDiplomacy::new(5);
        let mut w = war(0, None, &mut d);
        w.sign_solo(p(50), g(2), &mut d, 21).unwrap();
        assert_eq!(w.pole_holder(), None);
        assert_eq!(w.strike_pole(None, p(50), 100, &mut d, 40), Ok(PoleHit::Captured { by: g(2), from: None }));
        assert_eq!(w.pole_holder(), Some(g(2)));
        assert_eq!(w.strike_pole(None, p(50), 1, &mut d, 41), Err(WarDenial::MayNotStrikePole));
    }

    #[test]
    fn gwrs1_hold_time_accrues_to_pole_holder_and_pauses_on_ceasefire() {
        let mut d = GuildDiplomacy::new(5);
        let mut w = war(0, Some(1), &mut d);
        w.advance(&mut d, 50).unwrap();
        assert_eq!(w.score_of(g(1)).hold_ticks, 20);
        assert_eq!(w.pause(&mut d, 50), Ok(()));
        assert_eq!(w.pause(&mut d, 51), Err(WarDenial::AlreadyPaused));
        assert!(w.paused());
        assert_eq!(w.strike_pole(Some(g(2)), p(2), 5, &mut d, 55), Err(WarDenial::Paused));
        assert_eq!(w.add_tons(g(2), 1, &mut d, 55), Err(WarDenial::Paused));
        assert_eq!(w.resume(&mut d, 60), Ok(()));
        assert!(!w.paused());
        assert_eq!(w.resume(&mut d, 61), Err(WarDenial::NotPaused));
        assert_eq!(w.score_of(g(1)).hold_ticks, 20, "paused ticks do not count");
        w.strike_pole(Some(g(2)), p(2), 100, &mut d, 70).unwrap();
        w.advance(&mut d, 95).unwrap();
        assert_eq!(w.score_of(g(1)).hold_ticks, 30, "10 more ticks before the flip at 70");
        assert_eq!(w.score_of(g(2)).hold_ticks, 25);
        assert_eq!(w.hold_minutes(g(1)), 3);
        assert_eq!(w.hold_minutes(g(2)), 2);
        assert_eq!(w.pauses(), &[Pause { from: 50, until: Some(60) }]);
        assert_eq!(w.pause(&mut d, 20), Err(WarDenial::TimeWentBackwards { now: 20, last: 95 }));
        assert_eq!(w.advance(&mut d, 90), Err(WarDenial::TimeWentBackwards { now: 90, last: 95 }));
        assert_eq!(w.pause(&mut d, 130), Err(WarDenial::WrongPhase { phase: Phase::Settlement }));
    }

    #[test]
    fn gwrs1_pause_open_at_window_end_closes_and_resume_after_end_is_refused() {
        let mut d = GuildDiplomacy::new(5);
        let mut w = war(0, Some(1), &mut d);
        w.pause(&mut d, 120).unwrap();
        w.advance(&mut d, 135).unwrap();
        assert_eq!(w.pauses(), &[Pause { from: 120, until: Some(130) }]);
        assert!(!w.paused());
        assert_eq!(w.score_of(g(1)).hold_ticks, 90);
        assert_eq!(w.resume(&mut d, 136), Err(WarDenial::NotPaused));
        assert!(w.ended(130) && !w.ended(129));
    }

    #[test]
    fn gwrs1_score_terms_map_weights_and_no_kill_term() {
        for (week, map) in [
            (0, WarMap::PoleHold),
            (1, WarMap::CorridorCut),
            (2, WarMap::RestoreRace),
            (3, WarMap::StatueBreak),
            (4, WarMap::TwinGate),
            (5, WarMap::PoleHold),
        ] {
            assert_eq!(WarMap::for_week(week), map);
        }
        assert_eq!(WarMap::ROTATION.len(), 5);
        for (week, tons, restored) in [(0, 3, 4), (1, 6, 4), (2, 3, 8), (4, 3, 4)] {
            let mut d = GuildDiplomacy::new(5);
            let mut w = war(week, Some(1), &mut d);
            assert_eq!(w.map, WarMap::for_week(week));
            assert_eq!(w.add_tons(g(5), 1, &mut d, 40), Err(WarDenial::NotRegistered(g(5))));
            w.add_tons(g(2), 3, &mut d, 40).unwrap();
            w.add_restored(g(2), 4, &mut d, 41).unwrap();
            w.add_tons(g(2), u64::MAX, &mut d, 42).unwrap();
            assert_eq!(w.score_of(g(2)).tons, u64::MAX, "saturating");
            let mut d2 = GuildDiplomacy::new(5);
            let mut w2 = war(week, Some(1), &mut d2);
            w2.add_tons(g(2), 3, &mut d2, 40).unwrap();
            w2.add_restored(g(2), 4, &mut d2, 41).unwrap();
            assert_eq!(w2.score(g(2)), tons + restored, "week {week}");
            if week == 3 {
                w2.add_figure_damage(g(2), 7, &mut d2, 42).unwrap();
                assert_eq!(w2.ranking_value(g(2)), 7);
            } else {
                assert_eq!(w2.add_figure_damage(g(2), 7, &mut d2, 42), Err(WarDenial::NotStatueBreak));
                assert_eq!(w2.ranking_value(g(2)), tons + restored);
            }
        }
        let mut d = GuildDiplomacy::new(5);
        let mut w = war(0, Some(1), &mut d);
        w.advance(&mut d, 130).unwrap();
        assert_eq!(w.add_tons(g(2), 1, &mut d, 130), Err(WarDenial::WarOver));
        assert_eq!(w.strike_pole(Some(g(2)), p(2), 1, &mut d, 131), Err(WarDenial::WarOver));
        assert_eq!(w.score(g(1)), 10, "holder held all 100 ticks = 10 minutes");
    }

    #[test]
    fn gwrs1_settlement_highest_score_and_denials() {
        let mut d = GuildDiplomacy::new(20);
        let mut w = war(0, Some(1), &mut d);
        w.add_tons(g(2), 50, &mut d, 40).unwrap();
        assert_eq!(w.settle(&mut d, 129), Err(WarDenial::NotEnded));
        let s = w.settle(&mut d, 130).unwrap();
        assert_eq!(s, Settlement { winner: Some(g(2)), by: WinBy::HighestScore });
        assert_eq!(w.next_holder(), Some(g(2)));
        assert_eq!(w.settlement(), Some(s));
        assert_eq!(w.settle(&mut d, 141), Err(WarDenial::AlreadySettled));
        assert_eq!(w.scores().iter().map(|s| s.guild).collect::<Vec<_>>(), vec![g(1), g(2), g(3)]);
    }

    #[test]
    fn gwrs1_settlement_ties_and_no_score() {
        // Holder tied with an attacker: holder keeps.
        let mut d = GuildDiplomacy::new(20);
        let mut w = war(0, Some(1), &mut d);
        w.add_tons(g(2), 10, &mut d, 40).unwrap();
        w.advance(&mut d, 130).unwrap();
        assert_eq!(w.score(g(1)), 10);
        assert_eq!(w.settle(&mut d, 131).unwrap(), Settlement { winner: Some(g(1)), by: WinBy::TieHolderKeeps });

        // Two attackers tie, one holds the pole at the end: the pole holder wins.
        let mut d = GuildDiplomacy::new(20);
        let mut w = war(0, Some(1), &mut d);
        w.add_tons(g(2), 30, &mut d, 40).unwrap();
        w.add_tons(g(3), 30, &mut d, 40).unwrap();
        w.strike_pole(Some(g(3)), p(3), 100, &mut d, 125).unwrap();
        assert_eq!(w.settle(&mut d, 130).unwrap(), Settlement { winner: Some(g(3)), by: WinBy::TiePoleHolder });

        // Two attackers tie, holder keeps the pole but scores less: lowest id.
        let mut d = GuildDiplomacy::new(20);
        let mut w = war(0, Some(1), &mut d);
        w.add_tons(g(2), 30, &mut d, 40).unwrap();
        w.add_tons(g(3), 30, &mut d, 40).unwrap();
        assert_eq!(w.settle(&mut d, 130).unwrap(), Settlement { winner: Some(g(2)), by: WinBy::TieLowestId });

        // No holder and nothing scored: no winner.
        let mut d = GuildDiplomacy::new(20);
        let mut w = war(0, None, &mut d);
        assert_eq!(w.settle(&mut d, 130).unwrap(), Settlement { winner: None, by: WinBy::NoScore });
        assert_eq!(w.next_holder(), None);

        // Holder and nothing scored: holder keeps.
        let mut d = GuildDiplomacy::new(20);
        let decl = WarDeclaration {
            zone: WAR,
            week_index: 0,
            schedule: sched(),
            rules: rules(),
            holder_last_week: Some(g(1)),
        };
        let mut w = WeeklyWar::declare(&book(), &registry(), decl, 5).unwrap();
        let mut w2 = w.clone();
        w2.pole_holder = None;
        let mut d3 = d.clone();
        w.advance(&mut d, 130).unwrap();
        assert_eq!(w.settle(&mut d, 130).unwrap().by, WinBy::HighestScore, "hold minutes alone can win (§10)");
        w2.advance(&mut d3, 130).unwrap();
        assert_eq!(w2.settle(&mut d3, 130).unwrap(), Settlement { winner: Some(g(1)), by: WinBy::NoScore });

        // Statue Break ranks by figure damage.
        let mut d = GuildDiplomacy::new(20);
        let mut w = war(3, Some(1), &mut d);
        w.add_tons(g(2), 90, &mut d, 40).unwrap();
        w.add_figure_damage(g(3), 5, &mut d, 40).unwrap();
        assert_eq!(w.settle(&mut d, 130).unwrap(), Settlement { winner: Some(g(3)), by: WinBy::HighestScore });
    }

    #[test]
    fn gwrs1_war_start_locks_fighters_diplomacy_until_end_plus_cooldown() {
        let r = registry();
        let mut d = GuildDiplomacy::new(20);
        ally(&mut d, 3, 5);
        let mut w = war(0, Some(1), &mut d);
        d.set_relation(&r, g(2), g(6), Relation::Hostile, 25).unwrap();
        w.advance(&mut d, 30).unwrap();
        for f in [1, 2, 3, 5] {
            assert_eq!(
                d.set_relation(&r, g(f), g(6), Relation::War, 31),
                Err(DiplomacyDenial::ActiveWar { guild: g(f), war_ends_at: 130 }),
                "guild {f}"
            );
        }
        d.set_relation(&r, g(6), g(2), Relation::War, 31).unwrap();
        w.settle(&mut d, 130).unwrap();
        assert_eq!(
            d.set_relation(&r, g(5), g(6), Relation::War, 149),
            Err(DiplomacyDenial::WarCooldown { guild: g(5), until: 150 })
        );
        d.set_relation(&r, g(5), g(6), Relation::War, 150).unwrap();
    }

    #[test]
    fn gwrs1_harm_rulings_follow_section_3_3() {
        let mut d = GuildDiplomacy::new(5);
        ally(&mut d, 1, 2);
        let r = registry();
        d.set_relation(&r, g(3), g(4), Relation::Hostile, 0).unwrap();
        let at = |zone, war_active| FightPlace { zone, war_active };
        for z in [Zone::SanctuaryDome, Zone::HomesteadCore, Zone::DepthsLanding] {
            let h = harm_ruling(at(z, true), Some(g(3)), Some(g(4)), &d);
            assert_eq!(h, HarmRuling { allowed: Some(false), hit_xp: 0, pk_infamy_applies: false }, "{z:?}");
        }
        let war = at(Zone::WarInstance, true);
        assert_eq!(harm_ruling(war, Some(g(1)), Some(g(2)), &d).allowed, Some(false), "allies");
        assert_eq!(harm_ruling(war, Some(g(1)), Some(g(1)), &d).allowed, Some(false), "guild mates");
        assert_eq!(harm_ruling(war, Some(g(3)), Some(g(4)), &d).allowed, Some(true), "hostile guilds");
        assert_eq!(harm_ruling(war, Some(g(3)), Some(g(5)), &d).allowed, Some(true), "neutral guilds in war");
        assert_eq!(harm_ruling(war, None, Some(g(5)), &d).allowed, Some(true), "a solo");
        assert_eq!(harm_ruling(war, None, None, &d).allowed, Some(true), "two solos");
        for a in [None, Some(g(1)), Some(g(3))] {
            let h = harm_ruling(war, a, Some(g(4)), &d);
            assert!(!h.pk_infamy_applies && h.hit_xp == PVP_HIT_XP);
        }
        let closed = harm_ruling(at(Zone::WarInstance, false), Some(g(3)), Some(g(4)), &d);
        assert_eq!(closed, HarmRuling { allowed: None, hit_xp: 0, pk_infamy_applies: false });
        let wilds = harm_ruling(at(Zone::ContestedWilds, false), Some(g(3)), Some(g(4)), &d);
        assert_eq!(wilds, HarmRuling { allowed: None, hit_xp: 0, pk_infamy_applies: true });
        assert!(!harm_ruling(at(Zone::Battleground, false), None, None, &d).pk_infamy_applies);
    }

    #[test]
    fn gwrs1_same_inputs_give_the_same_war() {
        let run = || {
            let mut d = GuildDiplomacy::new(20);
            let mut w = war(1, Some(1), &mut d);
            w.strike_pole(Some(g(2)), p(2), 100, &mut d, 45).unwrap();
            w.add_tons(g(3), 4, &mut d, 60).unwrap();
            w.advance(&mut d, 130).unwrap();
            let s = w.settle(&mut d, 140).unwrap();
            (w, d, s)
        };
        assert_eq!(run(), run());
    }
}
