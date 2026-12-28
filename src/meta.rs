//! Everything that persists between maps: roster, loot, gems, maps, saving.
use crate::data::*;
use crate::sim::{Attack, Chains, Effect, Fighter, Game, Phase, Prize, roll};
use serde::{Deserialize, Serialize};

pub const ROSTER: usize = 20;
pub const STASH: usize = 100;
pub const LEVEL_CAP: u32 = 100;
pub const GEM_CAP: u32 = 20;
/// Bumped when a save needs converting: 2 the 300-node tree, 3 the three later classes.
const VERSION: u32 = 4;
pub(crate) const SUPPORT_LEVELS: [u32; 5] = [1, 10, 25, 45, 70];

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Rarity {
    Normal,
    Magic,
    Rare,
    Unique,
}

impl Rarity {
    pub fn name(self) -> &'static str {
        ["Common", "Magic", "Rare", "Unique"][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Slot {
    Weapon,
    Armour,
    Amulet,
    Ring,
    Relic,
}

impl Slot {
    pub const ALL: [Slot; 5] = [Slot::Weapon, Slot::Armour, Slot::Amulet, Slot::Ring, Slot::Relic];
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Affix {
    Flat(f32),
    Damage(f32),
    Speed(f32),
    Range(f32),
    Crit(f32),
    Slow(f32),
    Penetration(f32),
    Explode(f32),
    Proliferate,
    Projectile,
}

impl Affix {
    pub fn modifier(self) -> Mod {
        match self {
            Affix::Flat(v) => Mod::Flat(v),
            Affix::Damage(v) => Mod::Damage(v),
            Affix::Speed(v) => Mod::Speed(v),
            Affix::Range(v) => Mod::Range(v),
            Affix::Crit(v) => Mod::Crit(v),
            Affix::Slow(v) => Mod::Slow(v),
            Affix::Penetration(v) => Mod::Penetration(v),
            Affix::Explode(v) => Mod::Explode(v),
            Affix::Proliferate => Mod::Proliferate,
            Affix::Projectile => Mod::Projectiles(1),
        }
    }
    pub fn text(self) -> String {
        let pct = |v: f32| (v * 100.).round();
        match self {
            Affix::Flat(v) => format!("+{v:.0} damage"),
            Affix::Damage(v) => format!("+{}% damage", pct(v)),
            Affix::Speed(v) => format!("+{}% speed", pct(v)),
            Affix::Range(v) => format!("+{v:.1} m range"),
            Affix::Crit(v) => format!("+{}% crit", pct(v)),
            Affix::Slow(v) => format!("{}% slow", pct(v)),
            Affix::Penetration(v) => format!("{}% pen", pct(v)),
            Affix::Explode(v) => format!("explode {}%", pct(v)),
            Affix::Proliferate => "fire spreads".into(),
            Affix::Projectile => "+1 projectile".into(),
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Item {
    pub slot: Slot,
    /// Weapons are class-locked.
    pub class: Option<Class>,
    pub rarity: Rarity,
    pub level: u32,
    pub affixes: Vec<Affix>,
    #[serde(default)]
    pub unique: Option<usize>,
    /// The one bonus added by a recipe.
    #[serde(default)]
    pub crafted: Option<Affix>,
    /// Index into BASES; items from older saves have none.
    #[serde(default)]
    pub base: Option<usize>,
}

impl Item {
    pub fn modifiers(&self) -> impl Iterator<Item = Mod> + '_ {
        let unique = self.unique.into_iter().flat_map(|u| UNIQUES[u].mods.iter().copied());
        self.affixes.iter().chain(&self.crafted).map(|a| a.modifier()).chain(self.implicit().map(|a| a.modifier())).chain(unique)
    }
    /// The bonus its base type always gives.
    pub fn implicit(&self) -> Option<Affix> {
        let (_, kind) = BASES[self.base?];
        let tier = self.level / 3;
        let scale = 1. + 0.25 * tier as f32;
        Some(match kind {
            0 => Affix::Damage(0.08 * scale),
            1 => Affix::Speed(0.05 * scale.min(3.)),
            2 => Affix::Range(0.2 * scale.min(3.)),
            3 => Affix::Crit(0.02 * scale.min(3.)),
            4 => Affix::Penetration((0.05 * scale).min(0.3)),
            5 => Affix::Slow((0.05 * scale).min(0.3)),
            _ => Affix::Flat((2. * scale).round()),
        })
    }

    /// "Cruel Signet of Haste": named after its first two bonuses.
    pub fn name(&self) -> String {
        if let Some(u) = self.unique {
            return UNIQUES[u].name.into();
        }
        let base = self.base.map_or_else(|| format!("{:?}", self.slot), |b| BASES[b].0.into());
        let word = |a: &Affix, suffix: bool| {
            let (p, q) = match a {
                Affix::Flat(_) => ("Jagged", "Edges"),
                Affix::Damage(_) => ("Cruel", "Ruin"),
                Affix::Speed(_) => ("Quick", "Haste"),
                Affix::Range(_) => ("Watchful", "the Horizon"),
                Affix::Crit(_) => ("Keen", "the Eye"),
                Affix::Slow(_) => ("Binding", "Frost"),
                Affix::Penetration(_) => ("Piercing", "Breaching"),
                Affix::Explode(_) => ("Volatile", "Embers"),
                Affix::Proliferate => ("Smouldering", "Wildfire"),
                Affix::Projectile => ("Forked", "Volleys"),
            };
            if suffix { q } else { p }
        };
        let prefix = self.affixes.first().map_or(String::new(), |a| format!("{} ", word(a, false)));
        let suffix = self.affixes.get(1).map_or(String::new(), |a| format!(" of {}", word(a, true)));
        format!("{prefix}{base}{suffix}")
    }

    /// Everything but the name.
    pub fn details(&self) -> String {
        let class = self.class.map(|c| format!("{} only, ", c.name())).unwrap_or_default();
        let mut parts: Vec<String> = self.unique.map(|u| UNIQUES[u].text.into()).into_iter().collect();
        parts.extend(self.implicit().map(|a| format!("base {}", a.text())));
        parts.extend(self.affixes.iter().map(|a| a.text()));
        parts.extend(self.crafted.map(|a| format!("crafted {}", a.text())));
        let body = if parts.is_empty() { "no bonuses".into() } else { parts.join(", ") };
        format!("{} {:?}, {class}level {}: {body}", self.rarity.name(), self.slot, self.level)
    }

    pub fn text(&self) -> String {
        format!("{} | {}", self.name(), self.details())
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug, PartialEq)]
pub enum GemKind {
    Skill(usize),
    Support(usize),
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Gem {
    pub kind: GemKind,
    pub level: u32,
    pub xp: u32,
    /// The class gem a mercenary arrived with: theirs alone, and it leaves with them.
    #[serde(default)]
    pub owner: Option<u32>,
}

impl Gem {
    pub fn new(kind: GemKind) -> Gem {
        Gem { kind, level: 1, xp: 0, owner: None }
    }
    /// What a support gem adds to the skill it is linked to, level bonus included.
    pub fn support_mods(&self) -> Vec<Mod> {
        let GemKind::Support(i) = self.kind else { return Vec::new() };
        let mut mods = SUPPORTS[i].mods.to_vec();
        if self.level > 1 {
            mods.push(Mod::Damage(0.02 * (self.level - 1) as f32));
        }
        mods
    }
    pub fn name(&self) -> String {
        match self.kind {
            GemKind::Skill(i) => format!("{} {}", SKILLS[i].name, self.level),
            GemKind::Support(i) => format!("{} {} (support)", SUPPORTS[i].name, self.level),
        }
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct SkillSlot {
    pub skill: Option<Gem>,
    pub supports: Vec<Option<Gem>>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Merc {
    pub id: u32,
    pub name: String,
    pub class: Class,
    pub rarity: Rarity,
    /// Damage gained per level, rolled once.
    pub growth: f32,
    pub traits: Vec<usize>,
    pub level: u32,
    pub xp: u32,
    pub slots: Vec<SkillSlot>,
    pub items: [Option<Item>; 5],
    pub passives: Vec<usize>,
    #[serde(default)]
    pub spec: Option<usize>,
    #[serde(default)]
    pub spec_taken: usize,
    #[serde(default)]
    pub growth_speed: f32,
    /// Target order in battle: elites and bosses first instead of the leader.
    #[serde(default)]
    pub elite_first: bool,
}

impl Merc {
    pub fn points(&self) -> u32 {
        self.level.saturating_sub((self.passives.len() + self.spec_taken) as u32)
    }
    pub fn can_take(&self, node: usize) -> bool {
        self.points() > 0
            && !self.passives.contains(&node)
            && (node == class_start(self.class) || neighbours(node).into_iter().flatten().any(|n| self.passives.contains(&n)))
    }
    pub fn open_supports(&self, slot: usize) -> usize {
        self.slots[slot].supports.len().min(SUPPORT_LEVELS.iter().filter(|&&l| self.level >= l).count())
    }
    pub fn price(&self) -> u32 {
        [100, 500, 2000][self.rarity as usize]
    }

    /// Whether a support does anything on a skill, after items change the damage type.
    pub fn fits(&self, support: usize, skill: usize) -> bool {
        let mut skill_damage = SKILLS[skill].kind;
        for m in self.items.iter().flatten().flat_map(|i| i.modifiers()) {
            if let Mod::Convert(to) = m {
                skill_damage = to;
            }
        }
        SUPPORTS[support].fits.accepts(&SKILLS[skill], skill_damage)
    }

    /// The empty socket a gem belongs in: for a support, one whose skill it fits.
    pub fn free_socket(&self, gem: GemKind) -> Option<(usize, Option<usize>)> {
        let GemKind::Support(k) = gem else {
            return self.slots.iter().position(|s| s.skill.is_none()).map(|n| (n, None));
        };
        let open = |n: usize| (0..self.open_supports(n)).find(|&i| self.slots[n].supports[i].is_none()).map(|i| (n, Some(i)));
        let fitting = |n: &usize| matches!(self.slots[*n].skill, Some(Gem { kind: GemKind::Skill(x), .. }) if self.fits(k, x));
        (0..self.slots.len()).filter(fitting).find_map(open).or_else(|| (0..self.slots.len()).find_map(open))
    }

    /// The skill slot whose trigger support does nothing: a Warden keeps one attack on cooldown.
    pub fn idle_trigger(&self) -> Option<usize> {
        let attack = |s: usize| !matches!(SKILLS[s].shape, Shape::Aura(_) | Shape::Curse(_));
        if self.spec.is_some_and(|s| attack(SPECS[s].skill)) {
            return None;
        }
        let mut first = None;
        for (n, slot) in self.slots.iter().enumerate() {
            let Some(GemKind::Skill(index)) = slot.skill.map(|g| g.kind) else { continue };
            if !attack(index) {
                continue;
            }
            self.trigger_support(n, index)?;
            first = first.or(Some(n));
        }
        first
    }

    /// The socket of the one trigger support that counts on a skill: the first that fits.
    fn trigger_support(&self, slot: usize, skill: usize) -> Option<usize> {
        self.slots[slot].supports.iter().take(self.open_supports(slot)).position(|g| {
            matches!(g, Some(Gem { kind: GemKind::Support(s), .. }) if is_trigger(*s) && self.fits(*s, skill))
        })
    }

    /// Damage per second against one target, for comparing builds in menus.
    /// Triggered skills are left out: how often they fire depends on the fight.
    pub fn dps(&self) -> f32 {
        self.fighter().attacks.iter().filter(|a| a.trigger.is_none()).map(|a| a.damage * a.rate * (1. + a.crit.min(1.) * (a.crit_damage - 1.))).sum()
    }

    /// Applies every bonus and returns what the Warden does in combat.
    pub fn fighter(&self) -> Fighter {
        self.fighter_on(None)
    }

    /// The build as it fights from a spot with this terrain.
    pub fn fighter_on(&self, terrain: Option<Terrain>) -> Fighter {
        let mut shared: Vec<Mod> = terrain.map_or(Vec::new(), |t| t.mods().to_vec());
        for &t in &self.traits {
            shared.extend_from_slice(TRAITS[t].mods);
        }
        for &node in &self.passives {
            shared.extend_from_slice(node_mod(node));
        }
        for item in self.items.iter().flatten() {
            shared.extend(item.modifiers());
        }
        if let Some(s) = self.spec {
            shared.extend(SPECS[s].nodes[..self.spec_taken].iter().flat_map(|n| n.iter().copied()));
        }
        shared.push(Mod::Speed(self.growth_speed * (self.level - 1) as f32));
        let mut attacks = Vec::new();
        let idle = self.idle_trigger();
        for (n, slot) in self.slots.iter().enumerate() {
            let Some(gem) = slot.skill else { continue };
            let GemKind::Skill(index) = gem.kind else { continue };
            let mut mods = shared.clone();
            let trigger = self.trigger_support(n, index).filter(|_| idle != Some(n));
            for (socket, support) in slot.supports.iter().take(self.open_supports(n)).enumerate() {
                let Some(support) = support else { continue };
                let GemKind::Support(s) = support.kind else { continue };
                // A second trigger, or an idle one, gives nothing at all.
                if self.fits(s, index) && (!is_trigger(s) || trigger == Some(socket)) {
                    mods.extend(support.support_mods());
                }
            }
            attacks.push(build(index, &mods, gem.level, self.growth * (self.level - 1) as f32));
        }
        if let Some(s) = self.spec {
            let level = (self.level / 5).clamp(1, GEM_CAP);
            attacks.push(build(SPECS[s].skill, &shared, level, self.growth * (self.level - 1) as f32));
        }
        Fighter { id: self.id, class: self.class, attacks, elite_first: self.elite_first }
    }
}

fn is_trigger(support: usize) -> bool {
    SUPPORTS[support].mods.iter().any(|m| matches!(m, Mod::Trigger(_)))
}

fn build(index: usize, mods: &[Mod], gem_level: u32, growth: f32) -> Attack {
    let skill = &SKILLS[index];
    let (mut inc, mut speed, mut range, mut area, mut aura, mut flat) = (growth + 0.05 * (gem_level - 1) as f32, 0., 0., 0., 0., 0.);
    let (mut pierce, mut extra) = (0, 0);
    let mut a = Attack {
        skill: index, shape: skill.shape, kind: skill.kind, damage: 0., rate: 0., range: 0., projectiles: 1,
        crit: 0.05, crit_damage: 1.5, penetration: 0., slow: 0.,
        ailment: 0., chains: Chains::default(), cull: 0., knockback: 0., duration: 1., trigger: None,
    };
    // A skill's own slow adds to the best one found elsewhere, so no bonus is wasted.
    let mut own_slow = 0.;
    for &m in skill.innate {
        if let Mod::Slow(v) = m {
            own_slow += v;
        }
    }
    for &m in skill.innate.iter().filter(|m| !matches!(m, Mod::Slow(_))).chain(mods) {
        match m {
            Mod::Damage(v) => inc += v,
            Mod::Speed(v) => speed += v,
            Mod::Range(v) => range += v,
            Mod::Area(v) => area += v,
            Mod::Pierce(n) => pierce += n,
            Mod::Projectiles(n) => extra += n,
            Mod::Crit(v) => a.crit += v,
            Mod::CritDamage(v) => a.crit_damage += v,
            Mod::Penetration(v) => a.penetration += v,
            Mod::Slow(v) => a.slow = a.slow.max(v),
            Mod::Flat(v) => flat += v,
            Mod::AuraEffect(v) => aura += v,
            Mod::Explode(v) => a.chains.explode += v,
            Mod::Proliferate => a.chains.proliferate = true,
            Mod::Shatter => a.chains.shatter = true,
            Mod::ShockJump => a.chains.shock_jump = true,
            Mod::BleedSplash => a.chains.bleed = true,
            Mod::PoisonSpread => a.chains.poison = true,
            Mod::Ailment(v) => a.ailment += v,
            Mod::Convert(to) => a.kind = to,
            Mod::Cull(v) => a.cull = a.cull.max(v),
            Mod::Knockback(v) => a.knockback = (a.knockback + v).min(2.),
            Mod::Duration(v) => a.duration += v,
            Mod::Trigger(t) => a.trigger = Some(t),
        }
    }
    a.slow = (a.slow + own_slow).min(0.75);
    a.range = (skill.range + range).max(1.);
    a.projectiles += extra;
    // A burst reaches as far as its range, so area widens that.
    if a.shape == Shape::Burst {
        a.range *= (1. + area).max(0.3);
    }
    a.shape = match a.shape {
        Shape::Area(r) => Shape::Area(r * (1. + area).max(0.3)),
        Shape::Zone(r, t) => Shape::Zone(r * (1. + area).max(0.3), t),
        Shape::Summon(n) => Shape::Summon(n),
        Shape::Projectile(n) => Shape::Projectile(n + pierce),
        Shape::Jump(n) => Shape::Jump(n + pierce),
        other => other,
    };
    if matches!(a.shape, Shape::Aura(_) | Shape::Curse(_)) {
        // For auras and curses, damage is the effect multiplier.
        a.damage = 1. + aura + 0.03 * (gem_level - 1) as f32;
    } else {
        a.damage = (skill.damage + flat) * (1. + inc).max(0.1);
        a.rate = skill.rate * (1. + speed).max(0.2);
    }
    a
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Map {
    pub tier: u32,
    pub mods: Vec<MapMod>,
    #[serde(default)]
    pub kind: MapKind,
    #[serde(default)]
    pub family: Option<Family>,
}

impl Map {
    pub fn text(&self) -> String {
        let mut mods: Vec<_> = self.mods.iter().map(|m| m.name()).collect();
        mods.extend(self.family.map(Family::name));
        let name = match self.kind {
            MapKind::Pinnacle(i) => format!("Pinnacle: {}", LAYOUTS[NORMAL_LAYOUTS + i as usize].name),
            _ => format!("Tier {}", self.tier),
        };
        format!("{name}{}{}", if mods.is_empty() { "" } else { ": " }, mods.join(", "))
    }
}

/// What swapping the `old` bonuses for the `new` ones gains and loses, net per kind.
pub fn difference(old: &[Mod], new: &[Mod]) -> (Vec<Mod>, Vec<Mod>) {
    let mut net: Vec<(Mod, f32)> = Vec::new();
    for (mods, sign) in [(new, 1.), (old, -1.)] {
        for &m in mods {
            let (kind, amount) = split(m);
            match net.iter_mut().find(|(k, _)| *k == kind) {
                Some(entry) => entry.1 += sign * amount,
                None => net.push((kind, sign * amount)),
            }
        }
    }
    let side = |sign: f32| net.iter().filter(|(_, v)| v * sign > 0.001).map(|&(k, v)| join(k, v * sign)).collect();
    (side(1.), side(-1.))
}

/// A bonus as its kind and size; the ones that are only on or off count as 1.
fn split(m: Mod) -> (Mod, f32) {
    use Mod::*;
    match m {
        Damage(v) => (Damage(0.), v),
        Speed(v) => (Speed(0.), v),
        Range(v) => (Range(0.), v),
        Area(v) => (Area(0.), v),
        Pierce(n) => (Pierce(0), n as f32),
        Projectiles(n) => (Projectiles(0), n as f32),
        Crit(v) => (Crit(0.), v),
        CritDamage(v) => (CritDamage(0.), v),
        Penetration(v) => (Penetration(0.), v),
        Slow(v) => (Slow(0.), v),
        Flat(v) => (Flat(0.), v),
        AuraEffect(v) => (AuraEffect(0.), v),
        Explode(v) => (Explode(0.), v),
        Ailment(v) => (Ailment(0.), v),
        Cull(v) => (Cull(0.), v),
        Knockback(v) => (Knockback(0.), v),
        Duration(v) => (Duration(0.), v),
        flag @ (Proliferate | Shatter | ShockJump | BleedSplash | PoisonSpread | Convert(_) | Trigger(_)) => (flag, 1.),
    }
}

fn join(kind: Mod, v: f32) -> Mod {
    use Mod::*;
    match kind {
        Damage(_) => Damage(v),
        Speed(_) => Speed(v),
        Range(_) => Range(v),
        Area(_) => Area(v),
        Pierce(_) => Pierce(v.round() as usize),
        Projectiles(_) => Projectiles(v.round() as usize),
        Crit(_) => Crit(v),
        CritDamage(_) => CritDamage(v),
        Penetration(_) => Penetration(v),
        Slow(_) => Slow(v),
        Flat(_) => Flat(v),
        AuraEffect(_) => AuraEffect(v),
        Explode(_) => Explode(v),
        Ailment(_) => Ailment(v),
        Cull(_) => Cull(v),
        Knockback(_) => Knockback(v),
        Duration(_) => Duration(v),
        flag => flag,
    }
}

/// Tier 1 gear fits a new hire; after that three levels per tier.
pub fn required_level(tier: u32) -> u32 {
    ((tier - 1) * 3).max(1)
}

/// Something that fell from a kill. It is only kept if the wave ends.
#[derive(Clone)]
pub enum Loot {
    Item(Item),
    Gem(GemKind),
    Map(Map),
    Component(usize),
    Orb(usize),
    /// Already granted; kept only to be named in the wave report.
    Note(String),
}

/// A drop worth showing on the ground this step.
#[derive(Clone)]
pub struct Drop {
    pub at: (f32, f32),
    /// None for gems, maps, components and orbs.
    pub rarity: Option<Rarity>,
    pub slot: Option<Slot>,
    pub name: String,
}

/// What a finished wave gave, for the battle screen.
#[derive(Default)]
pub struct Report {
    pub items: usize,
    pub gems: usize,
    pub maps: usize,
    pub levels: u32,
    /// Rare finds worth naming.
    pub finds: Vec<String>,
}

/// What the current map has given so far, for its results screen.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Tally {
    pub items: Vec<Item>,
    pub gems: usize,
    pub maps: usize,
    pub levels: u32,
    pub kills: u32,
    pub coin_before: u32,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub seed: u64,
    pub next_id: u32,
    pub coin: u32,
    pub shards: u32,
    pub roster: Vec<Merc>,
    pub recruits: Vec<Merc>,
    pub stash: Vec<Item>,
    pub gems: Vec<Gem>,
    pub maps: Vec<Map>,
    /// Items below this rarity are salvaged on pickup.
    pub filter: Rarity,
    pub best_tier: u32,
    /// The map being played, saved between waves.
    pub run: Option<Game>,
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub components: [u32; 5],
    #[serde(default)]
    pub orbs: [u32; 3],
    #[serde(default = "crate::craft::starting_recipes")]
    pub recipes: Vec<usize>,
    /// Keys to the endless map.
    #[serde(default)]
    pub keys: u32,
    #[serde(default)]
    pub commander: [u8; 9],
    #[serde(default)]
    pub best_wave: u32,
    #[serde(default)]
    pub pinnacle_wins: u32,
    #[serde(default)]
    pub tally: Tally,
    #[serde(default)]
    pub muted: bool,
    /// Start the next wave by itself.
    #[serde(default)]
    pub auto: bool,
    /// Step of the tutorial being shown. Absent in older saves, so veterans aren't interrupted.
    #[serde(default)]
    pub tutorial: Option<u8>,
    /// Loot on the ground, granted when the wave ends.
    #[serde(skip)]
    pub pending: Vec<Loot>,
    /// What fell during the last step.
    #[serde(skip)]
    pub drops: Vec<Drop>,
}

const NAMES: [&str; 20] = [
    "Ash", "Brann", "Cyra", "Dain", "Edda", "Fenn", "Garr", "Hild", "Ivo", "Jora",
    "Kael", "Lune", "Mor", "Nyx", "Orrin", "Pike", "Quill", "Rook", "Sable", "Tarn",
];

/// Gravecaller and Trapper are gone: their Wardens keep level and gear, and get their points back.
fn retire_classes(p: &mut Profile, text: &str) -> Option<()> {
    let old: serde_json::Value = serde_json::from_str(text).ok()?;
    for (m, o) in p.roster.iter_mut().zip(old["roster"].as_array()?) {
        if matches!(o["class"].as_str(), Some("Grave" | "Trapper")) {
            m.passives.clear();
        }
        // Their six paths sat between Warrior's and Templar's.
        m.spec = match m.spec {
            Some(s @ 0..9) => Some(s),
            Some(s @ 15..18) => Some(s - 6),
            _ => None,
        };
        if m.spec.is_none() {
            m.spec_taken = 0;
        }
    }
    Some(())
}

impl Profile {
    pub fn new(seed: u64) -> Profile {
        let mut p = Profile {
            seed: seed | 1, next_id: 0, coin: 200, shards: 0, roster: Vec::new(), recruits: Vec::new(),
            stash: Vec::new(), gems: Vec::new(), maps: Vec::new(), filter: Rarity::Normal, best_tier: 0, run: None, version: VERSION, components: [0; 5], orbs: [0; 3],
            recipes: crate::craft::starting_recipes(), keys: 0, commander: [0; 9], best_wave: 0, pinnacle_wins: 0, tally: Tally::default(), muted: false, auto: false, tutorial: Some(0), pending: Vec::new(), drops: Vec::new(),
        };
        for class in Class::ALL {
            let mut m = p.merc(class, Rarity::Normal, 1);
            m.traits.clear();
            p.roster.push(m);
        }
        p.gems.extend([0, 1, 9, 25].map(|i| Gem::new(GemKind::Support(i))));
        p.gems.extend([11, 13, 27, 28].map(|i| Gem::new(GemKind::Skill(i))));
        p.refresh_recruits();
        p
    }

    fn random(&mut self, n: usize) -> usize {
        ((roll(&mut self.seed) * n as f32) as usize).min(n - 1)
    }
    fn chance(&mut self, p: f32) -> bool {
        roll(&mut self.seed) < p
    }

    fn merc(&mut self, class: Class, rarity: Rarity, level: u32) -> Merc {
        self.next_id += 1;
        let traits_wanted = rarity as usize + 1;
        let mut traits = Vec::new();
        while traits.len() < traits_wanted {
            let t = self.random(TRAITS.len());
            if !traits.contains(&t) {
                traits.push(t);
            }
        }
        // Usually 2 skill slots.
        let skills = match self.random(10) { 0 | 1 => 1, 2..=7 => 2, _ => 3 };
        let mut slots: Vec<SkillSlot> = (0..skills)
            .map(|_| {
                let n = 2 + self.random(4).min(3) + usize::from(skills == 1);
                SkillSlot { skill: None, supports: vec![None; n.min(5)] }
            })
            .collect();
        let mut gem = Gem::new(GemKind::Skill(class.starting_skill()));
        gem.owner = Some(self.next_id);
        slots[0].skill = Some(gem);
        let name = NAMES[self.random(NAMES.len())].to_string();
        Merc {
            id: self.next_id, name, class, rarity,
            growth: 0.01 + roll(&mut self.seed) * 0.02 + 0.005 * rarity as u32 as f32,
            traits, level, xp: 0, slots, items: Default::default(), passives: Vec::new(), spec: None, spec_taken: 0,
            growth_speed: roll(&mut self.seed) * 0.006,
            elite_first: false,
        }
    }

    pub fn refresh_recruits(&mut self) {
        let average = self.roster.iter().map(|m| m.level).sum::<u32>() / self.roster.len().max(1) as u32;
        let level = average.saturating_sub(2).max(1);
        let luck = 8 * self.commander[6] as usize;
        self.recruits = (0..5)
            .map(|_| {
                let class = Class::ALL[self.random(Class::ALL.len())];
                let rarity = match self.random(100) + luck { 0..=69 => Rarity::Normal, 70..=94 => Rarity::Magic, _ => Rarity::Rare };
                self.merc(class, rarity, level)
            })
            .collect();
    }

    pub fn hire(&mut self, i: usize) -> bool {
        let Some(m) = self.recruits.get(i) else { return false };
        if self.roster.len() >= ROSTER || self.coin < m.price() {
            return false;
        }
        self.coin -= m.price();
        let m = self.recruits.remove(i);
        self.roster.push(m);
        true
    }

    /// Items and gems come back; level and passives are lost.
    pub fn dismiss(&mut self, i: usize) -> bool {
        if self.roster.len() <= 1 || self.run.is_some() || i >= self.roster.len() {
            return false;
        }
        let m = self.roster.remove(i);
        self.stash.extend(m.items.into_iter().flatten());
        for slot in m.slots {
            self.gems.extend(slot.supports.into_iter().flatten());
            self.gems.extend(slot.skill);
        }
        self.gems.retain(|g| g.owner != Some(m.id));
        true
    }

    pub fn equip(&mut self, merc: usize, item: usize) -> bool {
        let (Some(m), Some(it)) = (self.roster.get_mut(merc), self.stash.get(item)) else { return false };
        if it.level > m.level || it.class.is_some_and(|c| c != m.class) {
            return false;
        }
        let it = self.stash.remove(item);
        let slot = it.slot as usize;
        if let Some(old) = m.items[slot].replace(it) {
            self.stash.push(old);
        }
        true
    }

    pub fn unequip(&mut self, merc: usize, slot: usize) {
        if let Some(item) = self.roster[merc].items[slot].take() {
            self.stash.push(item);
        }
    }

    pub fn salvage(&mut self, item: usize) {
        if item < self.stash.len() {
            let it = self.stash.remove(item);
            self.shards += 1 + it.affixes.len() as u32;
        }
    }

    /// Salvages every stashed item below `keep`.
    pub fn salvage_below(&mut self, keep: Rarity) {
        for i in (0..self.stash.len()).rev() {
            if self.stash[i].rarity < keep {
                self.salvage(i);
            }
        }
    }

    pub fn salvage_gem(&mut self, gem: usize) {
        if gem < self.gems.len() {
            self.gems.remove(gem);
            self.shards += 1;
        }
    }

    /// Puts a gem from the bag into a skill slot (`support` is None) or a support socket.
    pub fn socket(&mut self, merc: usize, slot: usize, support: Option<usize>, gem: usize) -> bool {
        let Some(g) = self.gems.get(gem).copied() else { return false };
        let m = &mut self.roster[merc];
        if g.owner.is_some_and(|owner| owner != m.id) {
            return false;
        }
        let target = match (support, g.kind) {
            (None, GemKind::Skill(_)) => &mut m.slots[slot].skill,
            (Some(s), GemKind::Support(_)) if s < m.open_supports(slot) => &mut m.slots[slot].supports[s],
            _ => return false,
        };
        let old = target.replace(g);
        self.gems.remove(gem);
        self.gems.extend(old);
        true
    }

    pub fn unsocket(&mut self, merc: usize, slot: usize, support: Option<usize>) {
        let s = &mut self.roster[merc].slots[slot];
        let gem = match support {
            None => s.skill.take(),
            Some(i) => s.supports[i].take(),
        };
        self.gems.extend(gem);
    }

    pub fn take_passive(&mut self, merc: usize, node: usize) -> bool {
        let m = &mut self.roster[merc];
        let ok = m.can_take(node);
        if ok {
            m.passives.push(node);
        }
        ok
    }

    pub fn respec(&mut self, merc: usize) {
        self.roster[merc].passives.clear();
    }

    pub fn rank(&self, node: usize) -> u32 {
        self.commander[node] as u32
    }

    pub fn stash_limit(&self) -> usize {
        STASH + 50 * self.rank(7) as usize
    }

    /// Starts `maps[i]`, or the free tier 1 map when `i` is None. The map is consumed.
    pub fn start_map(&mut self, i: Option<usize>) -> bool {
        if self.run.is_some() {
            return false;
        }
        let map = match i {
            Some(i) if i < self.maps.len() => self.maps.remove(i),
            Some(_) => return false,
            None => Map { tier: 1, mods: Vec::new(), kind: MapKind::Normal, family: None },
        };
        self.begin(map.tier, map.mods, map.kind);
        if let Some(game) = &mut self.run {
            game.family = map.family;
        }
        true
    }

    /// The endless map costs a key.
    pub fn start_endless(&mut self) -> bool {
        if self.run.is_some() || self.keys == 0 {
            return false;
        }
        self.keys -= 1;
        self.begin(16, Vec::new(), MapKind::Endless);
        true
    }

    fn begin(&mut self, tier: u32, mods: Vec<MapMod>, kind: MapKind) {
        self.seed = self.seed.wrapping_mul(0x2545F4914F6CDD1D) | 1;
        let mut game = Game::new(tier, mods, self.seed);
        game.kind = kind;
        game.layout = match kind {
            MapKind::Pinnacle(i) => NORMAL_LAYOUTS + i as usize % 3,
            MapKind::Endless => 0,
            MapKind::Normal => self.random(NORMAL_LAYOUTS),
        };
        game.cap += self.rank(0) as usize;
        game.gold += 50 * self.rank(1);
        game.lives += 20 * self.rank(2);
        game.mark_terrains();
        self.run = Some(game);
        self.tally = Tally { coin_before: self.coin, ..Tally::default() };
    }

    pub fn place(&mut self, merc: usize, spot: usize) -> bool {
        let terrain = self.run.as_ref().and_then(|g| g.terrain(spot));
        let fighter = self.roster[merc].fighter_on(terrain);
        self.run.as_mut().is_some_and(|g| g.place(fighter, spot))
    }

    /// Benches the Warden if they already stand on `spot`.
    pub fn bench(&mut self, merc: usize, spot: usize) -> bool {
        let id = self.roster[merc].id;
        self.run.as_mut().is_some_and(|g| g.wardens.iter().any(|w| w.spot == spot && w.fighter.id == id) && g.bench(spot))
    }

    /// Refreshes placed Wardens with their latest build, then starts the wave.
    pub fn start_wave(&mut self) -> bool {
        let Some(game) = self.run.as_mut() else { return false };
        let terrains = game.terrains.clone();
        for w in &mut game.wardens {
            if let Some(m) = self.roster.iter().find(|m| m.id == w.fighter.id) {
                w.fighter = m.fighter_on(terrains.iter().find(|t| t.0 == w.spot).map(|t| t.1));
            }
        }
        game.start_wave()
    }

    /// Advances the run; on the step a wave ends it hands out XP and loot.
    pub fn step(&mut self, dt: f32) -> Option<Report> {
        let game = self.run.as_mut()?;
        if game.phase != Phase::Wave {
            return None;
        }
        game.step(dt);
        let deaths: Vec<_> = game.effects.iter().filter_map(|e| match *e {
            Effect::Death { at, elite, boss, child: false } => Some((at, elite, boss)),
            _ => None,
        }).collect();
        let done = game.phase != Phase::Wave;
        self.drops.clear();
        for (at, elite, boss) in deaths {
            self.drop_loot(at, elite, boss);
        }
        done.then(|| self.reward())
    }

    /// The tier loot rolls at, the number of map modifiers and the map kind.
    fn loot_tier(&self) -> (u32, u32, MapKind) {
        let game = self.run.as_ref().unwrap();
        let tier = if game.kind == MapKind::Endless { game.tier + game.wave / 10 } else { game.tier };
        (tier, game.mods.len() as u32, game.kind)
    }

    fn prize(&self, prize: Prize) -> bool {
        self.run.as_ref().and_then(|g| g.omen()).is_some_and(|o| o.prize == prize)
    }

    fn drop_loot(&mut self, at: (f32, f32), elite: bool, boss: bool) {
        let (tier, mods, kind) = self.loot_tier();
        let quantity = 1. + 0.2 * mods as f32;
        let loot = quantity * (1. + 0.1 * self.rank(3) as f32);
        if boss {
            return self.boss_loot(at, tier, kind, mods);
        }
        let items = if self.prize(Prize::Quantity) { 1.1 } else { 1. };
        if self.chance(0.01 * loot * items) || elite {
            let item = self.roll_item(tier, if elite { Rarity::Magic } else { Rarity::Normal }, mods);
            self.fall(at, Loot::Item(item));
        }
        if self.chance(0.003 * quantity) {
            let gem = if self.chance(0.35) { GemKind::Skill(DROPPABLE[self.random(DROPPABLE.len())]) } else { GemKind::Support(self.random(SUPPORTS.len())) };
            self.fall(at, Loot::Gem(gem));
        }
        if self.chance(0.001 * quantity * (1. + 0.25 * self.rank(4) as f32)) && kind == MapKind::Normal {
            let up = u32::from(self.chance(0.2));
            let map = self.roll_map((tier + up).min(30));
            self.fall(at, Loot::Map(map));
        }
        if self.chance(0.004 * quantity) {
            let part = self.random(5);
            self.fall(at, Loot::Component(part));
        }
        if self.chance(0.0005 * quantity) {
            let orb = self.random(3);
            self.fall(at, Loot::Orb(orb));
        }
    }

    /// Puts a drop on the ground, and shows it unless it will be filtered away.
    fn fall(&mut self, at: (f32, f32), loot: Loot) {
        let (rarity, slot, name) = match &loot {
            Loot::Item(i) => (Some(i.rarity), Some(i.slot), i.name()),
            Loot::Gem(g) => (None, None, Gem::new(*g).name()),
            Loot::Map(m) => (None, None, format!("Tier {} map", m.tier)),
            Loot::Component(c) => (None, None, crate::craft::COMPONENTS[*c].into()),
            Loot::Orb(o) => (None, None, format!("{} orb", crate::craft::ORBS[*o])),
            Loot::Note(n) => (None, None, n.clone()),
        };
        if rarity.is_none_or(|r| r >= self.filter) {
            self.drops.push(Drop { at, rarity, slot, name });
        }
        self.pending.push(loot);
    }

    fn collect(&mut self, report: &mut Report) {
        for loot in std::mem::take(&mut self.pending) {
            match loot {
                Loot::Item(item) => self.stow(item, report),
                Loot::Gem(kind) => {
                    if self.gems.len() < STASH {
                        self.gems.push(Gem::new(kind));
                        report.gems += 1;
                    }
                }
                Loot::Map(map) => {
                    if let MapKind::Pinnacle(_) = map.kind {
                        report.finds.push("a pinnacle map".into());
                    } else {
                        report.maps += 1;
                    }
                    self.maps.push(map);
                }
                Loot::Component(c) => self.components[c] += 1,
                Loot::Note(n) => report.finds.push(n),
                Loot::Orb(o) => {
                    self.orbs[o] += 1;
                    report.finds.push("an orb".into());
                }
            }
        }
    }

    fn reward(&mut self) -> Report {
        let game = self.run.as_ref().unwrap();
        let (kind, wave, phase) = (game.kind, game.wave, game.phase);
        let (kills, elites, bosses) = (game.kills, game.elite_kills, game.boss_kills);
        let tier = if kind == MapKind::Endless { game.tier + wave / 10 } else { game.tier };
        let fielded: Vec<u32> = game.wardens.iter().map(|w| w.fighter.id).collect();
        let mut report = Report::default();

        let xp = (kills + 49 * elites + 199 * bosses) * tier * (10 + self.rank(8)) / 10;
        let xp = if self.prize(Prize::Experience) { xp * 5 / 4 } else { xp };
        for m in self.roster.iter_mut().filter(|m| fielded.contains(&m.id)) {
            m.xp += xp;
            while m.level < LEVEL_CAP && m.xp >= 200 * m.level {
                m.xp -= 200 * m.level;
                m.level += 1;
                report.levels += 1;
            }
            for slot in &mut m.slots {
                for gem in slot.skill.iter_mut().chain(slot.supports.iter_mut().flatten()) {
                    gem.xp += xp;
                    while gem.level < GEM_CAP && gem.xp >= 150 * gem.level {
                        gem.xp -= 150 * gem.level;
                        gem.level += 1;
                    }
                }
            }
        }
        self.collect(&mut report);

        let coin = |base: u32, rank: u32| base * (5 + rank) / 5;
        match phase {
            Phase::Won => {
                if let MapKind::Pinnacle(i) = kind {
                    self.coin += coin(500 * tier, self.rank(5));
                    self.pinnacle_wins += 1;
                    let item = self.unique(PINNACLE_UNIQUES + i as usize % 3, tier);
                    report.finds.push(UNIQUES[PINNACLE_UNIQUES + i as usize % 3].name.into());
                    // A pinnacle prize ignores the filter and a full stash.
                    self.tally.items.push(item.clone());
                    self.stash.push(item);
                    report.items += 1;
                } else {
                    self.coin += coin(100 * tier, self.rank(5));
                    self.best_tier = self.best_tier.max(tier);
                    // Winning always gives a way forward.
                    let map = self.roll_map((tier + 1).min(30));
                    self.maps.push(map);
                    report.maps += 1;
                }
                self.refresh_recruits();
            }
            Phase::Lost => {
                if kind == MapKind::Endless {
                    self.best_wave = self.best_wave.max(wave - 1);
                } else {
                    self.penalise(&fielded);
                }
                self.refresh_recruits();
            }
            _ => {}
        }
        self.tally.gems += report.gems;
        self.tally.maps += report.maps;
        self.tally.levels += report.levels;
        self.tally.kills += kills;
        // Pinnacle maps are never crowded out by ordinary ones.
        self.maps.sort_by_key(|m| (!matches!(m.kind, MapKind::Pinnacle(_)), std::cmp::Reverse(m.tier)));
        self.maps.truncate(30);
        report
    }

    fn stow(&mut self, item: Item, report: &mut Report) {
        // Uniques are never lost to a full stash.
        let full = self.stash.len() >= self.stash_limit() && item.rarity != Rarity::Unique;
        if item.rarity < self.filter || full {
            let note = "nothing more: the stash is full";
            if full && item.rarity == Rarity::Rare && !report.finds.iter().any(|f| f == note) {
                report.finds.push(note.into());
            }
            self.shards += 1 + item.affixes.len() as u32;
            return;
        }
        if let Some(u) = item.unique {
            report.finds.push(UNIQUES[u].name.into());
        }
        self.tally.items.push(item.clone());
        self.stash.push(item);
        report.items += 1;
    }

    fn boss_loot(&mut self, at: (f32, f32), tier: u32, kind: MapKind, mods: u32) {
        // A boss always showers: two items, one of them at least Rare.
        for floor in [if self.chance(0.1) { Rarity::Unique } else { Rarity::Rare }, Rarity::Magic] {
            let item = self.roll_item(tier, floor, mods);
            self.fall(at, Loot::Item(item));
        }
        let orb = self.random(3);
        self.fall(at, Loot::Orb(orb));
        if self.chance(0.25) {
            let unknown: Vec<usize> = (0..crate::craft::RECIPES.len()).filter(|r| !self.recipes.contains(r)).collect();
            if !unknown.is_empty() {
                let recipe = unknown[self.random(unknown.len())];
                // Recipes and keys are knowledge, not loot: kept at once.
                self.recipes.push(recipe);
                self.fall(at, Loot::Note(format!("{} recipe", crate::craft::RECIPES[recipe].name)));
            }
        }
        if tier >= 10 && self.chance(0.2) {
            self.keys += 1;
            self.fall(at, Loot::Note("Endless key".into()));
        }
        if tier >= 16 && kind == MapKind::Normal && self.chance(0.15) {
            let which = self.random(3) as u8;
            self.fall(at, Loot::Map(Map { tier: 30, mods: Vec::new(), kind: MapKind::Pinnacle(which), family: None }));
        }
    }

    /// Failing costs a tenth of level progress and of coin.
    fn penalise(&mut self, fielded: &[u32]) {
        for m in self.roster.iter_mut().filter(|m| fielded.contains(&m.id)) {
            m.xp -= m.xp / 10;
        }
        self.coin -= self.coin / 10;
    }

    /// Leaves the current map. Unfinished maps count as failed.
    pub fn leave_map(&mut self) {
        let Some(game) = self.run.take() else { return };
        // Whatever still lies on the ground stays there.
        self.pending.clear();
        self.drops.clear();
        if matches!(game.phase, Phase::Build | Phase::Wave) && game.started {
            if game.kind == MapKind::Endless {
                self.best_wave = self.best_wave.max(game.wave - u32::from(game.phase == Phase::Wave));
            } else {
                let fielded: Vec<u32> = game.wardens.iter().map(|w| w.fighter.id).collect();
                self.penalise(&fielded);
            }
        }
    }

    pub(crate) fn roll_map(&mut self, tier: u32) -> Map {
        let count = match self.random(10) { 0..=4 => 0, 5..=7 => 1, 8 => 2, _ => 3 };
        let mut mods = Vec::new();
        while mods.len() < count {
            let m = MapMod::ALL[self.random(MapMod::ALL.len())];
            if !mods.contains(&m) {
                mods.push(m);
            }
        }
        let family = [None, Some(Family::Runners), Some(Family::Splitters)][self.random(3)];
        Map { tier, mods, kind: MapKind::Normal, family }
    }

    pub(crate) fn unique(&mut self, unique: usize, tier: u32) -> Item {
        let slot = Slot::ALL[UNIQUES[unique].slot];
        let class = (slot == Slot::Weapon).then(|| Class::ALL[self.random(Class::ALL.len())]);
        let affixes = self.affixes(slot, tier, 2, Vec::new());
        let base = Some(slot as usize * 3 + self.random(3));
        Item { slot, class, rarity: Rarity::Unique, level: required_level(tier), affixes, unique: Some(unique), crafted: None, base }
    }

    /// Adds random affixes to `have` until there are `count`.
    pub(crate) fn affixes(&mut self, slot: Slot, tier: u32, count: usize, mut have: Vec<Affix>) -> Vec<Affix> {
        // +50% of the base range per tier above the first.
        let scale = 1. + 0.5 * (tier - 1) as f32;
        let special = matches!(slot, Slot::Ring | Slot::Relic);
        while have.len() < count {
            let r = roll(&mut self.seed);
            let span = |lo: f32, hi: f32| lo + (hi - lo) * r;
            let a = match self.random(if special { 10 } else { 7 }) {
                0 => Affix::Flat((span(2., 6.) * scale).round()),
                1 => Affix::Damage(span(0.1, 0.3) * scale),
                2 => Affix::Speed(span(0.05, 0.15) * scale.min(4.)),
                3 => Affix::Range(span(0.25, 0.75) * scale.min(3.)),
                4 => Affix::Crit(span(0.03, 0.08) * scale.min(4.)),
                5 => Affix::Slow((span(0.05, 0.1) * scale).min(0.5)),
                6 => Affix::Penetration((span(0.05, 0.15) * scale).min(0.6)),
                7 => Affix::Explode(span(0.1, 0.2)),
                8 if slot == Slot::Relic => Affix::Proliferate,
                9 if slot == Slot::Relic => Affix::Projectile,
                _ => continue,
            };
            if !have.iter().any(|b| std::mem::discriminant(b) == std::mem::discriminant(&a)) {
                have.push(a);
            }
        }
        have
    }

    fn roll_item(&mut self, tier: u32, floor: Rarity, mods: u32) -> Item {
        // Map modifiers push rolls towards better rarities.
        // Modifiers never add to the unique chance.
        let base = self.random(1000);
        let r = if base >= 995 { base } else { (base + 30 * mods as usize).min(994) };
        // The rarity omen makes Magic and Rare 50% likelier; uniques stay as they were.
        let (magic, rare) = if self.prize(Prize::Rarity) { (400, 853) } else { (600, 900) };
        let rarity = match r {
            995.. => Rarity::Unique,
            _ if r >= rare => Rarity::Rare,
            _ if r >= magic => Rarity::Magic,
            _ => Rarity::Normal,
        }
        .max(floor);
        if rarity == Rarity::Unique {
            let which = DROP_UNIQUES[self.random(DROP_UNIQUES.len())];
            return self.unique(which, tier);
        }
        let slot = Slot::ALL[self.random(5)];
        let class = (slot == Slot::Weapon).then(|| Class::ALL[self.random(Class::ALL.len())]);
        let affixes = self.affixes(slot, tier, [0, 2, 4][rarity as usize], Vec::new());
        let base = Some(slot as usize * 3 + self.random(3));
        Item { slot, class, rarity, level: required_level(tier), affixes, unique: None, crafted: None, base }
    }

    pub fn load(text: &str) -> Option<Profile> {
        let mut p: Profile = serde_json::from_str(text).ok()?;
        if p.roster.is_empty() {
            return None;
        }
        if p.version < 2 {
            // The tree changed shape: hand the points back.
            p.roster.iter_mut().for_each(|m| m.passives.clear());
        }
        if p.version < 4 {
            retire_classes(&mut p, text)?;
        }
        if p.version < 3 {
            // Templar joins an old warband.
            if p.roster.len() < ROSTER {
                let level = p.roster.iter().map(|m| m.level).max().unwrap_or(1).saturating_sub(2).max(1);
                let m = p.merc(Class::Templar, Rarity::Normal, level);
                p.roster.push(m);
            }
        }
        p.version = VERSION;
        // A map closed mid-wave resumes before that wave.
        if let Some(g) = p.run.as_mut()
            && g.phase == Phase::Wave {
                g.wave -= 1;
                g.phase = Phase::Build;
                g.enemies.clear();
            }
        Some(p)
    }

    pub fn save(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}
