//! Static game content. Numbers come from docs/features/*/design.md; the rest is in docs/ASSUMPTIONS.md.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Class {
    #[serde(alias = "Archer", alias = "Trapper")]
    Ranger,
    #[serde(alias = "Pyromancer", alias = "Grave")]
    Mage,
    #[serde(alias = "Iron")]
    Warrior,
    #[serde(alias = "Storm")]
    Templar,
}

impl Class {
    pub const ALL: [Class; 4] = [Class::Ranger, Class::Mage, Class::Warrior, Class::Templar];
    pub fn name(self) -> &'static str {
        ["Ranger", "Mage", "Warrior", "Templar"][self as usize]
    }
    /// The attribute is a theme, not a stat.
    pub fn identity(self) -> (&'static str, &'static str) {
        [
            ("Dexterity", "Precision, agility and ranged combat."),
            ("Intelligence", "Magic and supernatural forces."),
            ("Strength", "Physical power and martial prowess."),
            ("Faith", "Divine power and spiritual conviction."),
        ][self as usize]
    }
    pub fn starting_skill(self) -> usize {
        [0, 5, 10, 26][self as usize]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Damage {
    Physical,
    Fire,
    Cold,
    Lightning,
    Poison,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Shape {
    /// Hits the target and pierces others along the line.
    Projectile(usize),
    /// Hits everything near the target.
    Area(f32),
    /// Hits everything in range of the Warden.
    Burst,
    /// Jumps between enemies.
    Jump(usize),
    /// Buffs Wardens in range.
    Aura(Buff),
    /// Debuffs enemies in range.
    Curse(Hex),
    /// Leaves ground of this radius that strikes what walks over it, for some seconds.
    Zone(f32, f32),
    /// Raises up to this many minions that march up the path.
    Summon(usize),
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Buff {
    Damage(f32),
    Speed(f32),
    Crit(f32),
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Hex {
    Vulnerable(f32),
    Slow(f32),
    Exposed(f32),
}

pub struct Skill {
    pub name: &'static str,
    pub shape: Shape,
    pub kind: Damage,
    pub damage: f32,
    pub rate: f32,
    pub range: f32,
    /// Bonuses the skill always has.
    pub innate: &'static [Mod],
}

const fn skill(name: &'static str, shape: Shape, kind: Damage, damage: f32, rate: f32, range: f32) -> Skill {
    Skill { name, shape, kind, damage, rate, range, innate: &[] }
}

const fn with(mut s: Skill, innate: &'static [Mod]) -> Skill {
    s.innate = innate;
    s
}

use Damage::*;
use Shape::*;

/// Skills that gems can drop with; the others come only from specializations.
pub const DROPPABLE: [usize; 25] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33];

pub const SKILLS: [Skill; 43] = [
    skill("Volley", Projectile(5), Physical, 8., 1.5, 4.),
    skill("Venom Shot", Projectile(1), Poison, 7., 1.5, 4.),
    skill("Frost Arrow", Projectile(3), Cold, 7., 1.2, 4.),
    skill("Storm Bolt", Jump(3), Lightning, 9., 1.0, 4.),
    skill("Ballista", Projectile(8), Physical, 24., 0.45, 5.),
    skill("Fireball", Area(1.5), Fire, 14., 0.7, 3.),
    skill("Ice Nova", Burst, Cold, 8., 0.8, 2.),
    skill("Arc", Jump(5), Lightning, 8., 1.0, 3.),
    skill("Flame Wave", Burst, Fire, 9., 0.8, 2.2),
    skill("Poison Cloud", Area(2.0), Poison, 6., 0.8, 3.),
    with(skill("Cleave", Burst, Physical, 10., 1.0, 1.5), &[Mod::Slow(0.2)]),
    skill("War Banner", Aura(Buff::Damage(0.25)), Physical, 0., 0., 4.),
    skill("Haste Drum", Aura(Buff::Speed(0.15)), Physical, 0., 0., 4.),
    skill("Frailty", Curse(Hex::Vulnerable(0.2)), Physical, 0., 0., 3.),
    skill("Mire", Curse(Hex::Slow(0.25)), Physical, 0., 0., 3.),
    skill("Mortar", Area(2.5), Physical, 30., 0.3, 6.),
    skill("Hail", Projectile(2), Cold, 10., 1.6, 4.5),
    skill("Marked for Death", Curse(Hex::Vulnerable(0.25)), Physical, 0., 0., 4.5),
    skill("Meteor", Area(2.5), Fire, 40., 0.25, 5.),
    skill("Glacier", Burst, Cold, 14., 0.6, 2.5),
    skill("Thunderhead", Jump(8), Lightning, 11., 0.8, 3.5),
    skill("Aegis Drum", Aura(Buff::Crit(0.12)), Physical, 0., 0., 4.),
    skill("Quake", Burst, Physical, 22., 0.6, 2.5),
    skill("Miasma", Burst, Poison, 8., 1.2, 2.5),
    // 24: minions, ground, knockback and their gems.
    skill("Raise Skeleton", Summon(4), Physical, 9., 1.0, 3.5),
    skill("Caltrops", Zone(1.0, 4.), Physical, 5., 0.5, 3.5),
    with(skill("Thunder Clap", Burst, Lightning, 6., 0.8, 2.2), &[Mod::Knockback(0.35)]),
    skill("Bone Wraiths", Summon(5), Cold, 5., 1.0, 4.),
    skill("Burning Ground", Zone(1.4, 3.), Fire, 7., 0.45, 3.5),
    skill("Toxic Trap", Zone(1.2, 5.), Poison, 4., 0.4, 3.5),
    with(skill("Gale", Projectile(6), Lightning, 7., 1.0, 4.), &[Mod::Knockback(0.4)]),
    skill("Chakram", Jump(4), Physical, 9., 1.1, 3.5),
    with(skill("Frost Trap", Zone(1.5, 4.), Cold, 5., 0.35, 3.5), &[Mod::Slow(0.3)]),
    skill("Soul Swarm", Summon(6), Poison, 3.5, 1.5, 3.5),
    // 34: specialization skills. 34 to 39 lost their paths; saved runs still point at these indices.
    skill("Grave Legion", Summon(8), Cold, 8., 1.0, 4.5),
    with(skill("Bone Colossus", Summon(2), Physical, 26., 0.35, 4.), &[Mod::Knockback(0.6)]),
    skill("Plague Idols", Zone(2.0, 6.), Poison, 9., 0.3, 4.),
    skill("Powder Cache", Area(2.2), Fire, 38., 0.35, 4.),
    with(skill("Razor Field", Zone(1.8, 5.), Physical, 8., 0.4, 4.), &[Mod::Slow(0.35)]),
    skill("Acid Flask", Zone(1.6, 5.), Poison, 8., 0.5, 4.),
    with(skill("Sky Hammer", Area(2.0), Lightning, 28., 0.45, 4.), &[Mod::Knockback(0.3)]),
    with(skill("Cyclone", Burst, Physical, 10., 1.0, 2.8), &[Mod::Knockback(0.4)]),
    with(skill("Blizzard", Zone(2.2, 4.), Cold, 5., 0.35, 4.), &[Mod::Slow(0.3)]),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mod {
    Damage(f32),
    Speed(f32),
    Range(f32),
    Area(f32),
    Pierce(usize),
    Projectiles(usize),
    Crit(f32),
    CritDamage(f32),
    Penetration(f32),
    Slow(f32),
    Flat(f32),
    AuraEffect(f32),
    Explode(f32),
    Proliferate,
    Shatter,
    ShockJump,
    BleedSplash,
    PoisonSpread,
    Ailment(f32),
    /// Changes the damage type, and with it the ailment.
    Convert(Damage),
    /// Finishes off non-boss enemies below this share of life.
    Cull(f32),
    /// Pushes non-boss enemies this far back down the path.
    Knockback(f32),
    /// Longer lasting ground and minions.
    Duration(f32),
    /// The skill leaves its cooldown and is cast where this event happens.
    Trigger(Trigger),
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Trigger {
    /// The Warden kills a frozen enemy.
    FrozenKill,
    /// This many enemies die in reach.
    Kills(u32),
    /// An enemy passes this share of the path.
    Breach(f32),
}

/// Which skills a support works with.
#[derive(Clone, Copy, PartialEq)]
pub enum Fits {
    Any,
    Attack,
    Projectile,
    Area,
    Support,
    Type(Damage),
    /// Ground and minions.
    Lasting,
    Minion,
}

impl Fits {
    pub fn accepts(self, s: &Skill, damage: Damage) -> bool {
        let support = matches!(s.shape, Aura(_) | Curse(_));
        match self {
            Fits::Any => !support,
            Fits::Attack => !support,
            Fits::Projectile => matches!(s.shape, Projectile(_) | Jump(_)),
            Fits::Area => matches!(s.shape, Area(_) | Burst | Zone(..)),
            Fits::Lasting => matches!(s.shape, Zone(..) | Summon(_)),
            Fits::Minion => matches!(s.shape, Summon(_)),
            Fits::Support => support,
            Fits::Type(t) => !support && damage == t,
        }
    }
}

pub struct Support {
    pub name: &'static str,
    pub fits: Fits,
    pub mods: &'static [Mod],
}

const fn support(name: &'static str, fits: Fits, mods: &'static [Mod]) -> Support {
    Support { name, fits, mods }
}

pub const SUPPORTS: [Support; 32] = [
    support("Brutality", Fits::Any, &[Mod::Damage(0.3)]),
    support("Haste", Fits::Attack, &[Mod::Speed(0.25)]),
    support("Far Sight", Fits::Attack, &[Mod::Range(0.75)]),
    support("Concentrate", Fits::Area, &[Mod::Damage(0.45), Mod::Area(-0.2)]),
    support("Widen", Fits::Area, &[Mod::Area(0.35)]),
    support("Pierce", Fits::Projectile, &[Mod::Pierce(3)]),
    support("Multishot", Fits::Projectile, &[Mod::Projectiles(2), Mod::Damage(-0.25)]),
    support("Precision", Fits::Any, &[Mod::Crit(0.15)]),
    support("Execution", Fits::Any, &[Mod::CritDamage(0.75), Mod::Crit(0.05)]),
    support("Breach", Fits::Any, &[Mod::Penetration(0.2)]),
    support("Chill Touch", Fits::Attack, &[Mod::Slow(0.2)]),
    support("Sharpen", Fits::Attack, &[Mod::Flat(4.)]),
    support("Detonate", Fits::Any, &[Mod::Explode(0.15)]),
    support("Wildfire", Fits::Type(Fire), &[Mod::Proliferate, Mod::Damage(0.1)]),
    support("Shatter", Fits::Type(Cold), &[Mod::Shatter, Mod::Damage(0.1)]),
    support("Conduct", Fits::Type(Lightning), &[Mod::ShockJump, Mod::Damage(0.1)]),
    support("Hemorrhage", Fits::Type(Physical), &[Mod::BleedSplash, Mod::Damage(0.1)]),
    support("Contagion", Fits::Type(Poison), &[Mod::PoisonSpread, Mod::Damage(0.1)]),
    support("Deep Burn", Fits::Type(Fire), &[Mod::Ailment(0.6)]),
    support("Toxin", Fits::Type(Poison), &[Mod::Ailment(0.6)]),
    support("Lacerate", Fits::Type(Physical), &[Mod::Ailment(0.6)]),
    support("Empower", Fits::Support, &[Mod::AuraEffect(0.4)]),
    support("Broadcast", Fits::Support, &[Mod::Range(1.5)]),
    support("Fury", Fits::Attack, &[Mod::Speed(0.4), Mod::Damage(-0.2)]),
    support("Heavy Blow", Fits::Attack, &[Mod::Damage(0.55), Mod::Speed(-0.2)]),
    support("Concussion", Fits::Attack, &[Mod::Knockback(0.4), Mod::Damage(-0.1)]),
    support("Lingering", Fits::Lasting, &[Mod::Duration(0.5)]),
    support("Legion", Fits::Minion, &[Mod::Projectiles(2), Mod::Damage(-0.2)]),
    support("Brittle Earth", Fits::Lasting, &[Mod::Damage(0.35)]),
    // Saves point at these by index: add new ones at the end.
    support("Cold Harvest", Fits::Any, &[Mod::Trigger(Trigger::FrozenKill), Mod::Damage(0.5)]),
    support("Massacre", Fits::Any, &[Mod::Trigger(Trigger::Kills(10)), Mod::Damage(0.5)]),
    support("Last Stand", Fits::Any, &[Mod::Trigger(Trigger::Breach(0.75)), Mod::Damage(0.5)]),
];

pub struct Trait {
    pub name: &'static str,
    pub mods: &'static [Mod],
}

const fn quirk(name: &'static str, mods: &'static [Mod]) -> Trait {
    Trait { name, mods }
}

pub const TRAITS: [Trait; 10] = [
    quirk("Strong (+20% damage)", &[Mod::Damage(0.2)]),
    quirk("Quick (+15% speed)", &[Mod::Speed(0.15)]),
    quirk("Keen (+0.5 m range)", &[Mod::Range(0.5)]),
    quirk("Lucky (+8% crit)", &[Mod::Crit(0.08)]),
    quirk("Berserk (+45% damage, -1 m range)", &[Mod::Damage(0.45), Mod::Range(-1.)]),
    quirk("Frantic (+35% speed, -20% damage)", &[Mod::Speed(0.35), Mod::Damage(-0.2)]),
    quirk("Volatile (kills explode 10%)", &[Mod::Explode(0.1)]),
    quirk("Piercer (+2 pierce)", &[Mod::Pierce(2)]),
    quirk("Sapper (+15% penetration)", &[Mod::Penetration(0.15)]),
    quirk("Inspiring (+30% aura effect)", &[Mod::AuraEffect(0.3)]),
];

pub const NOTABLES: [(&str, Class, &[Mod]); 36] = [
    ("Threading Arrows", Class::Ranger, &[Mod::Pierce(3)]),
    ("Eagle Eye", Class::Ranger, &[Mod::Range(1.5)]),
    ("Assassin", Class::Ranger, &[Mod::CritDamage(0.5), Mod::Crit(0.1)]),
    ("Fletcher", Class::Ranger, &[Mod::Projectiles(1), Mod::Damage(-0.1)]),
    ("Rapid Draw", Class::Ranger, &[Mod::Speed(0.2)]),
    ("Barbed Heads", Class::Ranger, &[Mod::BleedSplash, Mod::Ailment(0.3)]),
    ("Toxicologist", Class::Ranger, &[Mod::PoisonSpread, Mod::Ailment(0.3)]),
    ("Marksman", Class::Ranger, &[Mod::Damage(0.3)]),
    ("Finisher", Class::Ranger, &[Mod::Cull(0.1)]),
    ("Wildfire Heart", Class::Mage, &[Mod::Proliferate]),
    ("Conflagration", Class::Mage, &[Mod::Area(0.3)]),
    ("Pyre", Class::Mage, &[Mod::Explode(0.1)]),
    ("Kindling", Class::Mage, &[Mod::Ailment(0.5)]),
    ("Channeler", Class::Mage, &[Mod::Speed(0.2)]),
    ("Rime", Class::Mage, &[Mod::Shatter, Mod::Damage(0.1)]),
    ("Stormcaller", Class::Mage, &[Mod::ShockJump, Mod::Damage(0.1)]),
    ("Ashen Focus", Class::Mage, &[Mod::Damage(0.3)]),
    ("Piercing Flame", Class::Mage, &[Mod::Penetration(0.25)]),
    ("Sunder", Class::Warrior, &[Mod::Slow(0.2), Mod::Penetration(0.15)]),
    ("Warlord", Class::Warrior, &[Mod::AuraEffect(0.25)]),
    ("Blood Tide", Class::Warrior, &[Mod::BleedSplash]),
    ("Giant's Reach", Class::Warrior, &[Mod::Range(1.0)]),
    ("Berserker", Class::Warrior, &[Mod::Speed(0.2)]),
    ("Executioner", Class::Warrior, &[Mod::Cull(0.15)]),
    ("Crusher", Class::Warrior, &[Mod::Damage(0.35)]),
    ("Banner Lord", Class::Warrior, &[Mod::AuraEffect(0.25), Mod::Range(0.5)]),
    ("Shockwave", Class::Warrior, &[Mod::Explode(0.1)]),
    ("Static", Class::Templar, &[Mod::ShockJump, Mod::Damage(0.1)]),
    ("Gale Force", Class::Templar, &[Mod::Knockback(0.4)]),
    ("Forked", Class::Templar, &[Mod::Projectiles(1), Mod::Damage(-0.1)]),
    ("Tailwind", Class::Templar, &[Mod::Speed(0.2)]),
    ("Far Thunder", Class::Templar, &[Mod::Range(1.0)]),
    ("Eye of the Storm", Class::Templar, &[Mod::Area(0.3)]),
    ("Overload", Class::Templar, &[Mod::Crit(0.1), Mod::CritDamage(0.4)]),
    ("Ground Current", Class::Templar, &[Mod::Penetration(0.25)]),
    ("Skybreaker", Class::Templar, &[Mod::Damage(0.3)]),
];

// The passive tree: RINGS concentric circles of SPOKES nodes.
pub const RINGS: usize = 10;
pub const SPOKES: usize = 30;
pub const NODES: usize = RINGS * SPOKES;
// Spokes kept from the six-class tree, so old trees stay valid.
const START: [usize; 4] = [0, 10, 20, 25];

pub fn class_start(class: Class) -> usize {
    (RINGS - 1) * SPOKES + START[class as usize]
}

pub fn neighbours(node: usize) -> [Option<usize>; 4] {
    let (ring, spoke) = (node / SPOKES, node % SPOKES);
    [
        Some(ring * SPOKES + (spoke + 1) % SPOKES),
        Some(ring * SPOKES + (spoke + SPOKES - 1) % SPOKES),
        (ring + 1 < RINGS).then(|| node + SPOKES),
        (ring > 0).then(|| node - SPOKES),
    ]
}

/// Each class has nine notables spreading inwards from its start.
pub fn notable(node: usize) -> Option<usize> {
    const AT: [(usize, isize); 9] = [(8, -2), (8, 2), (7, 0), (6, -3), (6, 3), (5, -1), (4, 2), (3, -2), (2, 0)];
    let (ring, spoke) = (node / SPOKES, node % SPOKES);
    (0..START.len()).find_map(|class| {
        AT.iter()
            .position(|&(r, off)| r == ring && (START[class] as isize + off).rem_euclid(SPOKES as isize) as usize == spoke)
            .map(|i| class * 9 + i)
    })
}

pub fn node_mod(node: usize) -> &'static [Mod] {
    if let Some(n) = notable(node) {
        return NOTABLES[n].2;
    }
    const SMALL: [&[Mod]; 4] = [&[Mod::Damage(0.08)], &[Mod::Speed(0.04)], &[Mod::Range(0.1)], &[Mod::Crit(0.02)]];
    SMALL[(node * 7 + node / SPOKES) % SMALL.len()]
}

pub const SPEC_LEVEL: u32 = 20;

pub struct Spec {
    pub name: &'static str,
    pub class: Class,
    /// Skill cast on top of the socketed ones.
    pub skill: usize,
    /// Taken in order, one passive point each.
    pub nodes: [&'static [Mod]; 5],
}

const fn spec(name: &'static str, class: Class, skill: usize, nodes: [&'static [Mod]; 5]) -> Spec {
    Spec { name, class, skill, nodes }
}

pub const SPECS: [Spec; 12] = [
    spec("Siegemaster", Class::Ranger, 15, [&[Mod::Damage(0.2)], &[Mod::Range(0.5)], &[Mod::Area(0.25)], &[Mod::Penetration(0.2)], &[Mod::Explode(0.1)]]),
    spec("Sharpshooter", Class::Ranger, 16, [&[Mod::Speed(0.15)], &[Mod::Pierce(2)], &[Mod::Shatter], &[Mod::Crit(0.1)], &[Mod::Projectiles(1)]]),
    spec("Hunter", Class::Ranger, 17, [&[Mod::Crit(0.08)], &[Mod::CritDamage(0.4)], &[Mod::AuraEffect(0.3)], &[Mod::Cull(0.08)], &[Mod::Damage(0.4)]]),
    spec("Inferno", Class::Mage, 18, [&[Mod::Damage(0.2)], &[Mod::Ailment(0.4)], &[Mod::Proliferate], &[Mod::Area(0.3)], &[Mod::Explode(0.15)]]),
    spec("Frostbinder", Class::Mage, 19, [&[Mod::Slow(0.2)], &[Mod::Area(0.25)], &[Mod::Shatter], &[Mod::Damage(0.3)], &[Mod::Penetration(0.25)]]),
    spec("Tempest", Class::Mage, 20, [&[Mod::Speed(0.15)], &[Mod::ShockJump], &[Mod::Damage(0.25)], &[Mod::Crit(0.1)], &[Mod::Range(1.0)]]),
    spec("Marshal", Class::Warrior, 21, [&[Mod::AuraEffect(0.2)], &[Mod::Range(0.5)], &[Mod::AuraEffect(0.3)], &[Mod::Speed(0.2)], &[Mod::AuraEffect(0.4)]]),
    spec("Juggernaut", Class::Warrior, 22, [&[Mod::Damage(0.25)], &[Mod::Slow(0.25)], &[Mod::Cull(0.1)], &[Mod::Area(0.3)], &[Mod::Damage(0.5)]]),
    spec("Plaguebearer", Class::Warrior, 23, [&[Mod::Ailment(0.4)], &[Mod::PoisonSpread], &[Mod::Speed(0.2)], &[Mod::Damage(0.3)], &[Mod::Explode(0.1)]]),
    spec("Thunderlord", Class::Templar, 40, [&[Mod::Damage(0.25)], &[Mod::ShockJump], &[Mod::Crit(0.1)], &[Mod::Area(0.3)], &[Mod::Damage(0.45)]]),
    spec("Windcaller", Class::Templar, 41, [&[Mod::Knockback(0.4)], &[Mod::Speed(0.2)], &[Mod::Range(0.5)], &[Mod::Damage(0.3)], &[Mod::Speed(0.25)]]),
    spec("Frostcaller", Class::Templar, 42, [&[Mod::Slow(0.2)], &[Mod::Duration(0.4)], &[Mod::Shatter], &[Mod::Area(0.3)], &[Mod::Damage(0.4)]]),
];

pub struct Unique {
    pub name: &'static str,
    /// Index into meta::Slot::ALL.
    pub slot: usize,
    pub text: &'static str,
    pub mods: &'static [Mod],
}

const fn unique(name: &'static str, slot: usize, text: &'static str, mods: &'static [Mod]) -> Unique {
    Unique { name, slot, text, mods }
}

/// Three starting here drop only from pinnacle bosses, in order.
pub const PINNACLE_UNIQUES: usize = 12;
pub const DROP_UNIQUES: [usize; 18] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 15, 16, 17, 18, 19, 20];
pub const UNIQUES: [Unique; 21] = [
    unique("Emberheart", 2, "all damage becomes fire and spreads", &[Mod::Convert(Fire), Mod::Proliferate]),
    unique("Winter's Oath", 2, "all damage becomes cold, frozen foes shatter", &[Mod::Convert(Cold), Mod::Shatter]),
    unique("Stormglass", 2, "all damage becomes lightning, shock jumps", &[Mod::Convert(Lightning), Mod::ShockJump]),
    unique("Rotmother", 2, "all damage becomes poison and spreads", &[Mod::Convert(Poison), Mod::PoisonSpread]),
    unique("Powder Keg", 4, "kills explode for 30%", &[Mod::Explode(0.3)]),
    unique("Hydra Coil", 3, "+3 projectiles, 35% less damage", &[Mod::Projectiles(3), Mod::Damage(-0.35)]),
    unique("The Long Watch", 1, "+3 m range, slower attacks", &[Mod::Range(3.), Mod::Speed(-0.2)]),
    unique("Headsman's Seal", 3, "finishes foes below 25% life", &[Mod::Cull(0.25)]),
    unique("Glass Fang", 0, "+120% damage, shorter range", &[Mod::Damage(1.2), Mod::Range(-1.2)]),
    unique("Relentless", 0, "+70% attack speed", &[Mod::Speed(0.7)]),
    unique("Grave Tide", 4, "bleed and poison spread on death", &[Mod::BleedSplash, Mod::PoisonSpread, Mod::Ailment(0.5)]),
    unique("Chorus Crown", 1, "+80% aura and curse effect", &[Mod::AuraEffect(0.8)]),
    unique("Crown of the Drowned King", 4, "+2 projectiles and +40% area", &[Mod::Projectiles(2), Mod::Area(0.4)]),
    unique("The Ashen Throne", 1, "+60% damage, kills explode", &[Mod::Damage(0.6), Mod::Explode(0.2)]),
    unique("Exile's Last Word", 3, "+40% speed, +25% crit", &[Mod::Speed(0.4), Mod::Crit(0.25)]),
    unique("Gravebinder", 0, "+2 minions or targets, they last longer", &[Mod::Projectiles(2), Mod::Duration(0.5)]),
    unique("Thunderstep", 1, "hits hurl enemies back", &[Mod::Knockback(0.8)]),
    unique("Tar Heart", 2, "ground and minions last twice as long, hits slow", &[Mod::Duration(1.), Mod::Slow(0.25)]),
    unique("Vulture's Eye", 3, "+150% crit damage, 15% less damage", &[Mod::CritDamage(1.5), Mod::Damage(-0.15)]),
    unique("Colossus Grip", 0, "+60% area, +50% damage, slower", &[Mod::Area(0.6), Mod::Damage(0.5), Mod::Speed(-0.15)]),
    unique("Widow's Lantern", 4, "finishes and bursts the wounded", &[Mod::Cull(0.12), Mod::Explode(0.12)]),
];

/// The skill tree's branches, each listed from its root.
pub const COMMANDER_BRANCHES: [(&str, [usize; 3]); 3] = [("Defense", [1, 2, 0]), ("Spoils", [3, 4, 7]), ("Warband", [8, 5, 6])];

/// The node that has to be bought before this one.
pub fn commander_parent(node: usize) -> Option<usize> {
    COMMANDER_BRANCHES.iter().find_map(|(_, path)| path.windows(2).find(|w| w[1] == node).map(|w| w[0]))
}

/// (name, what it gives per rank, ranks)
pub const COMMANDER: [(&str, &str, u8); 9] = [
    ("Extra post", "+1 Warden on the field", 1),
    ("War chest", "+50 starting gold", 3),
    ("Bulwark", "+20 lives", 3),
    ("Scavenger", "+10% item drops", 5),
    ("Cartographer", "+25% map drops", 3),
    ("Paymaster", "+20% coin", 5),
    ("Headhunter", "better mercenaries on offer", 3),
    ("Quartermaster", "+50 stash space", 2),
    ("Drillmaster", "+10% experience", 5),
];

/// A special build spot: what a Warden gains there and what it gives up.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Terrain {
    Watchtower,
    Shrine,
    Crypt,
}

impl Terrain {
    pub const ALL: [Terrain; 3] = [Terrain::Watchtower, Terrain::Shrine, Terrain::Crypt];

    pub fn name(self) -> &'static str {
        ["Watchtower", "Shrine", "Crypt"][self as usize]
    }

    /// Gain and loss on a line each: spots are barely a metre apart.
    pub fn effect(self) -> &'static str {
        match self {
            Terrain::Watchtower => "+1m range\n-25% speed",
            Terrain::Shrine => "+50% aura\n-25% damage",
            Terrain::Crypt => "15% explode\n-0.75m range",
        }
    }

    pub fn mods(self) -> &'static [Mod] {
        match self {
            Terrain::Watchtower => &[Mod::Range(1.), Mod::Speed(-0.25)],
            Terrain::Shrine => &[Mod::AuraEffect(0.5), Mod::Damage(-0.25)],
            Terrain::Crypt => &[Mod::Explode(0.15), Mod::Range(-0.75)],
        }
    }
}

pub struct Layout {
    pub name: &'static str,
    pub path: &'static [(f32, f32)],
    pub spots: [(f32, f32); 10],
}

/// The first three are ordinary maps; the rest belong to the pinnacle maps.
pub const NORMAL_LAYOUTS: usize = 3;
pub const LAYOUTS: [Layout; 6] = [
    Layout {
        name: "Switchback",
        path: &[(0., 2.), (13., 2.), (13., 5.), (3., 5.), (3., 8.), (16., 8.)],
        spots: [(3., 0.8), (8., 0.8), (11.5, 3.5), (14.5, 3.5), (9., 3.5), (5., 3.5), (1.5, 6.5), (7., 6.5), (11., 6.5), (9., 9.2)],
    },
    Layout {
        name: "Descent",
        path: &[(0., 1.5), (5., 1.5), (5., 8.), (11., 8.), (11., 3.), (16., 3.)],
        spots: [(3., 2.8), (6.3, 1.5), (3.7, 5.), (6.3, 5.), (8., 6.7), (8., 9.2), (9.7, 5.), (12.3, 5.), (12.3, 1.7), (14.5, 4.3)],
    },
    Layout {
        name: "Crossroads",
        path: &[(0., 5.), (4., 5.), (4., 1.5), (12., 1.5), (12., 8.5), (7., 8.5), (7., 5.), (16., 5.)],
        spots: [(2.7, 3.5), (5.3, 3.5), (8., 2.8), (10.7, 3.5), (13.3, 3.5), (8.5, 6.3), (10.5, 6.8), (13.3, 6.5), (5.7, 6.5), (2.7, 6.3)],
    },
    Layout {
        name: "The Drowned Court",
        path: &[(0., 1.), (15., 1.), (15., 9.), (1., 9.), (1., 4.), (11., 4.), (11., 6.5), (16., 6.5)],
        spots: [(4., 2.4), (8., 2.4), (12., 2.4), (13.6, 4.), (13.6, 7.8), (9., 7.7), (5., 7.7), (2.4, 6.5), (6., 5.4), (12.4, 5.2)],
    },
    Layout {
        name: "The Ashen Stair",
        path: &[(0., 8.5), (4., 8.5), (4., 6.), (8., 6.), (8., 3.5), (12., 3.5), (12., 1.), (16., 1.)],
        spots: [(2.5, 7.2), (5.5, 7.4), (0.9, 7.3), (6.5, 4.8), (9.5, 5.), (7., 2.5), (10.5, 2.2), (13.4, 2.4), (13.4, 4.), (11., 4.8)],
    },
    Layout {
        name: "The Long Road",
        path: &[(0., 5.), (16., 5.)],
        spots: [(2., 3.7), (5., 3.7), (8., 3.7), (11., 3.7), (14., 3.7), (2., 6.3), (5., 6.3), (8., 6.3), (11., 6.3), (14., 6.3)],
    },
];

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum MapKind {
    #[default]
    Normal,
    Pinnacle(u8),
    Endless,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Boss {
    Jailer,
    Sapper,
    Rimelord,
    Veil,
    DrownedKing,
    AshenQueen,
    FirstExile,
}

impl Boss {
    pub const COMMON: [Boss; 4] = [Boss::Jailer, Boss::Sapper, Boss::Rimelord, Boss::Veil];
    pub const PINNACLE: [Boss; 3] = [Boss::DrownedKing, Boss::AshenQueen, Boss::FirstExile];
    pub fn name(self) -> &'static str {
        ["The Jailer (stuns)", "The Sapper (cuts damage)", "The Rimelord (slows attacks)", "The Veil (cuts range)",
         "The Drowned King", "The Ashen Queen", "The First Exile"][self as usize]
    }
}

/// A pack with its own behaviour, at most one per map.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Family {
    Runners,
    Splitters,
}

impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Family::Runners => "runners",
            Family::Splitters => "splitters",
        }
    }

    pub fn warning(self) -> &'static str {
        match self {
            Family::Runners => "Runners: 3 in 10 monsters are fast and frail",
            Family::Splitters => "Splitters: 3 in 10 monsters split in two when killed",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum MapMod {
    Packed,
    Sturdy,
    Fireproof,
    Mending,
    Armoured,
}

impl MapMod {
    pub const ALL: [MapMod; 5] = [MapMod::Packed, MapMod::Sturdy, MapMod::Fireproof, MapMod::Mending, MapMod::Armoured];
    pub fn name(self) -> &'static str {
        ["+30% pack size", "+40% enemy life", "+30% fire resist", "deaths heal nearby", "armoured enemies"][self as usize]
    }
}

/// (name, slot, built-in bonus: kind 0 damage, 1 speed, 2 range, 3 crit, 4 penetration, 5 slow, 6 flat)
pub const BASES: [(&str, u8); 15] = [
    ("Cleaver", 6), ("Wand", 1), ("Longarm", 2),
    ("Plate", 0), ("Mantle", 2), ("Harness", 1),
    ("Talisman", 3), ("Locket", 0), ("Torc", 4),
    ("Signet", 3), ("Band", 1), ("Loop", 5),
    ("Idol", 0), ("Skull", 4), ("Lens", 2),
];

impl Skill {
    /// What it does, in a few words.
    pub fn blurb(&self) -> String {
        format!("{} ({})", self.name, self.how())
    }

    pub fn how(&self) -> String {
        let how = match self.shape {
            Shape::Projectile(n) => format!("shot that pierces {n}"),
            Shape::Area(_) => "blast on a target".into(),
            Shape::Burst => "hits everything in reach".into(),
            Shape::Jump(n) => format!("jumps to {n} more"),
            Shape::Aura(_) => "strengthens allies".into(),
            Shape::Curse(_) => "weakens enemies".into(),
            Shape::Zone(..) => "leaves harmful ground".into(),
            Shape::Summon(n) => format!("raises up to {n} minions"),
        };
        let push = if self.innate.iter().any(|m| matches!(m, Mod::Knockback(_))) { ", knocks back" } else { "" };
        format!("{how}{push}")
    }
}
