//! Crafting, specializations and the commander tree.
use crate::data::*;
use crate::meta::{Affix, Item, Profile, Rarity, Slot};

pub const COMPONENTS: [&str; 5] = ["iron", "ember", "quill", "lens", "rime"];
/// Orbs give random results; recipes give known ones.
pub const ORBS: [&str; 3] = ["Reforge", "Augment", "Ascend"];
const COMMANDER_COST: [u32; 9] = [5, 1, 1, 1, 1, 1, 2, 1, 1];

pub struct Recipe {
    pub name: &'static str,
    pub component: usize,
    pub amount: u32,
    pub shards: u32,
}

const fn recipe(name: &'static str, component: usize, amount: u32, shards: u32) -> Recipe {
    Recipe { name, component, amount, shards }
}

pub const RECIPES: [Recipe; 10] = [
    recipe("Honed Edge", 0, 3, 5),
    recipe("Cruelty", 1, 3, 8),
    recipe("Quickening", 2, 3, 8),
    recipe("Long Sight", 3, 4, 10),
    recipe("Keen Eye", 3, 3, 8),
    recipe("Hobbling", 4, 3, 8),
    recipe("Breaching", 0, 4, 10),
    recipe("Blast Powder", 1, 6, 20),
    recipe("Wildfire", 1, 8, 30),
    recipe("Split Shot", 2, 8, 30),
];

pub fn starting_recipes() -> Vec<usize> {
    vec![0, 1, 2]
}

impl Recipe {
    /// The bonus this recipe puts on an item of the given tier.
    fn affix(index: usize, tier: u32) -> Affix {
        let scale = 1. + 0.5 * (tier - 1) as f32;
        match index {
            0 => Affix::Flat((4. * scale).round()),
            1 => Affix::Damage(0.2 * scale),
            2 => Affix::Speed(0.1 * scale.min(4.)),
            3 => Affix::Range(0.5 * scale.min(3.)),
            4 => Affix::Crit(0.055 * scale.min(4.)),
            5 => Affix::Slow((0.075 * scale).min(0.5)),
            6 => Affix::Penetration((0.1 * scale).min(0.6)),
            7 => Affix::Explode(0.15),
            8 => Affix::Proliferate,
            _ => Affix::Projectile,
        }
    }
    /// Explosions go on rings and relics; the rarest two only on relics.
    pub fn fits(index: usize, slot: Slot) -> bool {
        match index {
            7 => matches!(slot, Slot::Ring | Slot::Relic),
            8 | 9 => slot == Slot::Relic,
            _ => true,
        }
    }
}

fn tier_of(item: &Item) -> u32 {
    item.level / 3 + 1
}

impl Profile {
    /// Adds or replaces the crafted bonus of a stashed item.
    pub fn craft(&mut self, item: usize, recipe: usize) -> bool {
        let Some(r) = RECIPES.get(recipe) else { return false };
        let Some(it) = self.stash.get_mut(item) else { return false };
        if !self.recipes.contains(&recipe) || !Recipe::fits(recipe, it.slot) || self.components[r.component] < r.amount || self.shards < r.shards {
            return false;
        }
        it.crafted = Some(Recipe::affix(recipe, tier_of(it)));
        self.components[r.component] -= r.amount;
        self.shards -= r.shards;
        true
    }

    pub fn use_orb(&mut self, item: usize, orb: usize) -> bool {
        let Some(it) = self.stash.get(item).cloned() else { return false };
        if orb >= 3 || self.orbs[orb] == 0 || it.rarity == Rarity::Unique {
            return false;
        }
        let tier = tier_of(&it);
        let (rarity, affixes) = match orb {
            0 if !it.affixes.is_empty() => (it.rarity, self.affixes(it.slot, tier, it.affixes.len(), Vec::new())),
            // Five affixes is the most an item can hold.
            1 if it.rarity >= Rarity::Magic && it.affixes.len() < 5 => (it.rarity, self.affixes(it.slot, tier, it.affixes.len() + 1, it.affixes.clone())),
            2 if it.rarity == Rarity::Normal => (Rarity::Magic, self.affixes(it.slot, tier, 2, it.affixes.clone())),
            2 if it.rarity == Rarity::Magic => (Rarity::Rare, self.affixes(it.slot, tier, 4.max(it.affixes.len()), it.affixes.clone())),
            _ => return false,
        };
        (self.stash[item].rarity, self.stash[item].affixes) = (rarity, affixes);
        self.orbs[orb] -= 1;
        true
    }

    /// Reforge rerolls a map's modifiers; Augment adds one. Pinnacle maps can't be changed.
    pub fn orb_on_map(&mut self, map: usize, orb: usize) -> bool {
        let Some(m) = self.maps.get(map) else { return false };
        if orb >= 2 || self.orbs[orb] == 0 || m.kind != MapKind::Normal || (orb == 1 && m.mods.len() >= 4) {
            return false;
        }
        if orb == 0 {
            let tier = m.tier;
            self.maps[map] = self.roll_map(tier);
        } else {
            let missing: Vec<MapMod> = MapMod::ALL.into_iter().filter(|x| !m.mods.contains(x)).collect();
            let pick = ((crate::sim::roll(&mut self.seed) * missing.len() as f32) as usize).min(missing.len() - 1);
            self.maps[map].mods.push(missing[pick]);
        }
        self.orbs[orb] -= 1;
        true
    }

    /// Choosing a specialization is free; so is choosing again, which hands its points back.
    pub fn choose_spec(&mut self, merc: usize, spec: usize) -> bool {
        let Some(m) = self.roster.get_mut(merc) else { return false };
        if m.level < SPEC_LEVEL || SPECS.get(spec).is_none_or(|s| s.class != m.class) {
            return false;
        }
        (m.spec, m.spec_taken) = (Some(spec), 0);
        true
    }

    pub fn take_spec_node(&mut self, merc: usize) -> bool {
        let Some(m) = self.roster.get_mut(merc) else { return false };
        if m.spec.is_none() || m.spec_taken >= 5 || m.points() == 0 {
            return false;
        }
        m.spec_taken += 1;
        true
    }

    pub fn commander_points(&self) -> u32 {
        let spent: u32 = self.commander.iter().zip(COMMANDER_COST).map(|(&r, cost)| r as u32 * cost).sum();
        (self.best_tier + 3 * self.pinnacle_wins).saturating_sub(spent)
    }

    pub fn commander_cost(node: usize) -> u32 {
        COMMANDER_COST[node]
    }

    /// A node opens once the one before it on its branch has a rank. Ranks bought
    /// before the tree existed keep their node open.
    pub fn commander_open(&self, node: usize) -> bool {
        self.commander[node] > 0 || commander_parent(node).is_none_or(|parent| self.commander[parent] > 0)
    }

    pub fn buy_commander(&mut self, node: usize) -> bool {
        if node >= 9 || !self.commander_open(node) || self.commander[node] >= COMMANDER[node].2 || self.commander_points() < COMMANDER_COST[node] {
            return false;
        }
        self.commander[node] += 1;
        true
    }
}
