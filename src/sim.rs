//! Combat rules, no engine types. Units: meters, seconds.
use crate::data::*;
use serde::{Deserialize, Serialize};

pub const WIDTH: f32 = 16.0;
pub const HEIGHT: f32 = 10.0;
pub const WAVES: u32 = 20;
pub const COST: u32 = 100;
pub const CAP: usize = 5;
/// Endless maps start at this tier's strength and keep growing with the wave.
const ENDLESS_TIER: u32 = 16;
/// Keeps endless waves within what the screen and the machine can take.
const MAX_WAVE_SIZE: u32 = 400;
const SPEED: f32 = 1.5;
const SPAWN: f32 = 0.08;
const CHAIN_RADIUS: f32 = 1.5;
const CHAIN_DELAY: f32 = 0.1;
/// Out of every 10 monsters of a wave, this many (the last ones) belong to the map's family.
const FAMILY_OF_TEN: u32 = 3;
const RUNNER_SPEED: f32 = 1.6;
const RUNNER_LIFE: f32 = 0.6;
/// Share of its parent's life that each half of a splitter has.
const CHILD_LIFE: f32 = 0.4;

/// Which on-death effects a Warden's hits leave behind.
#[derive(Clone, Copy, Default, Serialize, Deserialize, Debug)]
pub struct Chains {
    pub explode: f32,
    pub proliferate: bool,
    pub shatter: bool,
    pub shock_jump: bool,
    pub bleed: bool,
    pub poison: bool,
}

/// One skill with every bonus already applied.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Attack {
    pub skill: usize,
    pub shape: Shape,
    pub kind: Damage,
    pub damage: f32,
    pub rate: f32,
    pub range: f32,
    pub projectiles: usize,
    pub crit: f32,
    pub crit_damage: f32,
    pub penetration: f32,
    pub slow: f32,
    pub ailment: f32,
    pub chains: Chains,
    #[serde(default)]
    pub cull: f32,
    #[serde(default)]
    pub knockback: f32,
    /// Multiplier on how long ground and minions last, above 1.
    #[serde(default)]
    pub duration: f32,
    /// Cast by an event instead of on cooldown; `rate` then caps how often.
    #[serde(default)]
    pub trigger: Option<Trigger>,
}

/// A Warden's combat side, built from the profile.
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Fighter {
    pub id: u32,
    pub class: Class,
    pub attacks: Vec<Attack>,
    /// Shoot elites and bosses before the leader.
    #[serde(default)]
    pub elite_first: bool,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Warden {
    pub spot: usize,
    pub fighter: Fighter,
    cooldowns: Vec<f32>,
    pub stun: f32,
    /// Seconds left of dealing less damage, attacking slower and reaching less far.
    #[serde(default)]
    pub weak: f32,
    #[serde(default)]
    pub chill: f32,
    #[serde(default)]
    pub blind: f32,
    /// Per attack: deaths counted and where the latest event waiting to be answered happened.
    #[serde(skip)]
    events: Vec<(u32, Option<(f32, f32)>)>,
}

impl Warden {
    pub fn debuffed(&self) -> bool {
        self.stun > 0. || self.weak > 0. || self.chill > 0. || self.blind > 0.
    }
}

/// Who dealt some damage: a Warden and the skill they used.
#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize, Debug)]
pub struct Source {
    pub owner: u32,
    pub skill: usize,
}

/// What one skill of one Warden has done on this map.
#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Stat {
    pub by: Source,
    pub damage: f32,
    pub kills: u32,
}

#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Enemy {
    pub distance: f32,
    pub x: f32,
    pub y: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub elite: bool,
    pub armour: f32,
    pub resist: f32,
    pub slow: f32,
    pub slow_for: f32,
    pub frozen: f32,
    /// Seconds before it can freeze again.
    #[serde(default)]
    pub thaw: f32,
    pub shock: f32,
    /// (damage per second, seconds left)
    pub bleed: (f32, f32),
    pub ignite: (f32, f32),
    pub poison: (f32, f32),
    /// Who to credit for each ailment, and for whatever a death sets off.
    #[serde(default)]
    bleed_by: Source,
    #[serde(default)]
    ignite_by: Source,
    #[serde(default)]
    poison_by: Source,
    #[serde(default)]
    by: Source,
    chains: Chains,
    hex_taken: f32,
    /// Seconds until the next ability of an elite or boss.
    stun_in: f32,
    #[serde(default)]
    pub boss: Option<Boss>,
    /// Seconds before it can be knocked back again.
    #[serde(default)]
    pub braced: f32,
    /// Total distance knockback has taken from it.
    #[serde(default)]
    pub pushed: f32,
    /// Sideways offset on the road, so a pack reads as a crowd. Drawing only.
    #[serde(default)]
    pub lane: f32,
    #[serde(default)]
    pub family: Option<Family>,
    /// Half of a splitter: worth no gold, XP or loot.
    #[serde(default)]
    pub child: bool,
}

/// Ground left by a Zone skill. Both it and minions vanish when the wave ends.
#[derive(Clone)]
pub struct Zone {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
    pub left: f32,
    tick: f32,
    pub owner: u32,
    pub attack: Attack,
    scale: f32,
    crit: f32,
}

#[derive(Clone)]
pub struct Minion {
    pub distance: f32,
    pub left: f32,
    tick: f32,
    pub owner: u32,
    pub attack: Attack,
    scale: f32,
    crit: f32,
}

const MINION_SPEED: f32 = 1.2;
const MINION_LIFE: f32 = 5.;
const MINION_REACH: f32 = 0.6;
/// Ground and minions strike this often.
const TICK: f32 = 1.0;
/// Per Warden.
const MAX_ZONES: usize = 16;
const MAX_PUSH: f32 = 3.;

#[derive(Clone, Copy)]
enum Burst {
    Hurt { damage: f32, kind: Damage, chains: Chains },
    Ignite(f32, f32),
    Bleed(f32, f32),
    Poison(f32, f32),
    Shock,
}


#[derive(Clone, Copy)]
struct Blast {
    x: f32,
    y: f32,
    delay: f32,
    what: Burst,
    by: Source,
}

#[derive(Clone, Copy)]
pub enum Effect {
    Shot { kind: Damage, from: (f32, f32), to: (f32, f32) },
    Blast { kind: Damage, at: (f32, f32) },
    Death { at: (f32, f32), elite: bool, boss: bool, child: bool },
}

#[derive(PartialEq, Eq, Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Phase {
    Build,
    Wave,
    Won,
    Lost,
}

/// The waves that can be made harder for a prize.
const OMEN_WAVES: [u32; 2] = [5, 15];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Curse {
    Life,
    Swift,
    Armour,
    Resist,
}

impl Curse {
    pub fn name(self) -> &'static str {
        ["+100% monster life", "+30% monster speed", "+100 monster armour", "+30% monster resistances"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Prize {
    Rarity,
    Quantity,
    Experience,
}

impl Prize {
    pub fn name(self) -> &'static str {
        ["+50% item rarity", "+10% item quantity", "+25% experience"][self as usize]
    }
}

/// A harder wave and what it pays.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Omen {
    pub curse: Curse,
    pub prize: Prize,
}

/// One run of one map.
#[derive(Clone, Serialize, Deserialize)]
pub struct Game {
    pub tier: u32,
    pub mods: Vec<MapMod>,
    pub gold: u32,
    pub lives: u32,
    pub wave: u32,
    pub phase: Phase,
    pub wardens: Vec<Warden>,
    pub enemies: Vec<Enemy>,
    /// Kills and elite kills of the current wave.
    pub kills: u32,
    pub elite_kills: u32,
    #[serde(default)]
    pub boss_kills: u32,
    #[serde(default)]
    pub kind: MapKind,
    #[serde(default)]
    pub layout: usize,
    #[serde(default = "default_cap")]
    pub cap: usize,
    #[serde(default)]
    boss_next: bool,
    /// A wave has been started, so leaving now counts as failing.
    #[serde(default)]
    pub started: bool,
    #[serde(skip)]
    pub effects: Vec<Effect>,
    #[serde(skip)]
    pub zones: Vec<Zone>,
    #[serde(skip)]
    pub minions: Vec<Minion>,
    #[serde(skip)]
    blasts: Vec<Blast>,
    to_spawn: u32,
    spawn_in: f32,
    elite_next: bool,
    #[serde(default)]
    spawned: u32,
    /// Seconds of combat on this map, and lives lost to it.
    #[serde(default)]
    pub time: f32,
    #[serde(default)]
    pub leaked: u32,
    #[serde(default)]
    pub stats: Vec<Stat>,
    /// The spots of this run that have special terrain.
    #[serde(default)]
    pub terrains: Vec<(usize, Terrain)>,
    #[serde(default)]
    pub family: Option<Family>,
    /// The omen accepted for wave `omen_wave`; None there means all were refused.
    #[serde(default)]
    pub omen: Option<Omen>,
    #[serde(default)]
    pub omen_wave: u32,
    seed: u64,
}

pub fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

fn default_cap() -> usize {
    CAP
}

pub fn path_length(layout: usize) -> f32 {
    LAYOUTS[layout].path.windows(2).map(|s| distance(s[0], s[1])).sum()
}

pub fn point_at(layout: usize, mut along: f32) -> (f32, f32) {
    let path = LAYOUTS[layout].path;
    for s in path.windows(2) {
        let (a, b) = (s[0], s[1]);
        let length = distance(a, b);
        if along <= length {
            let t = along / length;
            return (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        }
        along -= length;
    }
    path[path.len() - 1]
}

/// xorshift: deterministic, so speed never changes outcomes.
pub fn roll(seed: &mut u64) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 40) as f32 / (1u64 << 24) as f32
}

pub fn wave_hp(wave: u32, tier: u32) -> f32 {
    // Steep while gear is new, then the documented x1.2 so tier 30 stays reachable.
    let t = tier as i32 - 1;
    5. * 1.18f32.powi(wave as i32 - 1) * 1.75f32.powi(t.min(11)) * 1.2f32.powi((t - 11).max(0)) * (1. + 0.1 * t.min(15) as f32)
}

fn near(enemies: &[Enemy], at: (f32, f32), radius: f32) -> Vec<usize> {
    (0..enemies.len())
        .filter(|&i| enemies[i].hp > 0. && distance((enemies[i].x, enemies[i].y), at) <= radius)
        .collect()
}

/// Replaces a weaker or spent ailment, and says whether it did.
fn stronger(current: &mut (f32, f32), dps: f32, time: f32) -> bool {
    let replaces = current.1 <= 0. || dps > current.0;
    if replaces {
        *current = (dps, time);
    }
    replaces
}

impl Game {
    pub fn new(tier: u32, mods: Vec<MapMod>, seed: u64) -> Game {
        Game {
            tier, mods, gold: 200, lives: 100, wave: 0, phase: Phase::Build,
            wardens: Vec::new(), enemies: Vec::new(), kills: 0, elite_kills: 0,
            effects: Vec::new(), zones: Vec::new(), minions: Vec::new(), blasts: Vec::new(), to_spawn: 0, spawn_in: 0., elite_next: false,
            terrains: Vec::new(), spawned: 0, time: 0., leaked: 0, stats: Vec::new(), seed: seed | 1, omen: None, omen_wave: 0, boss_kills: 0, kind: MapKind::Normal, layout: 0, cap: CAP, boss_next: false, started: false, family: None,
        }
    }

    pub fn total_waves(&self) -> Option<u32> {
        (self.kind != MapKind::Endless).then_some(WAVES)
    }

    /// What the next wave holds, so it can be planned for.
    pub fn next_wave(&self) -> String {
        let wave = self.wave + 1;
        let size = self.wave_size(wave);
        let mut parts = vec![format!("{size} monsters")];
        if let Some(family) = self.family {
            let count = size / 10 * FAMILY_OF_TEN + (size % 10).saturating_sub(10 - FAMILY_OF_TEN);
            parts[0] += &format!(" ({count} {})", family.name());
        }
        if wave.is_multiple_of(5) {
            parts.push("a tough elite".into());
        }
        if self.total_waves().map_or(wave.is_multiple_of(10), |last| wave == last) {
            parts.push("a BOSS".into());
        }
        parts.join(" + ")
    }

    /// The three omens on offer before the next wave, if it takes one.
    pub fn omens(&self) -> Option<[Omen; 3]> {
        let wave = self.wave + 1;
        if self.phase != Phase::Build || !OMEN_WAVES.contains(&wave) {
            return None;
        }
        // Drawn from a copy, so it survives reloading and leaves the run's rolls alone.
        let mut seed = (self.seed ^ u64::from(wave).wrapping_mul(0x9E37_79B9_7F4A_7C15)) | 1;
        let mut curses = [Curse::Life, Curse::Swift, Curse::Armour, Curse::Resist];
        let mut prizes = [Prize::Rarity, Prize::Quantity, Prize::Experience];
        for i in 0..3 {
            curses.swap(i, i + (roll(&mut seed) * (4 - i) as f32) as usize);
            prizes.swap(i, i + (roll(&mut seed) * (3 - i) as f32) as usize);
        }
        Some(std::array::from_fn(|i| Omen { curse: curses[i], prize: prizes[i] }))
    }

    /// An offer is waiting for an answer.
    pub fn omen_pending(&self) -> bool {
        self.omens().is_some() && self.omen_wave != self.wave + 1
    }

    /// Accepts one of the offered omens, or refuses them all with None.
    pub fn choose_omen(&mut self, pick: Option<usize>) -> bool {
        let Some(offer) = self.omens() else { return false };
        self.omen = pick.and_then(|i| offer.get(i).copied());
        self.omen_wave = self.wave + 1;
        true
    }

    /// The omen on the current wave.
    pub fn omen(&self) -> Option<Omen> {
        self.omen.filter(|_| self.omen_wave == self.wave)
    }

    fn cursed(&self, curse: Curse) -> bool {
        self.omen().is_some_and(|o| o.curse == curse)
    }

    pub fn spot(&self, spot: usize) -> (f32, f32) {
        LAYOUTS[self.layout].spots[spot]
    }

    pub fn terrain(&self, spot: usize) -> Option<Terrain> {
        self.terrains.iter().find(|t| t.0 == spot).map(|t| t.1)
    }

    /// Marks two spots with two different terrains, rolled apart from the combat seed.
    pub fn mark_terrains(&mut self) {
        let mut seed = (self.seed ^ 0x9E37_79B9_7F4A_7C15) | 1;
        let mut pick = |n: usize| ((roll(&mut seed) * n as f32) as usize).min(n - 1);
        let spots = LAYOUTS[self.layout].spots.len();
        let (spot, kind) = (pick(spots), pick(3));
        let other = ((spot + 1 + pick(spots - 1)) % spots, (kind + 1 + pick(2)) % 3);
        self.terrains = vec![(spot, Terrain::ALL[kind]), (other.0, Terrain::ALL[other.1])];
    }

    fn life(&self) -> f32 {
        let tier = if self.kind == MapKind::Endless { ENDLESS_TIER } else { self.tier };
        let pinnacle = if matches!(self.kind, MapKind::Pinnacle(_)) { 1.1 } else { 1. };
        wave_hp(self.wave, tier) * pinnacle
    }

    pub fn has(&self, m: MapMod) -> bool {
        self.mods.contains(&m)
    }

    pub fn wave_size(&self, wave: u32) -> u32 {
        let base = 60 + 10 * (wave - 1);
        let size = if self.has(MapMod::Packed) { base * 13 / 10 } else { base };
        size.min(MAX_WAVE_SIZE)
    }

    /// Places a Warden from the roster, or moves them.
    pub fn place(&mut self, fighter: Fighter, spot: usize) -> bool {
        if self.phase != Phase::Build || self.wardens.iter().any(|w| w.spot == spot) {
            return false;
        }
        if let Some(w) = self.wardens.iter_mut().find(|w| w.fighter.id == fighter.id) {
            // The build depends on the spot's terrain.
            (w.spot, w.fighter) = (spot, fighter);
            return true;
        }
        if self.gold < COST || self.wardens.len() >= self.cap {
            return false;
        }
        self.gold -= COST;
        self.wardens.push(Warden { spot, fighter, cooldowns: Vec::new(), stun: 0., weak: 0., chill: 0., blind: 0., events: Vec::new() });
        true
    }

    /// Takes a Warden off the field between waves, refunding their cost.
    pub fn bench(&mut self, spot: usize) -> bool {
        let Some(i) = self.wardens.iter().position(|w| w.spot == spot) else { return false };
        if self.phase != Phase::Build {
            return false;
        }
        self.wardens.remove(i);
        self.gold += COST;
        true
    }

    pub fn start_wave(&mut self) -> bool {
        if self.phase != Phase::Build {
            return false;
        }
        self.wave += 1;
        self.started = true;
        self.phase = Phase::Wave;
        self.to_spawn = self.wave_size(self.wave);
        self.elite_next = self.wave.is_multiple_of(5);
        // The last wave ends with a boss; endless maps send one every tenth wave.
        self.boss_next = self.total_waves().map_or(self.wave.is_multiple_of(10), |last| self.wave == last);
        self.spawn_in = 0.;
        (self.kills, self.elite_kills, self.boss_kills) = (0, 0, 0);
        for w in &mut self.wardens {
            w.cooldowns = vec![0.; w.fighter.attacks.len()];
            w.events = vec![(0, None); w.fighter.attacks.len()];
            (w.stun, w.weak, w.chill, w.blind) = (0., 0., 0., 0.);
        }
        true
    }

    pub fn spawn(&mut self, along: f32, hp: f32, elite: bool) -> &mut Enemy {
        let hp = if self.has(MapMod::Sturdy) { hp * 1.4 } else { hp };
        let hp = if self.cursed(Curse::Life) { hp * 2. } else { hp };
        let armour = if self.has(MapMod::Armoured) { 40. } else { 0. } + if elite { 50. } else { 0. } + if self.cursed(Curse::Armour) { 100. } else { 0. };
        let resist = if elite { 0.2 } else { 0. } + if self.cursed(Curse::Resist) { 0.3 } else { 0. };
        self.add(Enemy { distance: along, hp, max_hp: hp, elite, armour, resist, stun_in: 3., ..Default::default() })
    }

    fn add(&mut self, mut enemy: Enemy) -> &mut Enemy {
        self.spawned = self.spawned.wrapping_add(1);
        enemy.lane = (self.spawned as f32 * 0.618).fract() - 0.5;
        (enemy.x, enemy.y) = point_at(self.layout, enemy.distance);
        self.enemies.push(enemy);
        self.enemies.last_mut().unwrap()
    }

    fn spawn_boss(&mut self) {
        let boss = match self.kind {
            MapKind::Pinnacle(i) => Boss::PINNACLE[i as usize % 3],
            _ => Boss::COMMON[((roll(&mut self.seed) * 4.) as usize).min(3)],
        };
        let life = self.life() * 10.;
        let e = self.spawn(0., life, true);
        e.boss = Some(boss);
        e.stun_in = 3.;
    }

    /// What a boss or tenth-wave elite does to the Wardens near it.
    fn ability(&mut self, boss: Option<Boss>, at: (f32, f32)) {
        for i in 0..self.wardens.len() {
            let range = if boss.is_some() { 4. } else { 3. };
            if distance(self.spot(self.wardens[i].spot), at) > range {
                continue;
            }
            let w = &mut self.wardens[i];
            match boss {
                None | Some(Boss::Jailer) => w.stun = 1.5,
                Some(Boss::Sapper) => w.weak = 4.,
                Some(Boss::Rimelord) => w.chill = 4.,
                Some(Boss::Veil) => w.blind = 4.,
                Some(Boss::DrownedKing) => (w.chill, w.blind) = (4., 4.),
                Some(Boss::AshenQueen) => (w.stun, w.weak) = (1., 4.),
                Some(Boss::FirstExile) => (w.stun, w.weak, w.chill, w.blind) = (1., 3., 3., 3.),
            }
        }
    }

    fn credit(&mut self, by: Source, damage: f32, kills: u32) {
        match self.stats.iter_mut().find(|s| s.by == by) {
            Some(s) => {
                s.damage += damage;
                s.kills += kills;
            }
            None => self.stats.push(Stat { by, damage, kills }),
        }
    }

    /// `parts` splits the credit by weight; the biggest share also takes the kill.
    fn hurt(&mut self, i: usize, amount: f32, chains: Chains, kind: Damage, parts: &[(Source, f32)]) {
        let e = &mut self.enemies[i];
        if e.hp <= 0. {
            return;
        }
        let before = e.hp;
        e.hp -= amount * (1. + e.hex_taken + if e.shock > 0. { 0.2 } else { 0. });
        e.chains = chains;
        // Overkill doesn't count.
        let dealt = before - e.hp.max(0.);
        let killed = e.hp <= 0.;
        let total: f32 = parts.iter().map(|p| p.1).sum();
        let Some(&(top, _)) = parts.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else { return };
        e.by = top;
        for &(by, weight) in parts {
            if weight > 0. {
                self.credit(by, dealt * weight / total, u32::from(killed && by == top));
            }
        }
        if killed {
            self.die(i, kind);
        }
    }

    /// Cull: finishes a wounded enemy. Bosses are immune.
    fn cull(&mut self, i: usize, share: f32, kind: Damage, by: Source) {
        let e = &mut self.enemies[i];
        if e.hp > 0. && e.boss.is_none() && e.hp < e.max_hp * share {
            let left = std::mem::take(&mut e.hp);
            e.by = by;
            self.credit(by, left, 1);
            self.die(i, kind);
        }
    }

    fn die(&mut self, i: usize, kind: Damage) {
        let e = self.enemies[i].clone();
        self.effects.push(Effect::Death { at: (e.x, e.y), elite: e.elite && e.boss.is_none(), boss: e.boss.is_some(), child: e.child });
        if !e.child {
            self.gold += 1;
            self.kills += 1;
        }
        if e.boss.is_some() {
            self.boss_kills += 1;
        } else if e.elite {
            self.elite_kills += 1;
        }
        let c = e.chains;
        let mut queue = |what, by| self.blasts.push(Blast { x: e.x, y: e.y, delay: CHAIN_DELAY, what, by });
        if c.explode > 0. {
            queue(Burst::Hurt { damage: e.max_hp * c.explode, kind, chains: c }, e.by);
        }
        if c.shatter && e.frozen > 0. {
            queue(Burst::Hurt { damage: e.max_hp * 0.15, kind: Damage::Cold, chains: c }, e.by);
        }
        if c.proliferate && e.ignite.1 > 0. {
            queue(Burst::Ignite(e.ignite.0, e.ignite.1 + 1.), e.ignite_by);
        }
        if c.bleed && e.bleed.1 > 0. {
            queue(Burst::Bleed(e.bleed.0, e.bleed.1), e.bleed_by);
        }
        if c.poison && e.poison.1 > 0. {
            queue(Burst::Poison(e.poison.0, e.poison.1), e.poison_by);
        }
        if c.shock_jump && e.shock > 0. {
            queue(Burst::Shock, e.by);
        }
        self.notice_death((e.x, e.y), (e.frozen > 0.).then_some(e.by.owner));
        if self.has(MapMod::Mending) {
            for j in near(&self.enemies, (e.x, e.y), 0.5) {
                let other = &mut self.enemies[j];
                other.hp = (other.hp + other.max_hp * 0.02).min(other.max_hp);
            }
        }
        if e.family == Some(Family::Splitters) {
            for back in [0., 0.3] {
                let hp = e.max_hp * CHILD_LIFE;
                self.add(Enemy { child: true, distance: (e.distance - back).max(0.), hp, max_hp: hp, armour: e.armour, resist: e.resist, ..Default::default() });
            }
        }
    }

    /// `froze_by` is the Warden that made the kill, if the enemy was frozen.
    fn notice_death(&mut self, at: (f32, f32), froze_by: Option<u32>) {
        for w in &mut self.wardens {
            let from = LAYOUTS[self.layout].spots[w.spot];
            for (a, event) in w.fighter.attacks.iter().zip(&mut w.events) {
                match a.trigger {
                    Some(Trigger::FrozenKill) if froze_by == Some(w.fighter.id) => event.1 = Some(at),
                    Some(Trigger::Kills(_)) if distance(from, at) <= a.range => *event = (event.0 + 1, Some(at)),
                    _ => {}
                }
            }
        }
    }

    fn notice_breach(&mut self, share: f32, at: (f32, f32)) {
        for w in &mut self.wardens {
            for (a, event) in w.fighter.attacks.iter().zip(&mut w.events) {
                if a.trigger == Some(Trigger::Breach(share)) {
                    event.1 = Some(at);
                }
            }
        }
    }

    /// A direct hit: mitigation, crit, then the damage type's ailment.
    fn strike(&mut self, i: usize, a: &Attack, scale: f32, crit: f32, owner: u32) {
        let by = Source { owner, skill: a.skill };
        let fire = if self.has(MapMod::Fireproof) && a.kind == Damage::Fire { 0.3 } else { 0. };
        let chance = roll(&mut self.seed);
        let freeze = roll(&mut self.seed) < 0.2;
        let e = &mut self.enemies[i];
        if e.hp <= 0. {
            return;
        }
        let mut amount = a.damage * scale;
        if chance < a.crit + crit {
            amount *= a.crit_damage;
        }
        amount *= 1. - if a.kind == Damage::Physical {
            let armour = e.armour * (1. - a.penetration);
            (armour / (armour + 100.)).min(0.75)
        } else {
            (e.resist + fire - a.penetration).clamp(0., 0.75)
        };
        let power = amount * (1. + a.ailment);
        match a.kind {
            Damage::Physical => {
                if stronger(&mut e.bleed, power * 0.2, 4.) {
                    e.bleed_by = by;
                }
            }
            Damage::Fire => {
                if stronger(&mut e.ignite, power * 0.3, 4.) {
                    e.ignite_by = by;
                }
            }
            Damage::Cold => {
                // Without the pause, enough cold hits would hold an enemy for ever.
                if freeze && e.thaw <= 0. {
                    (e.frozen, e.thaw) = (1., 3.);
                }
            }
            Damage::Lightning => e.shock = 3.,
            Damage::Poison => {
                // Stacks are credited to whoever added the latest.
                e.poison = (e.poison.0 * f32::from(e.poison.1 > 0.) + power * 0.1, 3.);
                e.poison_by = by;
            }
        }
        if a.slow > 0. {
            e.slow = e.slow.max(a.slow);
            e.slow_for = 1.;
        }
        if a.knockback > 0. {
            let e = &mut self.enemies[i];
            if e.boss.is_none() && e.braced <= 0. {
                // The brace and the lifetime limit stop a slowed enemy being pinned for ever.
                let push = a.knockback.min(MAX_PUSH - e.pushed).max(0.);
                e.pushed += push;
                e.distance = (e.distance - push).max(0.);
                e.braced = 2.;
                (e.x, e.y) = point_at(self.layout, e.distance);
            }
        }
        self.hurt(i, amount, a.chains, a.kind, &[(by, 1.)]);
        if a.cull > 0. {
            self.cull(i, a.cull, a.kind, by);
        }
    }

    /// `event` is where a triggered skill is cast; others aim around the Warden.
    fn attack(&mut self, w: usize, a: &Attack, scale: f32, crit: f32, event: Option<(f32, f32)>) -> bool {
        let from = self.spot(self.wardens[w].spot);
        let blind = if self.wardens[w].blind > 0. { 0.6 } else { 1. };
        let in_range = near(&self.enemies, event.unwrap_or(from), a.range * blind);
        // Elites and bosses if the Warden is set to them, then furthest along the path; ties go to the weakest.
        let elite_first = self.wardens[w].fighter.elite_first;
        let mut order = in_range.clone();
        order.sort_by(|&x, &y| {
            let (x, y) = (&self.enemies[x], &self.enemies[y]);
            (elite_first && y.elite).cmp(&(elite_first && x.elite)).then(y.distance.total_cmp(&x.distance)).then(x.hp.total_cmp(&y.hp))
        });
        if let Some(at) = event {
            order.sort_by(|&x, &y| distance((self.enemies[x].x, self.enemies[x].y), at).total_cmp(&distance((self.enemies[y].x, self.enemies[y].y), at)));
        }
        if order.is_empty() {
            return false;
        }
        let owner = self.wardens[w].fighter.id;
        if let Shape::Summon(limit) = a.shape {
            let alive = self.minions.iter().filter(|m| m.owner == owner && m.attack.skill == a.skill).count();
            let room = (limit + a.projectiles - 1).saturating_sub(alive);
            if room == 0 {
                return false;
            }
            let target = &self.enemies[order[0]];
            // Raised just ahead of the leader, so it marches into the pack.
            let at = (target.distance + 0.4).min(path_length(self.layout));
            // Extra projectiles raise extra minions, strung out so they don't stack.
            for n in 0..a.projectiles.min(room) {
                let distance = (at - 0.3 * n as f32).max(0.1);
                self.minions.push(Minion { distance, left: MINION_LIFE * a.duration.max(1.), tick: 0., owner, attack: a.clone(), scale, crit });
            }
            self.effects.push(Effect::Shot { kind: a.kind, from, to: point_at(self.layout, at) });
            return true;
        }
        for &target in order.iter().take(a.projectiles) {
            let to = (self.enemies[target].x, self.enemies[target].y);
            if let Shape::Zone(radius, life) = a.shape {
                // At the limit the Warden's own oldest patch gives way.
                if self.zones.iter().filter(|z| z.owner == owner).count() >= MAX_ZONES
                    && let Some(old) = self.zones.iter().position(|z| z.owner == owner) {
                        self.zones.remove(old);
                    }
                self.zones.push(Zone { x: to.0, y: to.1, radius, left: life * a.duration.max(1.), tick: 0., owner, attack: a.clone(), scale, crit });
                self.effects.push(Effect::Shot { kind: a.kind, from, to });
                continue;
            }
            let victims = match a.shape {
                Shape::Burst => in_range.clone(),
                Shape::Area(radius) => near(&self.enemies, to, radius),
                Shape::Jump(jumps) => {
                    let mut hit = vec![target];
                    hit.extend(near(&self.enemies, to, 2.).into_iter().filter(|&i| i != target).take(jumps));
                    hit
                }
                Shape::Projectile(pierce) => {
                    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                    let len = dx.hypot(dy).max(f32::EPSILON);
                    let on_line = in_range.iter().copied().filter(|&i| {
                        let (ex, ey) = (self.enemies[i].x - from.0, self.enemies[i].y - from.1);
                        i != target && ex * dx + ey * dy >= 0. && (ex * dy - ey * dx).abs() / len <= 0.4
                    });
                    std::iter::once(target).chain(on_line.take(pierce)).collect()
                }
                Shape::Aura(_) | Shape::Curse(_) | Shape::Zone(..) | Shape::Summon(_) => Vec::new(),
            };
            for i in victims {
                self.strike(i, a, scale, crit, owner);
            }
            self.effects.push(Effect::Shot { kind: a.kind, from, to });
            // Burst hits everything once, whatever the projectile count.
            if a.shape == Shape::Burst {
                break;
            }
        }
        true
    }

    /// Damage, speed and crit a Warden gets from auras in range. Identical auras don't stack.
    fn auras(&self, at: (f32, f32)) -> (f32, f32, f32) {
        let mut seen: Vec<(usize, f32, Buff)> = Vec::new();
        for w in &self.wardens {
            for a in &w.fighter.attacks {
                let Shape::Aura(buff) = a.shape else { continue };
                if distance(self.spot(w.spot), at) > a.range {
                    continue;
                }
                match seen.iter_mut().find(|s| s.0 == a.skill) {
                    Some(s) if s.1 < a.damage => *s = (a.skill, a.damage, buff),
                    Some(_) => {}
                    None => seen.push((a.skill, a.damage, buff)),
                }
            }
        }
        // An aura attack's `damage` holds its effect multiplier.
        seen.iter().fold((0., 0., 0.), |(d, s, c), &(_, effect, buff)| match buff {
            Buff::Damage(v) => (d + v * effect, s, c),
            Buff::Speed(v) => (d, s + v * effect, c),
            Buff::Crit(v) => (d, s, c + v * effect),
        })
    }

    fn curses(&mut self) {
        for e in &mut self.enemies {
            e.hex_taken = 0.;
        }
        for w in &self.wardens {
            if w.stun > 0. {
                continue;
            }
            for a in &w.fighter.attacks {
                let Shape::Curse(hex) = a.shape else { continue };
                for i in near(&self.enemies, LAYOUTS[self.layout].spots[w.spot], a.range) {
                    let e = &mut self.enemies[i];
                    match hex {
                        Hex::Vulnerable(v) => e.hex_taken = e.hex_taken.max(v * a.damage),
                        Hex::Exposed(v) => e.resist = e.resist.min(-v * a.damage),
                        Hex::Slow(v) => {
                            e.slow = e.slow.max((v * a.damage).min(0.75));
                            e.slow_for = e.slow_for.max(0.1);
                        }
                    }
                }
            }
        }
    }

    fn lasting(&mut self, dt: f32) {
        let mut zones = std::mem::take(&mut self.zones);
        for z in &mut zones {
            z.left -= dt;
            z.tick -= dt;
            if z.tick <= 0. {
                z.tick += TICK;
                for i in near(&self.enemies, (z.x, z.y), z.radius) {
                    self.strike(i, &z.attack, z.scale, z.crit, z.owner);
                }
            }
        }
        zones.retain(|z| z.left > 0.);
        self.zones = zones;

        let mut minions = std::mem::take(&mut self.minions);
        for m in &mut minions {
            m.left -= dt;
            m.tick -= dt;
            let at = point_at(self.layout, m.distance);
            let foes = near(&self.enemies, at, MINION_REACH);
            // A minion stands its ground while it has something to hit, and swings at three.
            if foes.is_empty() {
                m.distance -= MINION_SPEED * dt;
            } else if m.tick <= 0. {
                // Attack speed quickens the swings too.
                m.tick = TICK * (SKILLS[m.attack.skill].rate / m.attack.rate).min(1.5);
                for &i in foes.iter().take(3) {
                    self.strike(i, &m.attack, m.scale, m.crit, m.owner);
                }
            }
        }
        minions.retain(|m| m.left > 0. && m.distance > 0.);
        self.minions = minions;
    }

    pub fn step(&mut self, dt: f32) {
        self.effects.clear();
        if self.phase != Phase::Wave {
            return;
        }
        self.time += dt;

        self.spawn_in -= dt;
        while self.to_spawn > 0 && self.spawn_in <= 0. {
            let n = self.wave_size(self.wave) - self.to_spawn;
            let family = self.family.filter(|_| n % 10 >= 10 - FAMILY_OF_TEN);
            let life = if family == Some(Family::Runners) { RUNNER_LIFE } else { 1. };
            self.spawn(0., self.life() * life, false).family = family;
            self.to_spawn -= 1;
            self.spawn_in += SPAWN;
        }
        if self.to_spawn == 0 && self.elite_next {
            self.spawn(0., self.life() * 40., true);
            self.elite_next = false;
        }
        if self.to_spawn == 0 && self.boss_next {
            self.spawn_boss();
            self.boss_next = false;
        }

        self.curses();
        for i in 0..self.enemies.len() {
            let e = &mut self.enemies[i];
            let mut dot = 0.;
            let mut kind = Damage::Physical;
            let mut parts = [(Source::default(), 0.); 3];
            let effects = [(&mut e.bleed, e.bleed_by, Damage::Physical), (&mut e.ignite, e.ignite_by, Damage::Fire), (&mut e.poison, e.poison_by, Damage::Poison)];
            for (n, (effect, by, k)) in effects.into_iter().enumerate() {
                if effect.1 > 0. {
                    dot += effect.0 * dt;
                    parts[n] = (by, effect.0 * dt);
                    effect.1 -= dt;
                    kind = k;
                }
            }
            e.shock -= dt;
            if dot > 0. {
                let chains = e.chains;
                self.hurt(i, dot, chains, kind, &parts);
            }
        }

        let layout = self.layout;
        let pinnacle = matches!(self.kind, MapKind::Pinnacle(_));
        let end = path_length(layout);
        let wave_ten = self.wave.is_multiple_of(10);
        let mut abilities = Vec::new();
        let mut breaches = Vec::new();
        let breach = self.wardens.iter().flat_map(|w| &w.fighter.attacks).find_map(|a| match a.trigger {
            Some(Trigger::Breach(share)) => Some(share),
            _ => None,
        });
        let speed = SPEED * if self.cursed(Curse::Swift) { 1.3 } else { 1. };
        for e in &mut self.enemies {
            if e.hp <= 0. {
                continue;
            }
            let boss = e.boss.is_some();
            let mut slow = if e.slow_for > 0. { e.slow } else { 0. };
            // Bosses can't be frozen and shrug off most of a slow.
            if boss {
                slow = slow.min(0.3);
            }
            let was = e.distance;
            if boss || e.frozen <= 0. {
                let pace = if boss { 0.6 } else if e.family == Some(Family::Runners) { RUNNER_SPEED } else { 1. };
                e.distance += speed * pace * (1. - slow) * dt;
            }
            e.frozen -= dt;
            e.thaw -= dt;
            e.braced -= dt;
            e.slow_for -= dt;
            if e.slow_for <= 0. {
                e.slow = 0.;
            }
            (e.x, e.y) = point_at(layout, e.distance);
            if let Some(share) = breach
                && was < end * share
                && (end * share..end).contains(&e.distance) {
                    breaches.push((share, (e.x, e.y)));
                }
            if boss || (e.elite && wave_ten) {
                e.stun_in -= dt;
                if e.stun_in <= 0. {
                    e.stun_in = if boss { 6. } else { 5. };
                    abilities.push((e.boss, (e.x, e.y)));
                }
            }
            if e.distance >= end {
                // A pinnacle boss that gets through ends the attempt.
                let cost = if boss && pinnacle { self.lives } else if boss { 25 } else if e.elite { 10 } else { 1 };
                self.leaked += cost.min(self.lives);
                self.lives = self.lives.saturating_sub(cost);
            }
        }
        self.enemies.retain(|e| e.distance < end && e.hp > 0.);
        for (share, at) in breaches {
            self.notice_breach(share, at);
        }
        for (boss, at) in abilities {
            self.ability(boss, at);
        }

        for w in 0..self.wardens.len() {
            let warden = &mut self.wardens[w];
            warden.stun -= dt;
            warden.weak -= dt;
            warden.chill -= dt;
            warden.blind -= dt;
            if warden.stun > 0. {
                warden.events.iter_mut().for_each(|e| e.1 = None);
                continue;
            }
            let weak = if warden.weak > 0. { 0.6 } else { 1. };
            let chill = if warden.chill > 0. { 0.6 } else { 1. };
            let (damage, speed, crit) = self.auras(self.spot(self.wardens[w].spot));
            for n in 0..self.wardens[w].fighter.attacks.len() {
                let a = self.wardens[w].fighter.attacks[n].clone();
                if matches!(a.shape, Shape::Aura(_) | Shape::Curse(_)) {
                    continue;
                }
                self.wardens[w].cooldowns[n] -= dt;
                let ready = self.wardens[w].cooldowns[n] <= 0.;
                // An event that finds the skill still cooling down is lost: this is what stops loops.
                let event = self.wardens[w].events.get_mut(n).and_then(|e| e.1.take());
                let due = match a.trigger {
                    None => true,
                    Some(Trigger::Kills(needed)) => event.is_some() && self.wardens[w].events[n].0 >= needed,
                    Some(_) => event.is_some(),
                };
                if ready && due && self.attack(w, &a, (1. + damage) * weak, crit, event) {
                    self.wardens[w].cooldowns[n] = 1. / (a.rate * (1. + speed) * chill);
                    if let Some(e) = self.wardens[w].events.get_mut(n) {
                        e.0 = 0;
                    }
                }
            }
        }

        self.lasting(dt);

        // Blasts created while resolving get the full delay, so a chain travels visibly.
        for b in &mut self.blasts {
            b.delay -= dt;
        }
        let (due, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut self.blasts).into_iter().partition(|b| b.delay <= 0.);
        self.blasts = waiting;
        for b in due {
            let mut victims = near(&self.enemies, (b.x, b.y), CHAIN_RADIUS);
            let kind = match b.what {
                Burst::Hurt { kind, .. } => kind,
                Burst::Ignite(..) => Damage::Fire,
                Burst::Bleed(..) => Damage::Physical,
                Burst::Poison(..) => Damage::Poison,
                Burst::Shock => {
                    victims.truncate(2);
                    Damage::Lightning
                }
            };
            for i in victims {
                match b.what {
                    Burst::Hurt { damage, chains, .. } => self.hurt(i, damage, chains, kind, &[(b.by, 1.)]),
                    Burst::Ignite(dps, time) => {
                        self.enemies[i].chains.proliferate = true;
                        if stronger(&mut self.enemies[i].ignite, dps, time) {
                            self.enemies[i].ignite_by = b.by;
                        }
                    }
                    Burst::Bleed(dps, time) => {
                        if stronger(&mut self.enemies[i].bleed, dps, time) {
                            self.enemies[i].bleed_by = b.by;
                        }
                    }
                    Burst::Poison(dps, time) => {
                        self.enemies[i].chains.poison = true;
                        if stronger(&mut self.enemies[i].poison, dps, time) {
                            self.enemies[i].poison_by = b.by;
                        }
                    }
                    Burst::Shock => self.enemies[i].shock = 3.,
                }
            }
            self.effects.push(Effect::Blast { kind, at: (b.x, b.y) });
        }
        self.enemies.retain(|e| e.hp > 0.);

        if self.lives == 0 {
            self.phase = Phase::Lost;
        } else if self.to_spawn == 0 && !self.elite_next && !self.boss_next && self.enemies.is_empty() {
            self.blasts.clear();
            self.zones.clear();
            self.minions.clear();
            self.phase = if self.total_waves() == Some(self.wave) { Phase::Won } else { Phase::Build };
        }
    }
}
