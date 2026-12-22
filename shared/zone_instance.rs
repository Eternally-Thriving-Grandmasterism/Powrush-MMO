//! ZONE-INSTANCE-CONTRACT-1: the (ZoneId, InstanceKind, InstanceId) contract and the three zone classes
//! (docs/design/WORLD_BIOMES_INSTANCES_AND_WARS.md §2 and §4, Sherif t3387u, 2026-12-20: pair efficient World of
//! Warcraft-style instances with Conquer Online-style shared common areas everyone sees together, including
//! dedicated Guild War zones).
//!
//! Pure, deterministic, offline rules only (§3.4). Every place a player stands is a [`Location`] keyed by
//! (ZoneId, InstanceKind, InstanceId). [`ZoneBook`] holds the authored [`ZoneDef`] rows and [`World`] holds the
//! instances that exist now. Time is a caller-supplied tick count: no clock, no RNG, no hash order.
//! No player cap, minion cap, idle time, cell size or entry grace is coined here; the doc leaves numbers to
//! playtests, so each zone (or the caller) supplies its own. Nothing here opens a socket or wires the client.
//! Online grey.

use crate::pk_rules::Zone;

/// An authored place: a hub, a frontier, a dungeon, a war map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ZoneId(pub u32);

/// Which copy of a zone: 0 for a shared common area, the instance's own id otherwise (doc §2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InstanceId(pub u32);

/// The InstanceId of every shared common area (doc §2).
pub const SHARED_INSTANCE: InstanceId = InstanceId(0);

/// A player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerId(pub u64);

/// A party.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PartyId(pub u64);

/// A guild in the one unified guild system (doc §3.1, t3256u).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GuildId(pub u64);

/// An overflow shard of a shared common area. Shard 0 is the zone's one world before any overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ShardIndex(pub u32);

/// The three zone classes (doc §2 table).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum InstanceKind {
    /// Class A: Sanctuary hubs, market plazas, diplomacy squares, main roads, open gathering frontiers.
    SharedCommon,
    /// Class B: dungeons, boss lairs, story and redemption trials, personal or party caves.
    PrivateInstance,
    /// Class C: dedicated Guild War and Weekly Server War maps (WarInstance).
    WarZone,
}

impl InstanceKind {
    /// Every class, A to C.
    pub const ALL: [InstanceKind; 3] =
        [InstanceKind::SharedCommon, InstanceKind::PrivateInstance, InstanceKind::WarZone];
}

/// What a place is, from the "Where" column of the doc §2 table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ZoneRole {
    SanctuaryHub,
    MarketPlaza,
    DiplomacySquare,
    MainRoad,
    OpenGatheringFrontier,
    Dungeon,
    BossLair,
    StoryOrRedemptionTrial,
    PersonalOrPartyCave,
    GuildWarMap,
    WeeklyServerWarMap,
}

impl ZoneRole {
    /// Every role, in doc order.
    pub const ALL: [ZoneRole; 11] = [
        ZoneRole::SanctuaryHub,
        ZoneRole::MarketPlaza,
        ZoneRole::DiplomacySquare,
        ZoneRole::MainRoad,
        ZoneRole::OpenGatheringFrontier,
        ZoneRole::Dungeon,
        ZoneRole::BossLair,
        ZoneRole::StoryOrRedemptionTrial,
        ZoneRole::PersonalOrPartyCave,
        ZoneRole::GuildWarMap,
        ZoneRole::WeeklyServerWarMap,
    ];

    /// The class this role belongs to (doc §2 table).
    pub const fn class(self) -> InstanceKind {
        match self {
            ZoneRole::SanctuaryHub
            | ZoneRole::MarketPlaza
            | ZoneRole::DiplomacySquare
            | ZoneRole::MainRoad
            | ZoneRole::OpenGatheringFrontier => InstanceKind::SharedCommon,
            ZoneRole::Dungeon | ZoneRole::BossLair | ZoneRole::StoryOrRedemptionTrial | ZoneRole::PersonalOrPartyCave => {
                InstanceKind::PrivateInstance
            }
            ZoneRole::GuildWarMap | ZoneRole::WeeklyServerWarMap => InstanceKind::WarZone,
        }
    }
}

/// Where a player stands: the doc §2 key (ZoneId, InstanceKind, InstanceId).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    pub zone: ZoneId,
    pub kind: InstanceKind,
    pub instance: InstanceId,
}

/// Why a key breaks the doc §2 key rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyFault {
    /// A shared common area must carry InstanceId 0.
    SharedAreaWithInstanceId,
    /// InstanceId 0 is kept for shared common areas, so a private instance or war zone never carries it.
    InstanceWithoutId,
}

/// Ok(()) when the key follows doc §2: InstanceId is 0 exactly for a shared common area.
pub const fn key_rule(loc: Location) -> Result<(), KeyFault> {
    let shared_id = loc.instance.0 == SHARED_INSTANCE.0;
    match (loc.kind, shared_id) {
        (InstanceKind::SharedCommon, false) => Err(KeyFault::SharedAreaWithInstanceId),
        (InstanceKind::PrivateInstance, true) | (InstanceKind::WarZone, true) => Err(KeyFault::InstanceWithoutId),
        _ => Ok(()),
    }
}

/// The per-instance caps of one zone (doc §3.1: each instance class has per-instance caps on players and
/// minions). The numbers are the zone's own authored data; none is coined here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caps {
    /// Class A: the player count a shard holds before soft overflow sharding starts (doc §2.1).
    /// Class B and C: the most players one instance holds.
    pub players: u32,
    /// The most minions (droids and robots) one instance or shard holds.
    pub minions: u32,
}

/// One authored zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZoneDef {
    pub id: ZoneId,
    pub role: ZoneRole,
    pub caps: Caps,
    /// Class B only: ticks an empty private instance stays before its clean idle teardown (doc §2.2).
    pub idle_teardown_ticks: u64,
    /// The PK-rules zone whose rules apply inside (for example a Sanctuary Dome's 100% safety, doc §3.3).
    pub safety: Zone,
}

impl ZoneDef {
    pub const fn class(&self) -> InstanceKind {
        self.role.class()
    }
}

/// Why an authored zone list is not well formed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ZoneDefFault {
    DuplicateZone(ZoneId),
    /// A player cap of zero would refuse every entry.
    ZeroPlayerCap(ZoneId),
    /// A war map is a war instance, so it carries the war-instance rules (doc §2.3, §3).
    WarMapNotWarInstance(ZoneId),
}

/// The authored zones, in author order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZoneBook {
    zones: Vec<ZoneDef>,
}

impl ZoneBook {
    /// Builds the book, refusing the first zone that breaks a rule.
    pub fn new(zones: Vec<ZoneDef>) -> Result<ZoneBook, ZoneDefFault> {
        for (i, z) in zones.iter().enumerate() {
            if zones[..i].iter().any(|e| e.id == z.id) {
                return Err(ZoneDefFault::DuplicateZone(z.id));
            }
            if z.caps.players == 0 {
                return Err(ZoneDefFault::ZeroPlayerCap(z.id));
            }
            if z.class() == InstanceKind::WarZone && z.safety != Zone::WarInstance {
                return Err(ZoneDefFault::WarMapNotWarInstance(z.id));
            }
        }
        Ok(ZoneBook { zones })
    }

    pub fn get(&self, id: ZoneId) -> Option<&ZoneDef> {
        self.zones.iter().find(|z| z.id == id)
    }

    pub fn zones(&self) -> &[ZoneDef] {
        &self.zones
    }
}

/// A portal or door from one zone to another. Portals sit at the entrance of an area, never inside it
/// (COMBAT_AND_PVP §11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Portal {
    pub from: ZoneId,
    pub to: ZoneId,
}

/// The authored portal links.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PortalMap {
    links: Vec<Portal>,
}

impl PortalMap {
    pub fn new(links: Vec<Portal>) -> PortalMap {
        PortalMap { links }
    }

    pub fn linked(&self, from: ZoneId, to: ZoneId) -> bool {
        self.links.iter().any(|p| p.from == from && p.to == to)
    }
}

/// A private instance is held by the solo player or the party that entered it (doc §2, "Who sees whom").
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Holder {
    Solo(PlayerId),
    Party(PartyId),
}

/// Who a private instance is held for. A player in a party enters with the party.
pub const fn holder_of(player: PlayerId, party: Option<PartyId>) -> Holder {
    match party {
        Some(p) => Holder::Party(p),
        None => Holder::Solo(player),
    }
}

/// Where a private instance is in its life (doc §2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Life {
    /// Spun up, with members inside or about to be.
    Active,
    /// The last member left at this tick; the instance waits for its idle teardown.
    Idle { since: u64 },
    /// Torn down. The next entry gets a fresh reset.
    TornDown,
}

/// One live (or torn-down) private instance or war zone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    pub zone: ZoneId,
    pub kind: InstanceKind,
    pub id: InstanceId,
    /// Class B: who it is held for.
    pub holder: Option<Holder>,
    /// Class C: the guilds signed into this war, lowest id first. Their allies may enter too (doc §2 table).
    pub war_guilds: Vec<GuildId>,
    /// Players inside, in entry order, each with the minions they brought.
    pub members: Vec<(PlayerId, u32)>,
    pub life: Life,
    /// How many times this instance was spun up fresh (the first spin-up is 1).
    pub resets: u32,
}

impl Instance {
    pub const fn location(&self) -> Location {
        Location { zone: self.zone, kind: self.kind, instance: self.id }
    }

    /// True while the instance exists (not torn down).
    pub const fn exists(&self) -> bool {
        !matches!(self.life, Life::TornDown)
    }

    pub fn players(&self) -> Vec<PlayerId> {
        self.members.iter().map(|&(p, _)| p).collect()
    }

    /// Minions inside, summed over the members who brought them.
    pub fn minions(&self) -> u32 {
        self.members.iter().map(|&(_, m)| m).sum()
    }
}

/// One player inside a shared common area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CommonSeat {
    player: PlayerId,
    party: Option<PartyId>,
    guild: Option<GuildId>,
    minions: u32,
    shard: ShardIndex,
}

/// The players in one shared common area, placed on overflow shards.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CommonArea {
    zone: ZoneId,
    seats: Vec<CommonSeat>,
}

/// A player standing at a private zone's entry point, and the tick they arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EntryWait {
    zone: ZoneId,
    player: PlayerId,
    since: u64,
}

/// The live world of the contract: shared common areas, private instances and war zones.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct World {
    common: Vec<CommonArea>,
    instances: Vec<Instance>,
    waiting: Vec<EntryWait>,
    next_instance: u32,
}

/// A player asking to go somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entrant {
    pub player: PlayerId,
    pub party: Option<PartyId>,
    pub guild: Option<GuildId>,
    /// Minions (droids and robots) entering with the player.
    pub minions: u32,
}

/// Live guild diplomacy as this contract reads it (doc §3.1). GUILD-WAR-RULES-SIM-1 owns and changes it;
/// here it only answers whether two guilds are allies.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Diplomacy {
    allied: Vec<(GuildId, GuildId)>,
}

impl Diplomacy {
    pub fn new(allied: Vec<(GuildId, GuildId)>) -> Diplomacy {
        Diplomacy { allied }
    }

    /// Two different guilds are allies when the pair is listed, in either order.
    pub fn allies(&self, a: GuildId, b: GuildId) -> bool {
        a != b && self.allied.iter().any(|&(x, y)| (x == a && y == b) || (x == b && y == a))
    }
}

/// Why an entry or a portal handoff was refused. A refusal changes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Denial {
    UnknownZone(ZoneId),
    UnknownInstance(Location),
    /// The key breaks the doc §2 key rule.
    BadKey(KeyFault),
    /// The key's class is not the zone's class.
    KindMismatch { zone: InstanceKind, key: InstanceKind },
    /// The instance is torn down.
    TornDown,
    /// The private instance is held for another player or party (doc §2.2, zero spawn-camping).
    NotYourInstance,
    /// The player has no guild, or the guild is neither signed into this war nor allied to one that is.
    NotSignedIntoWar,
    PlayerCap,
    MinionCap,
    /// No portal leads from the player's zone to that zone.
    NoPortal,
    /// The player is already inside that destination.
    AlreadyInside,
}

/// What an entry did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Arrival {
    pub at: Location,
    /// Class A: the overflow shard the player stands on (0 until the zone overflows).
    pub shard: Option<ShardIndex>,
    /// Class B: true when this entry spun the instance up fresh (first time, or after a teardown).
    pub fresh: bool,
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    /// Every private instance and war zone on record, torn-down ones included, in creation order.
    pub fn instances(&self) -> &[Instance] {
        &self.instances
    }

    fn instance(&self, loc: Location) -> Option<&Instance> {
        self.instances.iter().find(|i| i.location() == loc)
    }

    fn instance_mut(&mut self, loc: Location) -> Option<&mut Instance> {
        self.instances.iter_mut().find(|i| i.location() == loc)
    }

    /// The private instance held for holder in zone that still exists, if any.
    pub fn private_instance_for(&self, zone: ZoneId, holder: Holder) -> Option<Location> {
        self.instances
            .iter()
            .find(|i| {
                i.zone == zone && i.kind == InstanceKind::PrivateInstance && i.holder == Some(holder) && i.exists()
            })
            .map(Instance::location)
    }

    /// Where a player stands, if anywhere.
    pub fn location_of(&self, player: PlayerId) -> Option<Location> {
        for c in &self.common {
            if c.seats.iter().any(|s| s.player == player) {
                return Some(Location { zone: c.zone, kind: InstanceKind::SharedCommon, instance: SHARED_INSTANCE });
            }
        }
        self.instances.iter().find(|i| i.members.iter().any(|&(p, _)| p == player)).map(Instance::location)
    }

    /// The overflow shard a player stands on in a shared common area.
    pub fn shard_of(&self, player: PlayerId) -> Option<ShardIndex> {
        self.common.iter().flat_map(|c| c.seats.iter()).find(|s| s.player == player).map(|s| s.shard)
    }

    /// Players inside a location (a shared common area counts every shard), in entry order.
    pub fn players_in(&self, loc: Location) -> Vec<PlayerId> {
        if loc.kind == InstanceKind::SharedCommon {
            return self
                .common
                .iter()
                .filter(|c| c.zone == loc.zone && loc.instance == SHARED_INSTANCE)
                .flat_map(|c| c.seats.iter().map(|s| s.player))
                .collect();
        }
        self.instance(loc).filter(|i| i.exists()).map(Instance::players).unwrap_or_default()
    }

    /// Players on one overflow shard of a shared common area, in entry order.
    pub fn players_on_shard(&self, zone: ZoneId, shard: ShardIndex) -> Vec<PlayerId> {
        self.common
            .iter()
            .filter(|c| c.zone == zone)
            .flat_map(|c| c.seats.iter())
            .filter(|s| s.shard == shard)
            .map(|s| s.player)
            .collect()
    }

    /// The overflow shards of a shared common area that hold anyone, lowest first.
    pub fn shards_of(&self, zone: ZoneId) -> Vec<ShardIndex> {
        let mut v: Vec<ShardIndex> = self
            .common
            .iter()
            .filter(|c| c.zone == zone)
            .flat_map(|c| c.seats.iter().map(|s| s.shard))
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// The zone a key names, when the key follows the key rule and the class matches.
    fn check_key<'a>(&self, book: &'a ZoneBook, loc: Location) -> Result<&'a ZoneDef, Denial> {
        key_rule(loc).map_err(Denial::BadKey)?;
        let def = book.get(loc.zone).ok_or(Denial::UnknownZone(loc.zone))?;
        if def.class() != loc.kind {
            return Err(Denial::KindMismatch { zone: def.class(), key: loc.kind });
        }
        Ok(def)
    }

    /// Enters a shared common area (Class A). Everyone in the zone shares one world; soft overflow sharding
    /// starts only above the zone's player cap, and party and guild members stay together (doc §2.1).
    /// A shard already full still takes a party or guild mate, because keeping them together comes first.
    pub fn enter_common(&mut self, book: &ZoneBook, zone: ZoneId, who: Entrant) -> Result<Arrival, Denial> {
        let def = book.get(zone).ok_or(Denial::UnknownZone(zone))?;
        if def.class() != InstanceKind::SharedCommon {
            return Err(Denial::KindMismatch { zone: def.class(), key: InstanceKind::SharedCommon });
        }
        if self.location_of(who.player).is_some() {
            return Err(Denial::AlreadyInside);
        }
        let (cap, minion_cap) = (def.caps.players, def.caps.minions);
        let mut fresh_area = CommonArea { zone, seats: Vec::new() };
        let area = match self.common.iter().position(|c| c.zone == zone) {
            Some(i) => &mut self.common[i],
            None => &mut fresh_area,
        };
        let count = |shard: ShardIndex| area.seats.iter().filter(|s| s.shard == shard).count() as u32;
        let minions_on = |shard: ShardIndex| area.seats.iter().filter(|s| s.shard == shard).map(|s| s.minions).sum::<u32>();
        let together = area
            .seats
            .iter()
            .find(|s| who.party.is_some() && s.party == who.party)
            .or_else(|| area.seats.iter().find(|s| who.guild.is_some() && s.guild == who.guild))
            .map(|s| s.shard);
        let mut shards: Vec<ShardIndex> = area.seats.iter().map(|s| s.shard).collect();
        shards.sort();
        shards.dedup();
        let shard = match together {
            Some(s) => s,
            None => match shards.iter().copied().find(|&s| count(s) < cap) {
                Some(s) => s,
                None => ShardIndex(shards.last().map_or(0, |s| s.0 + 1)),
            },
        };
        if minions_on(shard).saturating_add(who.minions) > minion_cap {
            return Err(Denial::MinionCap);
        }
        area.seats.push(CommonSeat {
            player: who.player,
            party: who.party,
            guild: who.guild,
            minions: who.minions,
            shard,
        });
        if !fresh_area.seats.is_empty() {
            self.common.push(fresh_area);
        }
        Ok(Arrival {
            at: Location { zone, kind: InstanceKind::SharedCommon, instance: SHARED_INSTANCE },
            shard: Some(shard),
            fresh: false,
        })
    }

    fn fresh_id(&mut self) -> InstanceId {
        self.next_instance = self.next_instance.max(1);
        let id = InstanceId(self.next_instance);
        self.next_instance += 1;
        id
    }

    /// Enters a private instance (Class B) through its zone. The entrant's solo or party instance is reused
    /// while it exists (idle or not); otherwise it spins up fresh from the zone's authored template (doc §2.2).
    pub fn enter_private(&mut self, book: &ZoneBook, zone: ZoneId, who: Entrant, now: u64) -> Result<Arrival, Denial> {
        let def = *book.get(zone).ok_or(Denial::UnknownZone(zone))?;
        if def.class() != InstanceKind::PrivateInstance {
            return Err(Denial::KindMismatch { zone: def.class(), key: InstanceKind::PrivateInstance });
        }
        if self.location_of(who.player).is_some() {
            return Err(Denial::AlreadyInside);
        }
        let mut trial = self.clone();
        trial.settle(book, now);
        let holder = holder_of(who.player, who.party);
        let arrival = match trial.private_instance_for(zone, holder) {
            Some(loc) => {
                trial.admit(def.caps, loc, who)?;
                Arrival { at: loc, shard: None, fresh: false }
            }
            None => {
                if who.minions > def.caps.minions {
                    return Err(Denial::MinionCap);
                }
                let id = trial.fresh_id();
                let resets = trial
                    .instances
                    .iter()
                    .filter(|i| i.zone == zone && i.holder == Some(holder))
                    .map(|i| i.resets)
                    .max()
                    .unwrap_or(0)
                    + 1;
                trial.instances.push(Instance {
                    zone,
                    kind: InstanceKind::PrivateInstance,
                    id,
                    holder: Some(holder),
                    war_guilds: Vec::new(),
                    members: vec![(who.player, who.minions)],
                    life: Life::Active,
                    resets,
                });
                Arrival {
                    at: Location { zone, kind: InstanceKind::PrivateInstance, instance: id },
                    shard: None,
                    fresh: true,
                }
            }
        };
        trial.waiting.retain(|w| w.player != who.player);
        *self = trial;
        Ok(arrival)
    }

    /// Adds the entrant to an existing instance after checking its caps.
    fn admit(&mut self, caps: Caps, loc: Location, who: Entrant) -> Result<(), Denial> {
        let inst = self.instance_mut(loc).expect("caller found the instance");
        if inst.members.len() as u32 + 1 > caps.players {
            return Err(Denial::PlayerCap);
        }
        if inst.minions().saturating_add(who.minions) > caps.minions {
            return Err(Denial::MinionCap);
        }
        inst.members.push((who.player, who.minions));
        inst.life = Life::Active;
        Ok(())
    }

    /// Opens a war zone (Class C) on a war map for the guilds signed into that war.
    pub fn open_war(&mut self, book: &ZoneBook, zone: ZoneId, guilds: Vec<GuildId>) -> Result<Location, Denial> {
        let def = book.get(zone).ok_or(Denial::UnknownZone(zone))?;
        if def.class() != InstanceKind::WarZone {
            return Err(Denial::KindMismatch { zone: def.class(), key: InstanceKind::WarZone });
        }
        let id = self.fresh_id();
        let mut war_guilds = guilds;
        war_guilds.sort();
        war_guilds.dedup();
        self.instances.push(Instance {
            zone,
            kind: InstanceKind::WarZone,
            id,
            holder: None,
            war_guilds,
            members: Vec::new(),
            life: Life::Active,
            resets: 1,
        });
        Ok(Location { zone, kind: InstanceKind::WarZone, instance: id })
    }

    /// True when the entrant's guild is signed into this war or allied to a guild that is (doc §2 table:
    /// "The guilds and allies signed into that war").
    pub fn signed_into_war(inst: &Instance, guild: Option<GuildId>, dip: &Diplomacy) -> bool {
        match guild {
            None => false,
            Some(g) => inst.war_guilds.contains(&g) || inst.war_guilds.iter().any(|&w| dip.allies(g, w)),
        }
    }

    /// Checks that who may enter the existing instance loc, without changing anything.
    fn check_instance_entry(
        &self,
        book: &ZoneBook,
        loc: Location,
        who: Entrant,
        dip: &Diplomacy,
        now: u64,
    ) -> Result<Caps, Denial> {
        let def = *self.check_key(book, loc)?;
        if self.location_of(who.player) == Some(loc) {
            return Err(Denial::AlreadyInside);
        }
        let mut settled = self.clone();
        settled.settle(book, now);
        let inst = settled.instance(loc).ok_or(Denial::UnknownInstance(loc))?;
        if !inst.exists() {
            return Err(Denial::TornDown);
        }
        match inst.kind {
            InstanceKind::PrivateInstance => {
                if inst.holder != Some(holder_of(who.player, who.party)) {
                    return Err(Denial::NotYourInstance);
                }
            }
            InstanceKind::WarZone => {
                if !World::signed_into_war(inst, who.guild, dip) {
                    return Err(Denial::NotSignedIntoWar);
                }
            }
            InstanceKind::SharedCommon => unreachable!("shared common areas are entered by enter_common"),
        }
        if inst.members.len() as u32 + 1 > def.caps.players {
            return Err(Denial::PlayerCap);
        }
        if inst.minions().saturating_add(who.minions) > def.caps.minions {
            return Err(Denial::MinionCap);
        }
        Ok(def.caps)
    }

    /// Enters an existing instance by its key: a war zone, or one's own private instance. Someone else's
    /// private instance is refused (doc §2.2, zero spawn-camping).
    pub fn enter_instance(
        &mut self,
        book: &ZoneBook,
        loc: Location,
        who: Entrant,
        dip: &Diplomacy,
        now: u64,
    ) -> Result<Arrival, Denial> {
        if self.location_of(who.player).is_some_and(|at| at != loc) {
            return Err(Denial::AlreadyInside);
        }
        if loc.kind == InstanceKind::SharedCommon {
            self.check_key(book, loc)?;
            return self.enter_common(book, loc.zone, who);
        }
        let caps = self.check_instance_entry(book, loc, who, dip, now)?;
        let mut trial = self.clone();
        trial.settle(book, now);
        trial.waiting.retain(|w| w.player != who.player);
        trial.admit(caps, loc, who)?;
        *self = trial;
        Ok(Arrival { at: loc, shard: None, fresh: false })
    }

    /// The player leaves wherever they stand, taking their minions. When the last member leaves a private
    /// instance, its idle time starts (doc §2.2).
    pub fn leave(&mut self, player: PlayerId, now: u64) -> Option<Location> {
        for c in &mut self.common {
            if let Some(i) = c.seats.iter().position(|s| s.player == player) {
                c.seats.remove(i);
                return Some(Location { zone: c.zone, kind: InstanceKind::SharedCommon, instance: SHARED_INSTANCE });
            }
        }
        let inst = self.instances.iter_mut().find(|i| i.members.iter().any(|&(p, _)| p == player))?;
        inst.members.retain(|&(p, _)| p != player);
        if inst.members.is_empty() && inst.kind == InstanceKind::PrivateInstance {
            inst.life = Life::Idle { since: now };
        }
        Some(inst.location())
    }

    /// Clean idle teardown (doc §2.2): every private instance whose last member left and whose idle time has
    /// passed is torn down. Returns the torn-down locations in creation order.
    pub fn settle(&mut self, book: &ZoneBook, now: u64) -> Vec<Location> {
        let mut torn = Vec::new();
        for inst in &mut self.instances {
            if let Life::Idle { since } = inst.life {
                let idle = book.get(inst.zone).map_or(0, |d| d.idle_teardown_ticks);
                if now.saturating_sub(since) >= idle {
                    inst.life = Life::TornDown;
                    torn.push(inst.location());
                }
            }
        }
        torn
    }

    /// Tears a war zone down when its war ends; everyone inside leaves.
    pub fn close_war(&mut self, loc: Location) -> Result<(), Denial> {
        let inst = self.instance_mut(loc).ok_or(Denial::UnknownInstance(loc))?;
        if inst.kind != InstanceKind::WarZone {
            return Err(Denial::KindMismatch { zone: InstanceKind::WarZone, key: inst.kind });
        }
        inst.life = Life::TornDown;
        inst.members.clear();
        Ok(())
    }

    /// A portal handoff: the player leaves where they stand and enters to. to names a shared common area
    /// (InstanceId 0), one's own private instance by zone (InstanceId 0 means "my instance"), or an existing
    /// war zone or own private instance by id. The move runs on a copy, so any refusal leaves the world, and
    /// the player, exactly as they were.
    pub fn handoff(
        &mut self,
        book: &ZoneBook,
        portals: &PortalMap,
        to: Location,
        who: Entrant,
        dip: &Diplomacy,
        now: u64,
    ) -> Result<Arrival, Denial> {
        let def = *book.get(to.zone).ok_or(Denial::UnknownZone(to.zone))?;
        if let Some(f) = self.location_of(who.player) {
            if f == to
                || (f.zone == to.zone && f.kind == InstanceKind::PrivateInstance && to.instance == SHARED_INSTANCE)
            {
                return Err(Denial::AlreadyInside);
            }
            if f.zone != to.zone && !portals.linked(f.zone, to.zone) {
                return Err(Denial::NoPortal);
            }
        }
        if to.kind != def.class() {
            key_rule(to).map_err(Denial::BadKey)?;
            return Err(Denial::KindMismatch { zone: def.class(), key: to.kind });
        }
        let by_zone = to.instance == SHARED_INSTANCE;
        if !(def.class() == InstanceKind::PrivateInstance && by_zone) {
            key_rule(to).map_err(Denial::BadKey)?;
        }
        let mut trial = self.clone();
        trial.leave(who.player, now);
        let arrival = match def.class() {
            InstanceKind::SharedCommon => trial.enter_common(book, to.zone, who),
            InstanceKind::PrivateInstance if by_zone => trial.enter_private(book, to.zone, who, now),
            _ => trial.enter_instance(book, to, who, dip, now),
        }?;
        *self = trial;
        Ok(arrival)
    }

    /// A player arrives at a private zone's entry point at tick now.
    pub fn wait_at_entry(&mut self, zone: ZoneId, player: PlayerId, now: u64) {
        self.waiting.retain(|w| w.player != player);
        self.waiting.push(EntryWait { zone, player, since: now });
    }

    pub fn leave_entry(&mut self, player: PlayerId) {
        self.waiting.retain(|w| w.player != player);
    }

    /// Zero spawn-camping (doc §2.2): no player can wait at another party's entry. A player who has waited at
    /// a private zone's entry longer than grace_ticks without entering is moved on. Returns them in arrival order.
    pub fn clear_entry_campers(&mut self, zone: ZoneId, now: u64, grace_ticks: u64) -> Vec<PlayerId> {
        let mut moved = Vec::new();
        self.waiting.retain(|w| {
            let camp = w.zone == zone && now.saturating_sub(w.since) > grace_ticks;
            if camp {
                moved.push(w.player);
            }
            !camp
        });
        moved
    }

    /// Players waiting at a private zone's entry, in arrival order.
    pub fn waiting_at_entry(&self, zone: ZoneId) -> Vec<PlayerId> {
        self.waiting.iter().filter(|w| w.zone == zone).map(|w| w.player).collect()
    }
}

/// A 2D cell of the spatial-hash area of interest (doc §2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Cell {
    pub x: i32,
    pub y: i32,
}

/// The spatial-hash cell a position falls in. cell_size is the zone's own authored size.
pub fn cell_of(x: f64, y: f64, cell_size: f64) -> Cell {
    Cell { x: (x / cell_size).floor() as i32, y: (y / cell_size).floor() as i32 }
}

/// Interest: a client receives the cells up to one cell away (the 3 x 3 block around its own cell).
pub const fn in_interest(viewer: Cell, other: Cell) -> bool {
    viewer.x.abs_diff(other.x) <= 1 && viewer.y.abs_diff(other.y) <= 1
}

/// Who sees whom (doc §2 table, §2.1): in a shared common area, everyone on the same overflow shard and
/// within interest; in a private instance, only the members inside it; in a war zone, the players inside it.
/// cells gives the cell of each player in a shared common area. Returns players in entry order.
pub fn visible_to(world: &World, viewer: PlayerId, cells: &[(PlayerId, Cell)]) -> Vec<PlayerId> {
    let Some(at) = world.location_of(viewer) else { return Vec::new() };
    let cell = |p: PlayerId| cells.iter().find(|(q, _)| *q == p).map(|(_, c)| *c);
    world
        .players_in(at)
        .into_iter()
        .filter(|&p| p != viewer)
        .filter(|&p| match at.kind {
            InstanceKind::SharedCommon => {
                world.shard_of(p) == world.shard_of(viewer)
                    && matches!((cell(viewer), cell(p)), (Some(a), Some(b)) if in_interest(a, b))
            }
            InstanceKind::PrivateInstance | InstanceKind::WarZone => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net_mode::NetMode;
    use InstanceKind::{PrivateInstance, SharedCommon, WarZone};

    const HUB: ZoneId = ZoneId(1);
    const ROAD: ZoneId = ZoneId(2);
    const LAIR: ZoneId = ZoneId(3);
    const WAR: ZoneId = ZoneId(4);
    const NOWHERE: ZoneId = ZoneId(99);

    fn p(n: u64) -> PlayerId {
        PlayerId(n)
    }
    fn who(n: u64) -> Entrant {
        Entrant { player: p(n), party: None, guild: None, minions: 0 }
    }
    fn with_party(n: u64, party: u64) -> Entrant {
        Entrant { party: Some(PartyId(party)), ..who(n) }
    }
    fn with_guild(n: u64, guild: u64) -> Entrant {
        Entrant { guild: Some(GuildId(guild)), ..who(n) }
    }
    fn with_minions(n: u64, minions: u32) -> Entrant {
        Entrant { minions, ..who(n) }
    }
    fn def(id: ZoneId, role: ZoneRole, players: u32, minions: u32, idle: u64, safety: Zone) -> ZoneDef {
        ZoneDef { id, role, caps: Caps { players, minions }, idle_teardown_ticks: idle, safety }
    }
    /// Hub shard cap 3, road shard cap 10, lair 2 players / 2 minions / idle 10 ticks, war map 4 players / 4 minions.
    fn book() -> ZoneBook {
        ZoneBook::new(vec![
            def(HUB, ZoneRole::SanctuaryHub, 3, 4, 0, Zone::SanctuaryDome),
            def(ROAD, ZoneRole::MainRoad, 10, 10, 0, Zone::ContestedWilds),
            def(LAIR, ZoneRole::BossLair, 2, 2, 10, Zone::ContestedWilds),
            def(WAR, ZoneRole::GuildWarMap, 4, 4, 0, Zone::WarInstance),
        ])
        .unwrap()
    }
    fn portals() -> PortalMap {
        PortalMap::new(vec![
            Portal { from: HUB, to: ROAD },
            Portal { from: ROAD, to: HUB },
            Portal { from: HUB, to: LAIR },
            Portal { from: LAIR, to: HUB },
            Portal { from: HUB, to: WAR },
            Portal { from: WAR, to: HUB },
        ])
    }
    fn loc(zone: ZoneId, kind: InstanceKind, instance: u32) -> Location {
        Location { zone, kind, instance: InstanceId(instance) }
    }
    fn dip() -> Diplomacy {
        Diplomacy::default()
    }

    #[test]
    fn zic1_roles_map_to_the_three_classes_of_the_doc_table() {
        let classes: Vec<InstanceKind> = ZoneRole::ALL.iter().map(|r| r.class()).collect();
        assert_eq!(
            classes,
            vec![
                SharedCommon,
                SharedCommon,
                SharedCommon,
                SharedCommon,
                SharedCommon,
                PrivateInstance,
                PrivateInstance,
                PrivateInstance,
                PrivateInstance,
                WarZone,
                WarZone
            ]
        );
        assert_eq!(InstanceKind::ALL, [SharedCommon, PrivateInstance, WarZone]);
    }

    #[test]
    fn zic1_key_rule_instance_id_zero_exactly_for_shared_common() {
        for kind in InstanceKind::ALL {
            for id in 0..3 {
                let want = match (kind, id) {
                    (SharedCommon, 0) => Ok(()),
                    (SharedCommon, _) => Err(KeyFault::SharedAreaWithInstanceId),
                    (_, 0) => Err(KeyFault::InstanceWithoutId),
                    _ => Ok(()),
                };
                assert_eq!(key_rule(loc(HUB, kind, id)), want, "{kind:?} {id}");
            }
        }
    }

    #[test]
    fn zic1_zone_book_refuses_duplicates_zero_caps_and_war_maps_without_war_rules() {
        let hub = def(HUB, ZoneRole::SanctuaryHub, 3, 4, 0, Zone::SanctuaryDome);
        assert_eq!(ZoneBook::new(vec![hub, hub]), Err(ZoneDefFault::DuplicateZone(HUB)));
        let closed = def(ROAD, ZoneRole::MainRoad, 0, 4, 0, Zone::ContestedWilds);
        assert_eq!(ZoneBook::new(vec![closed]), Err(ZoneDefFault::ZeroPlayerCap(ROAD)));
        let unsafe_war = def(WAR, ZoneRole::WeeklyServerWarMap, 4, 4, 0, Zone::ContestedWilds);
        assert_eq!(ZoneBook::new(vec![unsafe_war]), Err(ZoneDefFault::WarMapNotWarInstance(WAR)));
        let b = book();
        assert_eq!(b.zones().len(), 4);
        assert_eq!(b.get(LAIR).map(ZoneDef::class), Some(PrivateInstance));
        assert_eq!(b.get(HUB).map(|z| z.safety), Some(Zone::SanctuaryDome));
        assert_eq!(b.get(NOWHERE), None);
    }

    #[test]
    fn zic1_shared_common_is_one_world_with_instance_id_zero_until_the_cap() {
        let b = book();
        let mut w = World::new();
        for n in 1..=3 {
            let a = w.enter_common(&b, HUB, who(n)).unwrap();
            assert_eq!(a.at, loc(HUB, SharedCommon, 0));
            assert_eq!(a.shard, Some(ShardIndex(0)));
            assert!(!a.fresh);
        }
        assert_eq!(w.players_in(loc(HUB, SharedCommon, 0)), vec![p(1), p(2), p(3)]);
        assert_eq!(w.shards_of(HUB), vec![ShardIndex(0)]);
        assert_eq!(w.location_of(p(2)), Some(loc(HUB, SharedCommon, 0)));
        assert_eq!(w.location_of(p(9)), None);
    }

    #[test]
    fn zic1_shared_common_soft_overflow_shards_only_above_the_cap_and_keeps_party_and_guild_together() {
        let b = book();
        let mut w = World::new();
        w.enter_common(&b, HUB, with_party(1, 7)).unwrap();
        w.enter_common(&b, HUB, with_guild(2, 5)).unwrap();
        w.enter_common(&b, HUB, who(3)).unwrap();
        // Above the cap of 3: a stranger opens shard 1.
        assert_eq!(w.enter_common(&b, HUB, who(4)).unwrap().shard, Some(ShardIndex(1)));
        // A party mate and a guild mate join their people even though shard 0 is full (soft overflow).
        assert_eq!(w.enter_common(&b, HUB, with_party(5, 7)).unwrap().shard, Some(ShardIndex(0)));
        assert_eq!(w.enter_common(&b, HUB, with_guild(6, 5)).unwrap().shard, Some(ShardIndex(0)));
        // Party comes before guild when they sit on different shards.
        w.enter_common(&b, HUB, Entrant { party: Some(PartyId(8)), ..with_guild(7, 9) }).unwrap();
        assert_eq!(w.shard_of(p(7)), Some(ShardIndex(1)));
        w.enter_common(&b, HUB, Entrant { party: Some(PartyId(8)), ..with_guild(8, 5) }).unwrap();
        assert_eq!(w.shard_of(p(8)), Some(ShardIndex(1)), "party mate on shard 1 wins over guild mate on shard 0");
        assert_eq!(w.players_on_shard(HUB, ShardIndex(0)), vec![p(1), p(2), p(3), p(5), p(6)]);
        assert_eq!(w.shards_of(HUB), vec![ShardIndex(0), ShardIndex(1)]);
        // Shard 1 now holds 3, its cap, so a stranger opens shard 2; the next stranger fills shard 2.
        assert_eq!(w.players_on_shard(HUB, ShardIndex(1)), vec![p(4), p(7), p(8)]);
        assert_eq!(w.enter_common(&b, HUB, who(9)).unwrap().shard, Some(ShardIndex(2)));
        assert_eq!(w.enter_common(&b, HUB, who(10)).unwrap().shard, Some(ShardIndex(2)));
    }

    #[test]
    fn zic1_shared_common_minion_cap_is_per_shard_and_refusals_change_nothing() {
        let b = book();
        let mut w = World::new();
        w.enter_common(&b, HUB, with_minions(1, 3)).unwrap();
        let before = w.clone();
        assert_eq!(w.enter_common(&b, HUB, with_minions(2, 2)), Err(Denial::MinionCap));
        assert_eq!(w, before);
        w.enter_common(&b, HUB, with_minions(2, 1)).unwrap();
        assert_eq!(w.enter_common(&b, HUB, who(2)), Err(Denial::AlreadyInside));
        assert_eq!(w.enter_common(&b, LAIR, who(3)), Err(Denial::KindMismatch { zone: PrivateInstance, key: SharedCommon }));
        assert_eq!(w.enter_common(&b, NOWHERE, who(3)), Err(Denial::UnknownZone(NOWHERE)));
        // Leaving frees the minion slots on that shard.
        assert_eq!(w.leave(p(1), 0), Some(loc(HUB, SharedCommon, 0)));
        w.enter_common(&b, HUB, with_minions(3, 3)).unwrap();
        assert_eq!(w.leave(p(42), 0), None);
    }

    #[test]
    fn zic1_private_instance_spins_up_per_holder_from_the_template() {
        let b = book();
        let mut w = World::new();
        let a = w.enter_private(&b, LAIR, who(1), 0).unwrap();
        assert!(a.fresh);
        assert_eq!(a.at.kind, PrivateInstance);
        assert_ne!(a.at.instance, SHARED_INSTANCE);
        assert_eq!(a.shard, None);
        // Another solo player gets their own copy.
        let c = w.enter_private(&b, LAIR, who(2), 0).unwrap();
        assert!(c.fresh);
        assert_ne!(c.at, a.at);
        // A party shares one copy.
        let d = w.enter_private(&b, LAIR, with_party(3, 4), 0).unwrap();
        let e = w.enter_private(&b, LAIR, with_party(4, 4), 0).unwrap();
        assert!(d.fresh && !e.fresh);
        assert_eq!(d.at, e.at);
        assert_eq!(w.players_in(d.at), vec![p(3), p(4)]);
        assert_eq!(w.private_instance_for(LAIR, Holder::Solo(p(1))), Some(a.at));
        assert_eq!(w.private_instance_for(LAIR, Holder::Party(PartyId(4))), Some(d.at));
        assert_eq!(holder_of(p(3), Some(PartyId(4))), Holder::Party(PartyId(4)));
        assert_eq!(holder_of(p(1), None), Holder::Solo(p(1)));
        assert_eq!(w.instances().iter().map(|i| i.resets).collect::<Vec<_>>(), vec![1, 1, 1]);
    }

    #[test]
    fn zic1_private_instance_refuses_other_holders_caps_and_wrong_zones() {
        let b = book();
        let mut w = World::new();
        let a = w.enter_private(&b, LAIR, with_party(1, 4), 0).unwrap().at;
        let before = w.clone();
        // Zero spawn-camping: nobody outside the holding party can enter by id.
        assert_eq!(w.enter_instance(&b, a, who(9), &dip(), 0), Err(Denial::NotYourInstance));
        assert_eq!(w.enter_instance(&b, a, with_party(9, 5), &dip(), 0), Err(Denial::NotYourInstance));
        assert_eq!(w.enter_instance(&b, a, with_party(1, 4), &dip(), 0), Err(Denial::AlreadyInside));
        assert_eq!(w.enter_private(&b, LAIR, with_party(1, 4), 0), Err(Denial::AlreadyInside));
        assert_eq!(w.enter_private(&b, HUB, who(9), 0), Err(Denial::KindMismatch { zone: SharedCommon, key: PrivateInstance }));
        assert_eq!(w.enter_private(&b, NOWHERE, who(9), 0), Err(Denial::UnknownZone(NOWHERE)));
        assert_eq!(w, before);
        // Party member joins their own copy by id; the lair holds 2 players and 2 minions.
        w.enter_instance(&b, a, with_party(2, 4), &dip(), 0).unwrap();
        assert_eq!(w.enter_private(&b, LAIR, with_party(3, 4), 0), Err(Denial::PlayerCap));
        w.leave(p(2), 0);
        assert_eq!(w.enter_private(&b, LAIR, Entrant { minions: 3, ..with_party(3, 4) }, 0), Err(Denial::MinionCap));
        w.enter_private(&b, LAIR, Entrant { minions: 2, ..with_party(3, 4) }, 0).unwrap();
        assert_eq!(w.instances()[0].minions(), 2);
        let before = w.clone();
        assert_eq!(w.enter_private(&b, LAIR, with_minions(7, 3), 0), Err(Denial::MinionCap));
        assert_eq!(w, before, "a refused fresh spin-up changes nothing");
    }

    #[test]
    fn zic1_refused_private_entry_keeps_the_player_waiting_at_the_entry_and_the_idle_instance() {
        let b = book();
        let mut w = World::new();
        w.enter_private(&b, LAIR, with_party(1, 4), 0).unwrap();
        w.enter_private(&b, LAIR, with_party(2, 4), 0).unwrap();
        w.wait_at_entry(LAIR, p(3), 0);
        let before = w.clone();
        assert_eq!(w.enter_private(&b, LAIR, with_party(3, 4), 1), Err(Denial::PlayerCap));
        assert_eq!(w, before);
        assert_eq!(w.waiting_at_entry(LAIR), vec![p(3)]);
        // A refused entry does not run the idle teardown either.
        w.leave(p(1), 2);
        w.leave(p(2), 2);
        let idle = w.clone();
        assert_eq!(w.enter_private(&b, LAIR, Entrant { minions: 3, ..with_party(3, 4) }, 50), Err(Denial::MinionCap));
        assert_eq!(w, idle);
        assert_eq!(w.instances()[0].life, Life::Idle { since: 2 });
    }

    #[test]
    fn zic1_refused_shared_entry_leaves_no_empty_area_behind() {
        let b = book();
        let mut w = World::new();
        let before = w.clone();
        assert_eq!(w.enter_common(&b, ROAD, with_minions(1, 11)), Err(Denial::MinionCap));
        assert_eq!(w, before);
    }

    #[test]
    fn zic1_private_instance_idle_teardown_boundary_and_fresh_reset() {
        let b = book();
        let mut w = World::new();
        let a = w.enter_private(&b, LAIR, with_party(1, 4), 0).unwrap().at;
        w.enter_private(&b, LAIR, with_party(2, 4), 0).unwrap();
        w.leave(p(1), 5);
        assert_eq!(w.instances()[0].life, Life::Active, "one member still inside");
        w.leave(p(2), 10);
        assert_eq!(w.instances()[0].life, Life::Idle { since: 10 });
        assert!(w.settle(&b, 19).is_empty(), "idle 9 of 10 ticks");
        // Re-entering while idle reuses the same instance.
        let again = w.enter_private(&b, LAIR, with_party(1, 4), 19).unwrap();
        assert_eq!((again.at, again.fresh), (a, false));
        assert_eq!(w.instances()[0].life, Life::Active);
        w.leave(p(1), 20);
        assert_eq!(w.settle(&b, 30), vec![a], "idle 10 of 10 ticks tears down");
        assert_eq!(w.instances()[0].life, Life::TornDown);
        assert!(w.players_in(a).is_empty());
        assert_eq!(w.enter_instance(&b, a, with_party(1, 4), &dip(), 30), Err(Denial::TornDown));
        // The next entry gets a fresh reset: a new id, resets 2.
        let fresh = w.enter_private(&b, LAIR, with_party(2, 4), 31).unwrap();
        assert!(fresh.fresh);
        assert_ne!(fresh.at, a);
        assert_eq!(w.instances().len(), 2);
        assert_eq!(w.instances()[1].resets, 2);
    }

    #[test]
    fn zic1_private_entry_settles_idle_instances_before_reuse() {
        let b = book();
        let mut w = World::new();
        let a = w.enter_private(&b, LAIR, who(1), 0).unwrap().at;
        w.leave(p(1), 0);
        let again = w.enter_private(&b, LAIR, who(1), 10).unwrap();
        assert!(again.fresh, "idle time passed, so the old copy is torn down first");
        assert_ne!(again.at, a);
    }

    #[test]
    fn zic1_entry_points_are_protected_from_campers() {
        let lair = LAIR;
        let mut w = World::new();
        let b = book();
        w.wait_at_entry(lair, p(1), 0);
        w.wait_at_entry(lair, p(2), 3);
        w.wait_at_entry(HUB, p(3), 0);
        assert_eq!(w.waiting_at_entry(lair), vec![p(1), p(2)]);
        assert!(w.clear_entry_campers(lair, 5, 5).is_empty(), "waited exactly the grace");
        assert_eq!(w.clear_entry_campers(lair, 6, 5), vec![p(1)]);
        assert_eq!(w.waiting_at_entry(lair), vec![p(2)]);
        // Entering the instance leaves the entry point.
        w.enter_private(&b, lair, who(2), 6).unwrap();
        assert!(w.waiting_at_entry(lair).is_empty());
        w.wait_at_entry(lair, p(4), 7);
        w.leave_entry(p(4));
        assert!(w.waiting_at_entry(lair).is_empty());
        assert_eq!(w.waiting_at_entry(HUB), vec![p(3)]);
    }

    #[test]
    fn zic1_war_zone_admits_signed_guilds_and_their_allies_only() {
        let b = book();
        let mut w = World::new();
        let war = w.open_war(&b, WAR, vec![GuildId(2), GuildId(1), GuildId(2)]).unwrap();
        assert_eq!(war.kind, WarZone);
        assert_ne!(war.instance, SHARED_INSTANCE);
        assert_eq!(w.instances()[0].war_guilds, vec![GuildId(1), GuildId(2)]);
        let d = Diplomacy::new(vec![(GuildId(3), GuildId(1))]);
        assert!(d.allies(GuildId(1), GuildId(3)) && d.allies(GuildId(3), GuildId(1)));
        assert!(!d.allies(GuildId(1), GuildId(1)));
        w.enter_instance(&b, war, with_guild(10, 1), &d, 0).unwrap();
        w.enter_instance(&b, war, with_guild(11, 2), &d, 0).unwrap();
        w.enter_instance(&b, war, with_guild(12, 3), &d, 0).unwrap();
        let before = w.clone();
        assert_eq!(w.enter_instance(&b, war, with_guild(13, 4), &d, 0), Err(Denial::NotSignedIntoWar));
        assert_eq!(w.enter_instance(&b, war, who(14), &d, 0), Err(Denial::NotSignedIntoWar));
        assert_eq!(w, before);
        assert_eq!(w.players_in(war), vec![p(10), p(11), p(12)]);
        // War maps are not private instances and not shared areas.
        assert_eq!(w.enter_private(&b, WAR, who(15), 0), Err(Denial::KindMismatch { zone: WarZone, key: PrivateInstance }));
        assert_eq!(w.enter_common(&b, WAR, who(15)), Err(Denial::KindMismatch { zone: WarZone, key: SharedCommon }));
        assert_eq!(w.open_war(&b, LAIR, vec![]), Err(Denial::KindMismatch { zone: PrivateInstance, key: WarZone }));
        assert_eq!(w.open_war(&b, NOWHERE, vec![]), Err(Denial::UnknownZone(NOWHERE)));
    }

    #[test]
    fn zic1_war_zone_caps_bad_keys_and_close() {
        let b = book();
        let mut w = World::new();
        let war = w.open_war(&b, WAR, vec![GuildId(1)]).unwrap();
        for n in 1..=3 {
            w.enter_instance(&b, war, with_guild(n, 1), &dip(), 0).unwrap();
        }
        assert_eq!(
            w.enter_instance(&b, war, Entrant { minions: 5, ..with_guild(4, 1) }, &dip(), 0),
            Err(Denial::MinionCap)
        );
        w.enter_instance(&b, war, with_guild(4, 1), &dip(), 0).unwrap();
        assert_eq!(w.enter_instance(&b, war, with_guild(5, 1), &dip(), 0), Err(Denial::PlayerCap));
        let zero = loc(WAR, WarZone, 0);
        assert_eq!(w.enter_instance(&b, zero, with_guild(5, 1), &dip(), 0), Err(Denial::BadKey(KeyFault::InstanceWithoutId)));
        let wrong_kind = loc(WAR, PrivateInstance, war.instance.0);
        assert_eq!(
            w.enter_instance(&b, wrong_kind, with_guild(5, 1), &dip(), 0),
            Err(Denial::KindMismatch { zone: WarZone, key: PrivateInstance })
        );
        let missing = loc(WAR, WarZone, 77);
        assert_eq!(w.enter_instance(&b, missing, with_guild(5, 1), &dip(), 0), Err(Denial::UnknownInstance(missing)));
        let shared_id = loc(HUB, SharedCommon, 3);
        assert_eq!(
            w.enter_instance(&b, shared_id, who(5), &dip(), 0),
            Err(Denial::BadKey(KeyFault::SharedAreaWithInstanceId))
        );
        // A shared common key by id 0 enters the shared area.
        w.enter_instance(&b, loc(HUB, SharedCommon, 0), who(6), &dip(), 0).unwrap();
        assert_eq!(w.location_of(p(6)), Some(loc(HUB, SharedCommon, 0)));
        // Leaving a war zone does not start an idle teardown; closing the war empties it.
        w.leave(p(1), 0);
        assert_eq!(w.instances()[0].life, Life::Active);
        assert!(w.settle(&b, 1_000).is_empty());
        let lair = w.enter_private(&b, LAIR, who(7), 0).unwrap().at;
        assert_eq!(w.close_war(lair), Err(Denial::KindMismatch { zone: WarZone, key: PrivateInstance }));
        assert_eq!(w.close_war(missing), Err(Denial::UnknownInstance(missing)));
        w.close_war(war).unwrap();
        assert_eq!(w.location_of(p(2)), None);
        assert_eq!(w.enter_instance(&b, war, with_guild(5, 1), &dip(), 0), Err(Denial::TornDown));
    }

    #[test]
    fn zic1_visibility_shared_common_uses_shard_and_spatial_hash_interest() {
        let b = book();
        let mut w = World::new();
        w.enter_common(&b, HUB, who(1)).unwrap();
        w.enter_common(&b, HUB, who(2)).unwrap();
        w.enter_common(&b, HUB, who(3)).unwrap();
        w.enter_common(&b, HUB, who(4)).unwrap(); // shard 1
        let cells = vec![
            (p(1), cell_of(1.0, 1.0, 10.0)),
            (p(2), cell_of(15.0, -3.0, 10.0)),
            (p(3), cell_of(45.0, 1.0, 10.0)),
            (p(4), cell_of(1.0, 1.0, 10.0)),
        ];
        assert_eq!(cell_of(1.0, 1.0, 10.0), Cell { x: 0, y: 0 });
        assert_eq!(cell_of(15.0, -3.0, 10.0), Cell { x: 1, y: -1 });
        assert_eq!(cell_of(-0.5, 0.0, 10.0), Cell { x: -1, y: 0 });
        assert!(in_interest(Cell { x: 0, y: 0 }, Cell { x: 1, y: -1 }));
        assert!(!in_interest(Cell { x: 0, y: 0 }, Cell { x: 2, y: 0 }));
        // p2 is one cell away; p3 is far; p4 is near but on another shard.
        assert_eq!(visible_to(&w, p(1), &cells), vec![p(2)]);
        assert_eq!(visible_to(&w, p(3), &cells), Vec::<PlayerId>::new());
        assert_eq!(visible_to(&w, p(4), &cells), Vec::<PlayerId>::new());
        // A player with no known cell is not sent.
        assert_eq!(visible_to(&w, p(2), &cells[..1]), Vec::<PlayerId>::new());
        assert_eq!(visible_to(&w, p(50), &cells), Vec::<PlayerId>::new());
    }

    #[test]
    fn zic1_visibility_private_and_war_only_inside_the_same_instance() {
        let b = book();
        let mut w = World::new();
        let a = w.enter_private(&b, LAIR, with_party(1, 4), 0).unwrap().at;
        w.enter_private(&b, LAIR, with_party(2, 4), 0).unwrap();
        w.enter_private(&b, LAIR, who(3), 0).unwrap();
        assert_eq!(visible_to(&w, p(1), &[]), vec![p(2)]);
        assert_eq!(visible_to(&w, p(3), &[]), Vec::<PlayerId>::new());
        assert_eq!(w.players_in(a).len(), 2);
        let war1 = w.open_war(&b, WAR, vec![GuildId(1)]).unwrap();
        let war2 = w.open_war(&b, WAR, vec![GuildId(1)]).unwrap();
        w.enter_instance(&b, war1, with_guild(10, 1), &dip(), 0).unwrap();
        w.enter_instance(&b, war1, with_guild(11, 1), &dip(), 0).unwrap();
        w.enter_instance(&b, war2, with_guild(12, 1), &dip(), 0).unwrap();
        assert_eq!(visible_to(&w, p(10), &[]), vec![p(11)]);
        assert_eq!(visible_to(&w, p(12), &[]), Vec::<PlayerId>::new());
        assert!(w.players_in(loc(LAIR, SharedCommon, 0)).is_empty());
    }

    #[test]
    fn zic1_portal_handoff_moves_between_shared_private_and_war() {
        let b = book();
        let pm = portals();
        let mut w = World::new();
        w.enter_common(&b, HUB, with_guild(1, 1)).unwrap();
        // Hub -> own lair instance ("my instance").
        let a = w.handoff(&b, &pm, loc(LAIR, PrivateInstance, 0), with_guild(1, 1), &dip(), 0).unwrap();
        assert!(a.fresh);
        assert_eq!(w.location_of(p(1)), Some(a.at));
        assert!(w.players_in(loc(HUB, SharedCommon, 0)).is_empty());
        // Lair -> hub.
        let back = w.handoff(&b, &pm, loc(HUB, SharedCommon, 0), with_guild(1, 1), &dip(), 1).unwrap();
        assert_eq!(back.at, loc(HUB, SharedCommon, 0));
        assert_eq!(w.instances()[0].life, Life::Idle { since: 1 });
        // Hub -> war, only when signed in.
        let war = w.open_war(&b, WAR, vec![GuildId(1)]).unwrap();
        w.handoff(&b, &pm, war, with_guild(1, 1), &dip(), 2).unwrap();
        assert_eq!(w.location_of(p(1)), Some(war));
        // Hub -> road.
        w.handoff(&b, &pm, loc(HUB, SharedCommon, 0), with_guild(1, 1), &dip(), 3).unwrap();
        w.handoff(&b, &pm, loc(ROAD, SharedCommon, 0), with_guild(1, 1), &dip(), 3).unwrap();
        assert_eq!(w.location_of(p(1)), Some(loc(ROAD, SharedCommon, 0)));
        // A player standing nowhere may enter through a portal.
        w.handoff(&b, &pm, loc(HUB, SharedCommon, 0), who(8), &dip(), 3).unwrap();
        assert_eq!(w.location_of(p(8)), Some(loc(HUB, SharedCommon, 0)));
    }

    #[test]
    fn zic1_portal_handoff_refusals_leave_the_player_and_world_unchanged() {
        let b = book();
        let pm = portals();
        let mut w = World::new();
        w.enter_common(&b, ROAD, with_guild(1, 9)).unwrap();
        let before = w.clone();
        // No portal from the road to the lair or the war map.
        assert_eq!(w.handoff(&b, &pm, loc(LAIR, PrivateInstance, 0), with_guild(1, 9), &dip(), 0), Err(Denial::NoPortal));
        assert_eq!(w.handoff(&b, &pm, loc(ROAD, SharedCommon, 0), with_guild(1, 9), &dip(), 0), Err(Denial::AlreadyInside));
        assert_eq!(w, before);
        w.handoff(&b, &pm, loc(HUB, SharedCommon, 0), with_guild(1, 9), &dip(), 0).unwrap();
        let war = w.open_war(&b, WAR, vec![GuildId(1)]).unwrap();
        let other = w.enter_private(&b, LAIR, who(2), 0).unwrap().at;
        let before = w.clone();
        assert_eq!(w.handoff(&b, &pm, war, with_guild(1, 9), &dip(), 0), Err(Denial::NotSignedIntoWar));
        assert_eq!(w.handoff(&b, &pm, other, with_guild(1, 9), &dip(), 0), Err(Denial::NotYourInstance));
        assert_eq!(w.handoff(&b, &pm, loc(WAR, WarZone, 0), with_guild(1, 1), &dip(), 0), Err(Denial::BadKey(KeyFault::InstanceWithoutId)));
        assert_eq!(
            w.handoff(&b, &pm, loc(HUB, WarZone, 1), with_guild(1, 1), &dip(), 0),
            Err(Denial::KindMismatch { zone: SharedCommon, key: WarZone })
        );
        assert_eq!(
            w.handoff(&b, &pm, loc(HUB, SharedCommon, 2), with_guild(1, 1), &dip(), 0),
            Err(Denial::BadKey(KeyFault::SharedAreaWithInstanceId))
        );
        assert_eq!(w.handoff(&b, &pm, loc(NOWHERE, SharedCommon, 0), who(1), &dip(), 0), Err(Denial::UnknownZone(NOWHERE)));
        assert_eq!(w.handoff(&b, &pm, loc(LAIR, PrivateInstance, 0), with_minions(1, 3), &dip(), 0), Err(Denial::MinionCap));
        assert_eq!(w, before);
        assert_eq!(w.location_of(p(1)), Some(loc(HUB, SharedCommon, 0)));
    }

    #[test]
    fn zic1_portal_handoff_into_a_full_private_instance_is_refused_atomically() {
        let b = book();
        let pm = portals();
        let mut w = World::new();
        let a = w.enter_private(&b, LAIR, with_party(1, 4), 0).unwrap().at;
        w.enter_private(&b, LAIR, with_party(2, 4), 0).unwrap();
        w.enter_common(&b, HUB, with_party(3, 4)).unwrap();
        let before = w.clone();
        assert_eq!(w.handoff(&b, &pm, a, with_party(3, 4), &dip(), 0), Err(Denial::PlayerCap));
        assert_eq!(w.handoff(&b, &pm, loc(LAIR, PrivateInstance, 0), with_party(3, 4), &dip(), 0), Err(Denial::PlayerCap));
        assert_eq!(w, before);
        // Inside one's own instance, asking for "my instance" again is already inside.
        assert_eq!(w.handoff(&b, &pm, loc(LAIR, PrivateInstance, 0), with_party(1, 4), &dip(), 0), Err(Denial::AlreadyInside));
        assert_eq!(w.handoff(&b, &pm, a, with_party(1, 4), &dip(), 0), Err(Denial::AlreadyInside));
    }

    #[test]
    fn zic1_contract_is_deterministic_and_online_stays_grey() {
        let run = || {
            let b = book();
            let pm = portals();
            let mut w = World::new();
            for n in 1..=5 {
                w.enter_common(&b, HUB, with_party(n, n % 2)).unwrap();
            }
            w.handoff(&b, &pm, loc(LAIR, PrivateInstance, 0), with_party(1, 1), &dip(), 0).unwrap();
            w.handoff(&b, &pm, loc(HUB, SharedCommon, 0), with_party(1, 1), &dip(), 4).unwrap();
            w.settle(&b, 20);
            let war = w.open_war(&b, WAR, vec![GuildId(1)]).unwrap();
            w.handoff(&b, &pm, war, with_party(2, 0), &dip(), 21).ok();
            w
        };
        assert_eq!(run(), run());
        assert_eq!(NetMode::Online.label(), "online · grey · no listen");
        assert!(!NetMode::Online.title_online_enabled());
        assert!(!NetMode::Online.server_unparked());
    }
}
