//! Reference pages. Names and numbers come from the game data where it holds them.
use crate::art::Art;
use crate::build_ui::mod_text;
use crate::data::*;
use crate::ui::*;
use crate::{Action, Screen, color};
use bevy::prelude::*;

const SKILLS_PER_PAGE: usize = 12;
const SUPPORTS_PER_PAGE: usize = 15;

pub(crate) fn wiki(ui: &mut ChildSpawnerCommands, section: u8, page: usize, art: &Art) {
    row(ui, |r| {
        for (i, name) in ["Wardens", "Skills", "Supports", "Enemies"].into_iter().enumerate() {
            button(r, name, Action::Go(Screen::Wiki(i as u8)), section == i as u8);
        }
    });
    match section {
        0 => wardens(ui, art),
        1 => skills(ui, page),
        2 => supports(ui, page),
        _ => enemies(ui, art),
    }
}

fn wardens(ui: &mut ChildSpawnerCommands, art: &Art) {
    columns(ui, |cols| {
        for class in Class::ALL {
            panel(cols, 360., color(class), |c| {
                row(c, |r| {
                    icon(r, art.warden(class), 40.);
                    label(r, class.name(), 20., color(class));
                });
                let (attribute, identity) = class.identity();
                label(c, format!("{attribute}: {identity}"), 14., DIM);
                label(c, format!("Starts with {}", SKILLS[class.starting_skill()].blurb()), 14., Color::WHITE);
                label(c, format!("Paths, from level {SPEC_LEVEL}:"), 13., DIM);
                for spec in SPECS.iter().filter(|s| s.class == class) {
                    label(c, format!("{}: casts {}", spec.name, SKILLS[spec.skill].name), 14., GOLD);
                    let bonuses: Vec<_> = spec.nodes.iter().map(|n| mod_text(n)).collect();
                    label(c, bonuses.join(", "), 12., DIM);
                }
            });
        }
    });
}

/// How a player gets a skill.
fn source(skill: usize) -> String {
    if let Some(spec) = SPECS.iter().find(|s| s.skill == skill) {
        return format!("{} path: {}", spec.class.name(), spec.name);
    }
    match Class::ALL.into_iter().find(|c| c.starting_skill() == skill) {
        Some(class) => format!("Starts on the {}; drops as a gem", class.name()),
        None => "Drops as a gem".into(),
    }
}

fn skills(ui: &mut ChildSpawnerCommands, page: usize) {
    // Skills of retired paths stay in the table but can't be had.
    let known: Vec<usize> = (0..SKILLS.len()).filter(|i| DROPPABLE.contains(i) || SPECS.iter().any(|s| s.skill == *i)).collect();
    grid(ui, page, known.len(), SKILLS_PER_PAGE, 290., |c, n| {
        let i = known[n];
        let s = &SKILLS[i];
        label(c, s.name, 17., GOLD);
        label(c, s.how(), 13., Color::WHITE);
        let numbers = match s.shape {
            Shape::Aura(Buff::Damage(v)) => format!("allies +{:.0}% damage | {:.1} m", v * 100., s.range),
            Shape::Aura(Buff::Speed(v)) => format!("allies +{:.0}% speed | {:.1} m", v * 100., s.range),
            Shape::Aura(Buff::Crit(v)) => format!("allies +{:.0}% crit | {:.1} m", v * 100., s.range),
            Shape::Curse(Hex::Vulnerable(v)) => format!("enemies take +{:.0}% damage | {:.1} m", v * 100., s.range),
            Shape::Curse(Hex::Slow(v)) => format!("enemies slowed {:.0}% | {:.1} m", v * 100., s.range),
            _ => format!("{} {:?} damage | {}/s | {:.1} m", s.damage, s.kind, s.rate, s.range),
        };
        label(c, numbers, 13., DIM);
        if !s.innate.is_empty() {
            label(c, format!("Always: {}", mod_text(s.innate)), 13., DIM);
        }
        label(c, source(i), 12., GOOD);
    });
}

fn supports(ui: &mut ChildSpawnerCommands, page: usize) {
    label(ui, "Support gems go in the sockets under a skill and change only that skill.", 14., DIM);
    label(ui, "Triggers: the skill is cast where the event happens, never faster than its normal rate. A Warden needs another attack skill on cooldown.", 14., DIM);
    grid(ui, page, SUPPORTS.len(), SUPPORTS_PER_PAGE, 290., |c, i| {
        let s = &SUPPORTS[i];
        label(c, s.name, 17., GOLD);
        label(c, mod_text(s.mods), 13., Color::WHITE);
        let works = match s.fits {
            Fits::Any | Fits::Attack => "any damaging skill".into(),
            Fits::Projectile => "shots and jumps".into(),
            Fits::Area => "blasts, bursts and ground".into(),
            Fits::Support => "auras and curses".into(),
            Fits::Type(t) => format!("{t:?} damage skills"),
            Fits::Lasting => "ground and minions".into(),
            Fits::Minion => "minions".into(),
        };
        label(c, format!("Works with {works}"), 12., GOOD);
    });
}

// shortcut: the life, armour and ability figures repeat sim.rs; move them to data.rs if they get tuned.
fn enemies(ui: &mut ChildSpawnerCommands, art: &Art) {
    label(ui, "Life grows with the wave and the map tier. Armour reduces physical damage, resistance the other kinds.", 14., DIM);
    columns(ui, |cols| {
        let mut card = |image: Handle<Image>, name: &str, edge: Color, lines: &[&str]| {
            panel(cols, 225., edge, |c| {
                row(c, |r| {
                    icon(r, image, 36.);
                    label(r, name, 16., GOLD);
                });
                for line in lines {
                    label(c, *line, 13., DIM);
                }
            });
        };
        for (image, name) in art.foes.iter().zip(["Ghoul", "Imp", "Beetle"]) {
            card(image.clone(), name, EDGE, &["The bulk of every wave.", "Costs 1 life if it gets through."]);
        }
        card(art.runner.clone(), "Runner", EDGE, &[
            "On some maps, 3 in 10 of each wave. 60% life, 60% faster.",
            "Costs 1 life.",
        ]);
        card(art.splitter.clone(), "Splitter", EDGE, &[
            "On some maps, 3 in 10 of each wave. Splits in two with 40% of its life each.",
            "Each half costs 1 life and gives no gold, XP or loot.",
        ]);
        card(art.brute.clone(), "Elite brute", CHOSEN, &[
            "Ends every 5th wave. 40x life, 50 armour, 20% resistance.",
            "Every 10th wave it stuns Wardens within 3 m.",
            "Costs 10 lives.",
        ]);
        let bosses = Boss::COMMON.into_iter().chain(Boss::PINNACLE);
        for boss in bosses {
            let effect = match boss {
                Boss::Jailer => "Stuns for 1.5 s.",
                Boss::Sapper => "Cuts damage by 40% for 4 s.",
                Boss::Rimelord => "Slows attacks by 40% for 4 s.",
                Boss::Veil => "Cuts range by 40% for 4 s.",
                Boss::DrownedKing => "Slows attacks and cuts range for 4 s.",
                Boss::AshenQueen => "Stuns for 1 s and cuts damage for 4 s.",
                Boss::FirstExile => "Stuns 1 s; cuts damage, speed and range 3 s.",
            };
            let (from, cost) = if Boss::PINNACLE.contains(&boss) {
                ("Guards its own pinnacle map.", "If it gets through, the map is lost.")
            } else {
                ("Last wave of a map.", "Costs 25 lives.")
            };
            card(art.boss.clone(), boss.name(), BAD, &[from, effect, "Every 6 s, Wardens within 4 m. Slow walker; no culling or knockback.", cost]);
        }
    });
    label(ui, "Map modifiers", 16., GOLD);
    let mods: Vec<_> = MapMod::ALL.iter().map(|m| m.name()).collect();
    label(ui, mods.join(" | "), 13., DIM);
}

/// One page of cards, side by side.
fn grid(ui: &mut ChildSpawnerCommands, page: usize, len: usize, size: usize, width: f32, mut card: impl FnMut(&mut ChildSpawnerCommands, usize)) {
    let pages = len.div_ceil(size);
    let page = page.min(pages - 1);
    columns(ui, |cols| {
        for i in (page * size..len).take(size) {
            panel(cols, width, EDGE, |c| card(c, i));
        }
    });
    pager(ui, page, pages);
}
