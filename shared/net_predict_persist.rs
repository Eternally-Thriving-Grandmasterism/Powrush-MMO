//! NET-PREDICT-PERSIST-1 — fixed-tick authoritative sim, versioned wire
//! protocol, loopback prediction + reconciliation, lag-compensated hits,
//! crash-safe versioned persistence, and authoritative validation checks.
//!
//! Phase C Card 5 (pre-Online gate). Everything here runs in process over a
//! deterministic local loopback. No socket is opened, no port is bound, no
//! external server is contacted, and Title Online stays grey.
//!
//! Contract sources: docs/LAYERED_GAMES_AND_SERVER.md P0 (clients send
//! intents, never results), P1 (fixed tick, integer ledger quantities,
//! BTreeMap order, commands ordered by tick / sequence / player), P2
//! (snapshots for recovery), P6 (client predicts its own body, server
//! corrects); docs/movement-reconciliation-v14.5.md (input replay queue,
//! lag compensation by rewinding to the action tick); the existing
//! powrush.hex.v1 envelope version fields in shared/hex_protocol.rs; and
//! the synced temp-then-rename writer shared::user_persist::replace_synced.
//!
//! Contact: info@Rathor.ai

use std::collections::{BTreeMap, VecDeque};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::user_persist::replace_synced;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// Wire protocol identity for the authoritative sim link.
pub const WIRE_PROTOCOL_ID: &str = "powrush.sim.v1";
/// Wire revision. A frame with any other revision is refused with \`Proto\`.
pub const WIRE_REV: u32 = 1;
/// Fixed simulation rate.
pub const TICK_HZ: u32 = 20;
/// Top movement speed in centimetres per second (5 m/s).
pub const MAX_SPEED_CM_S: i32 = 500;
/// Largest distance one tick of movement may cover.
pub const MAX_STEP_CM: i32 = MAX_SPEED_CM_S / TICK_HZ as i32;
/// Strike reach in centimetres.
pub const STRIKE_RANGE_CM: i32 = 250;
/// Ticks a striker must wait between strikes.
pub const STRIKE_COOLDOWN_TICKS: u32 = 10;
/// Furthest back (in ticks) a hit may be rewound for lag compensation.
pub const MAX_REWIND_TICKS: u32 = 10;
/// Position history kept per player (ticks).
pub const HISTORY_TICKS: usize = 32;
/// Use / transfer reach in centimetres.
pub const USE_RANGE_CM: i32 = 300;
/// Inventory slots' total item cap per player.
pub const INVENTORY_CAP: u32 = 200;
/// Current persistence schema version.
pub const PERSIST_VERSION: u32 = 2;
/// Persistence schema name.
pub const PERSIST_SCHEMA: &str = "powrush_net_sim";

// ---------------------------------------------------------------------------
// Wire protocol
// ---------------------------------------------------------------------------

/// Movement intent: axis in -1, 0, 1. The client never sends a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MoveIntent {
    pub dx: i8,
    pub dz: i8,
}

/// One client intent. Intents, never results (P0).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Intent {
    Move(MoveIntent),
    Strike { target: u32, view_tick: u32 },
    UseItem { item: u32 },
    TransferItem { to: u32, item: u32, count: u32 },
    TransferReserve { to: u32, amount: u32 },
}

/// A sequenced client command.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub player: u32,
    pub seq: u64,
    /// Tick the client believed it was on when it issued the command.
    pub client_tick: u32,
    pub intent: Intent,
}

/// Why the server refused a command. Mirrors the hex reject vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Reject {
    Proto,
    UnknownPlayer,
    StaleSeq,
    BadInput,
    Speed,
    Range,
    Cooldown,
    NoItem,
    NoReserve,
    InventoryFull,
    Lag,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    pub id: u32,
    pub x_cm: i32,
    pub z_cm: i32,
    pub hp: i32,
    pub reserve: u32,
    pub inventory: BTreeMap<u32, u32>,
    pub ack_seq: u64,
}

/// Server → client messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Externally tagged: internally tagged enums buffer through
// serde_json::Value, which turns integer map keys into strings.
#[serde(rename_all = "snake_case")]
pub enum ServerMsg {
    Welcome {
        tick: u32,
        player: u32,
    },
    Snapshot {
        tick: u32,
        players: Vec<PlayerView>,
    },
    Rejected {
        player: u32,
        seq: u64,
        code: Reject,
    },
    Hit {
        attacker: u32,
        target: u32,
        rewound_to: u32,
    },
}

/// Client → server messages.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
// Externally tagged: internally tagged enums buffer through
// serde_json::Value, which turns integer map keys into strings.
#[serde(rename_all = "snake_case")]
pub enum ClientMsg {
    Hello { player: u32 },
    Cmd(Command),
}

/// Versioned envelope. JSON on the loopback, like the hex shard door.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frame<T> {
    pub v: u32,
    pub pid: String,
    pub body: T,
}

impl<T: Serialize> Frame<T> {
    pub fn new(body: T) -> Self {
        Self {
            v: WIRE_REV,
            pid: WIRE_PROTOCOL_ID.to_string(),
            body,
        }
    }

    pub fn encode(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

/// Decode and version-check a frame. Unknown id or revision → \`Proto\`.
pub fn decode_frame<T: for<'de> Deserialize<'de>>(text: &str) -> Result<T, Reject> {
    let frame: Frame<T> = serde_json::from_str(text).map_err(|_| Reject::Proto)?;
    if frame.v != WIRE_REV || frame.pid != WIRE_PROTOCOL_ID {
        return Err(Reject::Proto);
    }
    Ok(frame.body)
}

// ---------------------------------------------------------------------------
// Authoritative simulation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Player {
    pub id: u32,
    pub x_cm: i32,
    pub z_cm: i32,
    pub hp: i32,
    pub reserve: u32,
    pub inventory: BTreeMap<u32, u32>,
    pub ack_seq: u64,
    pub strike_ready_tick: u32,
    /// (tick, x, z), oldest first.
    pub history: VecDeque<(u32, i32, i32)>,
}

impl Player {
    pub fn new(id: u32, x_cm: i32, z_cm: i32) -> Self {
        Self {
            id,
            x_cm,
            z_cm,
            hp: 100,
            reserve: 0,
            inventory: BTreeMap::new(),
            ack_seq: 0,
            strike_ready_tick: 0,
            history: VecDeque::new(),
        }
    }

    pub fn item_total(&self) -> u32 {
        self.inventory.values().copied().sum()
    }

    /// Position at \`tick\`, or the oldest recorded one if older.
    pub fn position_at(&self, tick: u32) -> (i32, i32) {
        let mut best = None;
        for &(t, x, z) in &self.history {
            if t <= tick {
                best = Some((x, z));
            }
        }
        best.unwrap_or_else(|| {
            self.history
                .front()
                .map(|&(_, x, z)| (x, z))
                .unwrap_or((self.x_cm, self.z_cm))
        })
    }

    pub fn view(&self) -> PlayerView {
        PlayerView {
            id: self.id,
            x_cm: self.x_cm,
            z_cm: self.z_cm,
            hp: self.hp,
            reserve: self.reserve,
            inventory: self.inventory.clone(),
            ack_seq: self.ack_seq,
        }
    }
}

/// Outcome of one applied command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Applied,
    Hit { target: u32, rewound_to: u32 },
    Rejected(Reject),
}

fn dist_cm(ax: i32, az: i32, bx: i32, bz: i32) -> i64 {
    let dx = (ax as i64) - (bx as i64);
    let dz = (az as i64) - (bz as i64);
    (((dx * dx + dz * dz) as f64).sqrt()) as i64
}

/// Step for a move intent. Diagonal steps are scaled so the speed cap holds.
pub fn move_step(m: MoveIntent) -> Option<(i32, i32)> {
    if !(-1..=1).contains(&m.dx) || !(-1..=1).contains(&m.dz) {
        return None;
    }
    let (sx, sz) = if m.dx != 0 && m.dz != 0 {
        // 25 / sqrt(2) = 17.68 → 17 keeps the diagonal under the cap.
        (17, 17)
    } else {
        (MAX_STEP_CM, MAX_STEP_CM)
    };
    Some((m.dx as i32 * sx, m.dz as i32 * sz))
}

/// The authoritative world. Single source of truth.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AuthSim {
    pub tick: u32,
    pub players: BTreeMap<u32, Player>,
    pending: Vec<Command>,
}

impl AuthSim {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_player(&mut self, p: Player) {
        self.players.insert(p.id, p);
    }

    /// Queue a command for the next tick.
    pub fn submit(&mut self, cmd: Command) {
        self.pending.push(cmd);
    }

    /// Apply queued commands in (client_tick, seq, player) order, then advance.
    pub fn step(&mut self) -> Vec<(Command, Outcome)> {
        let mut cmds = std::mem::take(&mut self.pending);
        cmds.sort_by_key(|c| (c.client_tick, c.seq, c.player));
        let mut out = Vec::with_capacity(cmds.len());
        for cmd in cmds {
            let outcome = self.apply(&cmd);
            out.push((cmd, outcome));
        }
        self.tick = self.tick.saturating_add(1);
        for p in self.players.values_mut() {
            p.history.push_back((self.tick, p.x_cm, p.z_cm));
            while p.history.len() > HISTORY_TICKS {
                p.history.pop_front();
            }
        }
        out
    }

    fn apply(&mut self, cmd: &Command) -> Outcome {
        let Some(p) = self.players.get(&cmd.player) else {
            return Outcome::Rejected(Reject::UnknownPlayer);
        };
        if cmd.seq <= p.ack_seq {
            return Outcome::Rejected(Reject::StaleSeq);
        }
        let result = match &cmd.intent {
            Intent::Move(m) => self.apply_move(cmd.player, *m),
            Intent::Strike { target, view_tick } => {
                self.apply_strike(cmd.player, *target, *view_tick)
            }
            Intent::UseItem { item } => self.apply_use(cmd.player, *item),
            Intent::TransferItem { to, item, count } => {
                self.apply_transfer_item(cmd.player, *to, *item, *count)
            }
            Intent::TransferReserve { to, amount } => {
                self.apply_transfer_reserve(cmd.player, *to, *amount)
            }
        };
        // Every sequenced command, accepted or refused, consumes its seq so a
        // replayed packet can never apply twice (anti-dupe).
        if let Some(p) = self.players.get_mut(&cmd.player) {
            p.ack_seq = cmd.seq;
        }
        result
    }

    fn apply_move(&mut self, id: u32, m: MoveIntent) -> Outcome {
        let Some((sx, sz)) = move_step(m) else {
            return Outcome::Rejected(Reject::BadInput);
        };
        if dist_cm(0, 0, sx, sz) > MAX_STEP_CM as i64 {
            return Outcome::Rejected(Reject::Speed);
        }
        if let Some(p) = self.players.get_mut(&id) {
            p.x_cm += sx;
            p.z_cm += sz;
        }
        Outcome::Applied
    }

    fn apply_strike(&mut self, id: u32, target: u32, view_tick: u32) -> Outcome {
        if id == target || !self.players.contains_key(&target) {
            return Outcome::Rejected(Reject::BadInput);
        }
        let now = self.tick;
        if view_tick > now || now - view_tick > MAX_REWIND_TICKS {
            return Outcome::Rejected(Reject::Lag);
        }
        let a = &self.players[&id];
        if now < a.strike_ready_tick {
            return Outcome::Rejected(Reject::Cooldown);
        }
        let (ax, az) = a.position_at(view_tick);
        let t = &self.players[&target];
        let (tx, tz) = t.position_at(view_tick);
        if dist_cm(ax, az, tx, tz) > STRIKE_RANGE_CM as i64 {
            return Outcome::Rejected(Reject::Range);
        }
        if let Some(t) = self.players.get_mut(&target) {
            t.hp -= 10;
        }
        if let Some(a) = self.players.get_mut(&id) {
            a.strike_ready_tick = now + STRIKE_COOLDOWN_TICKS;
        }
        Outcome::Hit {
            target,
            rewound_to: view_tick,
        }
    }

    fn apply_use(&mut self, id: u32, item: u32) -> Outcome {
        let Some(p) = self.players.get_mut(&id) else {
            return Outcome::Rejected(Reject::UnknownPlayer);
        };
        match p.inventory.get_mut(&item) {
            Some(n) if *n > 0 => {
                *n -= 1;
                if *n == 0 {
                    p.inventory.remove(&item);
                }
                Outcome::Applied
            }
            _ => Outcome::Rejected(Reject::NoItem),
        }
    }

    fn in_use_range(&self, a: u32, b: u32) -> bool {
        let (pa, pb) = (&self.players[&a], &self.players[&b]);
        dist_cm(pa.x_cm, pa.z_cm, pb.x_cm, pb.z_cm) <= USE_RANGE_CM as i64
    }

    fn apply_transfer_item(&mut self, from: u32, to: u32, item: u32, count: u32) -> Outcome {
        if from == to || !self.players.contains_key(&to) || count == 0 {
            return Outcome::Rejected(Reject::BadInput);
        }
        if !self.in_use_range(from, to) {
            return Outcome::Rejected(Reject::Range);
        }
        let have = self.players[&from]
            .inventory
            .get(&item)
            .copied()
            .unwrap_or(0);
        if have < count {
            return Outcome::Rejected(Reject::NoItem);
        }
        if self.players[&to].item_total() + count > INVENTORY_CAP {
            return Outcome::Rejected(Reject::InventoryFull);
        }
        {
            let f = self.players.get_mut(&from).expect("checked");
            let n = f.inventory.get_mut(&item).expect("checked");
            *n -= count;
            if *n == 0 {
                f.inventory.remove(&item);
            }
        }
        *self
            .players
            .get_mut(&to)
            .expect("checked")
            .inventory
            .entry(item)
            .or_insert(0) += count;
        Outcome::Applied
    }

    fn apply_transfer_reserve(&mut self, from: u32, to: u32, amount: u32) -> Outcome {
        if from == to || !self.players.contains_key(&to) || amount == 0 {
            return Outcome::Rejected(Reject::BadInput);
        }
        if !self.in_use_range(from, to) {
            return Outcome::Rejected(Reject::Range);
        }
        if self.players[&from].reserve < amount {
            return Outcome::Rejected(Reject::NoReserve);
        }
        self.players.get_mut(&from).expect("checked").reserve -= amount;
        self.players.get_mut(&to).expect("checked").reserve += amount;
        Outcome::Applied
    }

    pub fn total_reserve(&self) -> u64 {
        self.players.values().map(|p| p.reserve as u64).sum()
    }

    pub fn total_items(&self) -> u64 {
        self.players.values().map(|p| p.item_total() as u64).sum()
    }

    pub fn snapshot(&self) -> ServerMsg {
        ServerMsg::Snapshot {
            tick: self.tick,
            players: self.players.values().map(Player::view).collect(),
        }
    }
}

// ---------------------------------------------------------------------------
// Client-side prediction + reconciliation
// ---------------------------------------------------------------------------

/// A predicting client for its own body.
#[derive(Debug, Clone)]
pub struct PredictedClient {
    pub player: u32,
    pub x_cm: i32,
    pub z_cm: i32,
    next_seq: u64,
    pending: VecDeque<Command>,
    pub corrections: u32,
}

impl PredictedClient {
    pub fn new(player: u32, x_cm: i32, z_cm: i32) -> Self {
        Self {
            player,
            x_cm,
            z_cm,
            next_seq: 1,
            pending: VecDeque::new(),
            corrections: 0,
        }
    }

    /// Predict locally this tick and return the command to send.
    pub fn predict_move(&mut self, m: MoveIntent, client_tick: u32) -> Command {
        let cmd = Command {
            player: self.player,
            seq: self.next_seq,
            client_tick,
            intent: Intent::Move(m),
        };
        self.next_seq += 1;
        if let Some((sx, sz)) = move_step(m) {
            self.x_cm += sx;
            self.z_cm += sz;
        }
        self.pending.push_back(cmd.clone());
        cmd
    }

    /// Send a non-movement intent (not predicted into position).
    pub fn intent(&mut self, intent: Intent, client_tick: u32) -> Command {
        let cmd = Command {
            player: self.player,
            seq: self.next_seq,
            client_tick,
            intent,
        };
        self.next_seq += 1;
        cmd
    }

    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Reconcile against the authoritative view: drop acked inputs, rewind to
    /// the server position and replay the rest.
    pub fn reconcile(&mut self, view: &PlayerView) {
        while self
            .pending
            .front()
            .map(|c| c.seq <= view.ack_seq)
            .unwrap_or(false)
        {
            self.pending.pop_front();
        }
        let (before_x, before_z) = (self.x_cm, self.z_cm);
        let (mut x, mut z) = (view.x_cm, view.z_cm);
        for c in &self.pending {
            if let Intent::Move(m) = c.intent {
                if let Some((sx, sz)) = move_step(m) {
                    x += sx;
                    z += sz;
                }
            }
        }
        self.x_cm = x;
        self.z_cm = z;
        if (before_x, before_z) != (x, z) {
            self.corrections += 1;
        }
    }
}

// ---------------------------------------------------------------------------
// Deterministic loopback
// ---------------------------------------------------------------------------

/// In-process link with fixed latency in ticks, per direction. No sockets.
#[derive(Debug, Clone)]
pub struct Loopback {
    pub latency_ticks: u32,
    pub now: u32,
    to_server: VecDeque<(u32, String)>,
    to_client: BTreeMap<u32, VecDeque<(u32, String)>>,
    /// Frames to drop (by send index) to exercise loss.
    pub drop_every: Option<u32>,
    sent: u32,
}

impl Loopback {
    pub fn new(latency_ticks: u32) -> Self {
        Self {
            latency_ticks,
            now: 0,
            to_server: VecDeque::new(),
            to_client: BTreeMap::new(),
            drop_every: None,
            sent: 0,
        }
    }

    fn dropped(&mut self) -> bool {
        self.sent += 1;
        self.drop_every
            .map(|n| n > 0 && self.sent.is_multiple_of(n))
            .unwrap_or(false)
    }

    pub fn client_send(&mut self, msg: &ClientMsg) {
        if self.dropped() {
            return;
        }
        let at = self.now + self.latency_ticks;
        self.to_server
            .push_back((at, Frame::new(msg.clone()).encode()));
    }

    pub fn server_send(&mut self, player: u32, msg: &ServerMsg) {
        let at = self.now + self.latency_ticks;
        self.to_client
            .entry(player)
            .or_default()
            .push_back((at, Frame::new(msg.clone()).encode()));
    }

    pub fn server_recv(&mut self) -> Vec<Result<ClientMsg, Reject>> {
        let mut out = Vec::new();
        while self
            .to_server
            .front()
            .map(|(at, _)| *at <= self.now)
            .unwrap_or(false)
        {
            let (_, text) = self.to_server.pop_front().expect("front");
            out.push(decode_frame::<ClientMsg>(&text));
        }
        out
    }

    pub fn client_recv(&mut self, player: u32) -> Vec<Result<ServerMsg, Reject>> {
        let mut out = Vec::new();
        if let Some(q) = self.to_client.get_mut(&player) {
            while q.front().map(|(at, _)| *at <= self.now).unwrap_or(false) {
                let (_, text) = q.pop_front().expect("front");
                out.push(decode_frame::<ServerMsg>(&text));
            }
        }
        out
    }
}

/// Drive one loopback tick: deliver due client frames, step the sim, send
/// snapshots and rejects back.
pub fn loopback_tick(sim: &mut AuthSim, link: &mut Loopback) -> Vec<(Command, Outcome)> {
    for frame in link.server_recv() {
        match frame {
            Ok(ClientMsg::Cmd(c)) => sim.submit(c),
            Ok(ClientMsg::Hello { player }) => {
                let tick = sim.tick;
                link.server_send(player, &ServerMsg::Welcome { tick, player });
            }
            Err(code) => {
                let _ = code;
            }
        }
    }
    let outcomes = sim.step();
    for (cmd, outcome) in &outcomes {
        match outcome {
            Outcome::Rejected(code) => link.server_send(
                cmd.player,
                &ServerMsg::Rejected {
                    player: cmd.player,
                    seq: cmd.seq,
                    code: *code,
                },
            ),
            Outcome::Hit { target, rewound_to } => link.server_send(
                cmd.player,
                &ServerMsg::Hit {
                    attacker: cmd.player,
                    target: *target,
                    rewound_to: *rewound_to,
                },
            ),
            Outcome::Applied => {}
        }
    }
    let snap = sim.snapshot();
    let ids: Vec<u32> = sim.players.keys().copied().collect();
    for id in ids {
        link.server_send(id, &snap);
    }
    link.now += 1;
    outcomes
}

// ---------------------------------------------------------------------------
// Crash-safe versioned persistence
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistPlayer {
    pub id: u32,
    pub x_cm: i32,
    pub z_cm: i32,
    pub hp: i32,
    pub reserve: u32,
    pub inventory: BTreeMap<u32, u32>,
    pub ack_seq: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PersistState {
    pub schema: String,
    pub version: u32,
    pub tick: u32,
    pub players: Vec<PersistPlayer>,
}

/// Legacy v1 layout: positions in whole metres, currency named \`gold\`,
/// inventory as a list of pairs, no ack sequence.
#[derive(Debug, Clone, Deserialize)]
struct PersistV1 {
    tick: u32,
    players: Vec<PersistV1Player>,
}

#[derive(Debug, Clone, Deserialize)]
struct PersistV1Player {
    id: u32,
    x_m: i32,
    z_m: i32,
    hp: i32,
    gold: u32,
    items: Vec<(u32, u32)>,
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut n = path.as_os_str().to_owned();
    n.push(suffix);
    PathBuf::from(n)
}

impl PersistState {
    pub fn from_sim(sim: &AuthSim) -> Self {
        Self {
            schema: PERSIST_SCHEMA.to_string(),
            version: PERSIST_VERSION,
            tick: sim.tick,
            players: sim
                .players
                .values()
                .map(|p| PersistPlayer {
                    id: p.id,
                    x_cm: p.x_cm,
                    z_cm: p.z_cm,
                    hp: p.hp,
                    reserve: p.reserve,
                    inventory: p.inventory.clone(),
                    ack_seq: p.ack_seq,
                })
                .collect(),
        }
    }

    pub fn into_sim(self) -> AuthSim {
        let mut sim = AuthSim::new();
        sim.tick = self.tick;
        for p in self.players {
            let mut q = Player::new(p.id, p.x_cm, p.z_cm);
            q.hp = p.hp;
            q.reserve = p.reserve;
            q.inventory = p.inventory;
            q.ack_seq = p.ack_seq;
            sim.add_player(q);
        }
        sim
    }
}

/// Parse any supported version and migrate it to \`PERSIST_VERSION\`.
/// Returns the state and whether a migration ran.
pub fn parse_and_migrate(bytes: &[u8]) -> Result<(PersistState, bool), String> {
    let v: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    let version = v.get("version").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
    match version {
        2 => {
            let s: PersistState = serde_json::from_value(v).map_err(|e| e.to_string())?;
            if s.schema != PERSIST_SCHEMA {
                return Err("schema".into());
            }
            Ok((s, false))
        }
        1 => {
            let old: PersistV1 = serde_json::from_value(v).map_err(|e| e.to_string())?;
            let players = old
                .players
                .into_iter()
                .map(|p| {
                    let mut inv: BTreeMap<u32, u32> = BTreeMap::new();
                    for (item, n) in p.items {
                        *inv.entry(item).or_insert(0) += n;
                    }
                    inv.retain(|_, n| *n > 0);
                    PersistPlayer {
                        id: p.id,
                        x_cm: p.x_m.saturating_mul(100),
                        z_cm: p.z_m.saturating_mul(100),
                        hp: p.hp,
                        reserve: p.gold,
                        inventory: inv,
                        ack_seq: 0,
                    }
                })
                .collect();
            Ok((
                PersistState {
                    schema: PERSIST_SCHEMA.to_string(),
                    version: PERSIST_VERSION,
                    tick: old.tick,
                    players,
                },
                true,
            ))
        }
        other => Err(format!("unsupported version {other}")),
    }
}

/// Crash-safe save: keep the last good live file as \`.bak\`, then write the
/// new state through a synced temp file and rename.
pub fn save_state(path: &Path, state: &PersistState) -> io::Result<()> {
    if let Ok(bytes) = fs::read(path) {
        if parse_and_migrate(&bytes).is_ok() {
            replace_synced(&sibling(path, ".bak"), &bytes)?;
        }
    }
    let json = serde_json::to_vec_pretty(state).map_err(io::Error::other)?;
    replace_synced(path, &json)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadSource {
    Live,
    Backup,
    Fresh,
}

/// Load live file, falling back to \`.bak\` when the live file is missing,
/// torn or corrupt (for example after a crash mid-write).
pub fn load_state(path: &Path) -> (PersistState, LoadSource, bool) {
    if let Ok(bytes) = fs::read(path) {
        if let Ok((s, migrated)) = parse_and_migrate(&bytes) {
            return (s, LoadSource::Live, migrated);
        }
    }
    if let Ok(bytes) = fs::read(sibling(path, ".bak")) {
        if let Ok((s, migrated)) = parse_and_migrate(&bytes) {
            return (s, LoadSource::Backup, migrated);
        }
    }
    (
        PersistState {
            schema: PERSIST_SCHEMA.to_string(),
            version: PERSIST_VERSION,
            tick: 0,
            players: Vec::new(),
        },
        LoadSource::Fresh,
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(label: &str) -> Self {
            static SEQ: AtomicU64 = AtomicU64::new(0);
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir()
                .join(format!("powrush-npp1-{label}-{}-{n}", std::process::id()));
            fs::create_dir_all(&dir).expect("temp dir");
            Self(dir)
        }
        fn file(&self) -> PathBuf {
            self.0.join("powrush_net_sim.json")
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn two_players() -> AuthSim {
        let mut sim = AuthSim::new();
        let mut a = Player::new(1, 0, 0);
        a.reserve = 100;
        a.inventory.insert(7, 5);
        let mut b = Player::new(2, 100, 0);
        b.reserve = 50;
        sim.add_player(a);
        sim.add_player(b);
        sim
    }

    fn cmd(player: u32, seq: u64, intent: Intent) -> Command {
        Command {
            player,
            seq,
            client_tick: 0,
            intent,
        }
    }

    #[test]
    fn npp1_wire_round_trip_and_version_refusal() {
        let c = ClientMsg::Cmd(cmd(1, 1, Intent::Move(MoveIntent { dx: 1, dz: 0 })));
        let text = Frame::new(c.clone()).encode();
        assert_eq!(decode_frame::<ClientMsg>(&text), Ok(c));
        let old = text.replace("\"v\":1", "\"v\":2");
        assert_eq!(decode_frame::<ClientMsg>(&old), Err(Reject::Proto));
        let other = text.replace(WIRE_PROTOCOL_ID, "powrush.hex.v1");
        assert_eq!(decode_frame::<ClientMsg>(&other), Err(Reject::Proto));
        assert_eq!(decode_frame::<ClientMsg>("{torn"), Err(Reject::Proto));
        let s = ServerMsg::Rejected {
            player: 1,
            seq: 3,
            code: Reject::StaleSeq,
        };
        let t = Frame::new(s.clone()).encode();
        assert!(t.contains("STALE_SEQ"));
        assert_eq!(decode_frame::<ServerMsg>(&t), Ok(s));
        let mut sim = two_players();
        sim.step();
        let snap = sim.snapshot();
        assert_eq!(
            decode_frame::<ServerMsg>(&Frame::new(snap.clone()).encode()),
            Ok(snap)
        );
    }

    #[test]
    fn npp1_fixed_tick_is_deterministic_and_order_independent() {
        let run = |reverse: bool| {
            let mut sim = two_players();
            for i in 1..=40u64 {
                let mut cs = vec![
                    cmd(1, i, Intent::Move(MoveIntent { dx: 1, dz: 1 })),
                    cmd(2, i, Intent::Move(MoveIntent { dx: -1, dz: 0 })),
                ];
                if reverse {
                    cs.reverse();
                }
                for c in cs {
                    sim.submit(c);
                }
                sim.step();
            }
            sim
        };
        let a = run(false);
        let b = run(true);
        assert_eq!(a, b);
        assert_eq!(a.tick, 40);
        // Diagonal stays under the speed cap.
        assert!(a.players[&1].x_cm <= 40 * MAX_STEP_CM);
    }

    #[test]
    fn npp1_speed_and_bad_input_are_refused() {
        let mut sim = two_players();
        sim.submit(cmd(1, 1, Intent::Move(MoveIntent { dx: 5, dz: 0 })));
        sim.submit(cmd(9, 1, Intent::Move(MoveIntent { dx: 1, dz: 0 })));
        let out = sim.step();
        assert_eq!(out[0].1, Outcome::Rejected(Reject::BadInput));
        assert_eq!(out[1].1, Outcome::Rejected(Reject::UnknownPlayer));
        assert_eq!((sim.players[&1].x_cm, sim.players[&1].z_cm), (0, 0));
        for m in [
            MoveIntent { dx: 1, dz: 0 },
            MoveIntent { dx: 1, dz: 1 },
            MoveIntent { dx: -1, dz: 1 },
        ] {
            let (sx, sz) = move_step(m).unwrap();
            assert!(dist_cm(0, 0, sx, sz) <= MAX_STEP_CM as i64);
        }
    }

    #[test]
    fn npp1_replayed_transfer_never_dupes_and_reserve_is_conserved() {
        let mut sim = two_players();
        let t = cmd(1, 1, Intent::TransferReserve { to: 2, amount: 30 });
        sim.submit(t.clone());
        assert_eq!(sim.step()[0].1, Outcome::Applied);
        sim.submit(t.clone());
        assert_eq!(sim.step()[0].1, Outcome::Rejected(Reject::StaleSeq));
        sim.submit(cmd(
            1,
            2,
            Intent::TransferItem {
                to: 2,
                item: 7,
                count: 2,
            },
        ));
        assert_eq!(sim.step()[0].1, Outcome::Applied);
        sim.submit(cmd(
            1,
            2,
            Intent::TransferItem {
                to: 2,
                item: 7,
                count: 2,
            },
        ));
        assert_eq!(sim.step()[0].1, Outcome::Rejected(Reject::StaleSeq));
        assert_eq!(sim.total_reserve(), 150);
        assert_eq!(sim.total_items(), 5);
        assert_eq!(sim.players[&2].reserve, 80);
        assert_eq!(sim.players[&2].inventory[&7], 2);
    }

    #[test]
    fn npp1_inventory_currency_range_checks() {
        let mut sim = two_players();
        sim.submit(cmd(
            1,
            1,
            Intent::TransferReserve {
                to: 2,
                amount: 1000,
            },
        ));
        sim.submit(cmd(
            1,
            2,
            Intent::TransferItem {
                to: 2,
                item: 7,
                count: 6,
            },
        ));
        sim.submit(cmd(1, 3, Intent::UseItem { item: 8 }));
        let out = sim.step();
        assert_eq!(out[0].1, Outcome::Rejected(Reject::NoReserve));
        assert_eq!(out[1].1, Outcome::Rejected(Reject::NoItem));
        assert_eq!(out[2].1, Outcome::Rejected(Reject::NoItem));
        sim.players.get_mut(&2).unwrap().x_cm = 10_000;
        sim.submit(cmd(1, 4, Intent::TransferReserve { to: 2, amount: 1 }));
        assert_eq!(sim.step()[0].1, Outcome::Rejected(Reject::Range));
        assert_eq!(sim.total_reserve(), 150);
    }

    #[test]
    fn npp1_lag_compensated_hit_and_cooldown() {
        let mut sim = two_players();
        // Target runs away along +x for 6 ticks; attacker stands still.
        for i in 1..=6u64 {
            sim.submit(cmd(2, i, Intent::Move(MoveIntent { dx: 1, dz: 0 })));
            sim.step();
        }
        // Target now at 100 + 150 = 250? 6 * 25 = 150 → 250 cm, at the edge.
        for i in 7..=9u64 {
            sim.submit(cmd(2, i, Intent::Move(MoveIntent { dx: 1, dz: 0 })));
            sim.step();
        }
        let now = sim.tick;
        let cur = sim.players[&2].x_cm;
        assert!(cur > STRIKE_RANGE_CM);
        // A strike judged at the present misses by range.
        sim.submit(cmd(
            1,
            1,
            Intent::Strike {
                target: 2,
                view_tick: now,
            },
        ));
        assert_eq!(sim.step()[0].1, Outcome::Rejected(Reject::Range));
        // Judged at the tick the attacker saw, it lands.
        sim.submit(cmd(
            1,
            2,
            Intent::Strike {
                target: 2,
                view_tick: 2,
            },
        ));
        assert_eq!(
            sim.step()[0].1,
            Outcome::Hit {
                target: 2,
                rewound_to: 2
            }
        );
        assert_eq!(sim.players[&2].hp, 90);
        // Cooldown blocks the next strike.
        sim.submit(cmd(
            1,
            3,
            Intent::Strike {
                target: 2,
                view_tick: 2,
            },
        ));
        assert_eq!(sim.step()[0].1, Outcome::Rejected(Reject::Cooldown));
        // Too old or future view ticks are refused.
        for _ in 0..STRIKE_COOLDOWN_TICKS {
            sim.step();
        }
        sim.submit(cmd(
            1,
            4,
            Intent::Strike {
                target: 2,
                view_tick: sim.tick + 5,
            },
        ));
        assert_eq!(sim.step()[0].1, Outcome::Rejected(Reject::Lag));
    }

    #[test]
    fn npp1_loopback_prediction_matches_with_latency_and_reconciles_correction() {
        let mut sim = two_players();
        let mut link = Loopback::new(3);
        let mut c = PredictedClient::new(1, 0, 0);
        for t in 0..30u32 {
            let m = if t % 3 == 0 {
                MoveIntent { dx: 0, dz: 1 }
            } else {
                MoveIntent { dx: 1, dz: 0 }
            };
            let cmd = c.predict_move(m, t);
            link.client_send(&ClientMsg::Cmd(cmd));
            loopback_tick(&mut sim, &mut link);
            for msg in link.client_recv(1) {
                if let Ok(ServerMsg::Snapshot { players, .. }) = msg {
                    if let Some(v) = players.iter().find(|p| p.id == 1) {
                        c.reconcile(v);
                    }
                }
            }
            // Prediction keeps the client ahead of the delayed server view,
            // and reconciliation never drags it off its own predicted path.
            assert_eq!((c.x_cm, c.z_cm), {
                let mut x = 0;
                let mut z = 0;
                for k in 0..=t {
                    let m = if k % 3 == 0 {
                        MoveIntent { dx: 0, dz: 1 }
                    } else {
                        MoveIntent { dx: 1, dz: 0 }
                    };
                    let (sx, sz) = move_step(m).unwrap();
                    x += sx;
                    z += sz;
                }
                (x, z)
            });
        }
        assert_eq!(c.corrections, 0);
        // Server ends behind by the latency, then catches up.
        for _ in 0..6 {
            loopback_tick(&mut sim, &mut link);
            for msg in link.client_recv(1) {
                if let Ok(ServerMsg::Snapshot { players, .. }) = msg {
                    c.reconcile(players.iter().find(|p| p.id == 1).unwrap());
                }
            }
        }
        assert_eq!(
            (c.x_cm, c.z_cm),
            (sim.players[&1].x_cm, sim.players[&1].z_cm)
        );
        assert_eq!(c.pending_len(), 0);

        // A server-side correction (for example a refused move) is reconciled.
        c.x_cm += 500;
        let v = sim.players[&1].view();
        c.reconcile(&v);
        assert_eq!((c.x_cm, c.z_cm), (v.x_cm, v.z_cm));
        assert_eq!(c.corrections, 1);
    }

    #[test]
    fn npp1_loopback_is_deterministic_across_runs() {
        let run = || {
            let mut sim = two_players();
            let mut link = Loopback::new(2);
            for t in 0..25u32 {
                link.client_send(&ClientMsg::Cmd(cmd(
                    1,
                    t as u64 + 1,
                    Intent::Move(MoveIntent { dx: 1, dz: 0 }),
                )));
                link.client_send(&ClientMsg::Cmd(cmd(
                    2,
                    t as u64 + 1,
                    Intent::Move(MoveIntent { dx: 0, dz: -1 }),
                )));
                loopback_tick(&mut sim, &mut link);
            }
            sim
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn npp1_persistence_round_trip_and_v1_migration() {
        let d = TempDir::new("rt");
        let mut sim = two_players();
        sim.tick = 12;
        sim.players.get_mut(&1).unwrap().ack_seq = 4;
        let st = PersistState::from_sim(&sim);
        save_state(&d.file(), &st).unwrap();
        let (loaded, src, migrated) = load_state(&d.file());
        assert_eq!((src, migrated), (LoadSource::Live, false));
        assert_eq!(loaded, st);
        let back = loaded.into_sim();
        assert_eq!(
            back.players,
            sim.players
                .iter()
                .map(|(k, p)| {
                    let mut q = p.clone();
                    q.history.clear();
                    (*k, q)
                })
                .collect::<BTreeMap<_, _>>()
        );

        let v1 = br#"{"version":1,"tick":7,"players":[{"id":1,"x_m":3,"z_m":-2,"hp":80,"gold":45,"items":[[7,2],[7,1],[9,0]]}]}"#;
        fs::write(d.file(), v1).unwrap();
        let (m, src, migrated) = load_state(&d.file());
        assert_eq!((src, migrated), (LoadSource::Live, true));
        assert_eq!(m.version, PERSIST_VERSION);
        let p = &m.players[0];
        assert_eq!((p.x_cm, p.z_cm, p.reserve, p.ack_seq), (300, -200, 45, 0));
        assert_eq!(p.inventory, BTreeMap::from([(7, 3)]));
        // Saving migrated state writes v2, which loads without migrating.
        save_state(&d.file(), &m).unwrap();
        assert!(!load_state(&d.file()).2);

        // Unknown future version: refused, falls back to the v2 backup.
        fs::write(d.file(), br#"{"version":99}"#).unwrap();
        assert_eq!(load_state(&d.file()).1, LoadSource::Backup);
        let d2 = TempDir::new("fresh");
        assert_eq!(load_state(&d2.file()).1, LoadSource::Fresh);
    }

    #[test]
    fn npp1_crash_mid_write_recovers_from_backup() {
        let d = TempDir::new("crash");
        let path = d.file();
        let mut sim = two_players();
        let first = PersistState::from_sim(&sim);
        save_state(&path, &first).unwrap();
        sim.tick = 5;
        sim.players.get_mut(&1).unwrap().reserve = 60;
        sim.players.get_mut(&2).unwrap().reserve = 90;
        let second = PersistState::from_sim(&sim);
        save_state(&path, &second).unwrap();
        assert!(sibling(&path, ".bak").exists());
        // Crash mid-write: live file torn, a stray temp left behind.
        fs::write(&path, b"{\"schema\":\"powrush_net_sim\",\"vers").unwrap();
        fs::write(sibling(&path, ".tmp"), b"{\"partial").unwrap();
        let (s, src, _) = load_state(&path);
        assert_eq!(src, LoadSource::Backup);
        assert_eq!(s, first);
        // Saving again must not let the torn live file replace the good backup.
        save_state(&path, &second).unwrap();
        fs::write(&path, b"torn").unwrap();
        let (s, src, _) = load_state(&path);
        assert_eq!((s, src), (first, LoadSource::Backup));
    }
}
