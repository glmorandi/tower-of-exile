//! The build editor: gear, gems, passives and path of one Warden.
use crate::art::Art;
use crate::data::*;
use crate::meta::{Gem, GemKind, Item, Merc, SUPPORT_LEVELS, Slot, difference};
use crate::ui::*;
use crate::{Action, Screen, Session, color, rarity_color};
use bevy::prelude::*;

/// How a change would move the damage estimate and reach, said with a sign as well as a colour.
fn change(parent: &mut ChildSpawnerCommands, before: &Merc, after: &Merc) {
    let (a, b) = (before.dps(), after.dps());
    let percent = if a > 0. { (b / a - 1.) * 100. } else { 0. };
    let reach = |m: &Merc| m.fighter().attacks.iter().map(|x| x.range).fold(0., f32::max);
    let range = reach(after) - reach(before);
    let triggered = |m: &Merc| m.fighter().attacks.iter().filter(|a| a.trigger.is_some()).count();
    let left_out = triggered(after) != triggered(before);
    let (value, tint) = if percent.abs() < 0.5 { ("same DPS".to_string(), DIM) } else { (format!("{percent:+.0}% DPS"), if percent > 0. { GOOD } else { BAD }) };
    parent.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|c| {
        label(c, value, 15., tint);
        if left_out {
            label(c, "triggered skills are not in the estimate", 13., DIM);
        }
        if range.abs() >= 0.05 {
            label(c, format!("{range:+.1} m range"), 13., if range > 0. { GOOD } else { BAD });
        }
    });
}

/// The bonuses that change hands, so a change can be judged beyond its DPS.
fn compare(parent: &mut ChildSpawnerCommands, old: &[Mod], new: &[Mod]) {
    let (gains, losses) = difference(old, new);
    if gains.is_empty() && losses.is_empty() {
        label(parent, "Same bonuses", 13., DIM);
    }
    if !gains.is_empty() {
        label(parent, format!("Gains: {}", mod_text(&gains)), 13., GOOD);
    }
    if !losses.is_empty() {
        label(parent, format!("Loses: {}", mod_text(&losses)), 13., BAD);
    }
}

/// An item's picture in words, with what it would change against the one worn.
fn candidate(ui: &mut ChildSpawnerCommands, item: &Item, worn: Option<&Item>) {
    let mods = |i: &Item| i.modifiers().collect::<Vec<_>>();
    ui.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 1., max_width: px(360), ..default() }).with_children(|c| {
        label(c, item.name(), 15., rarity_color(item.rarity));
        label(c, item.details(), 13., DIM);
        match worn {
            Some(worn) => {
                label(c, format!("Instead of {}", worn.name()), 13., rarity_color(worn.rarity));
                compare(c, &mods(worn), &mods(item));
            }
            None => compare(c, &[], &mods(item)),
        }
    });
}

/// How a bag gem would sit in the build: the free skill socket it takes.
fn gem_choice(ui: &mut ChildSpawnerCommands, m: &Merc, index: usize, gem: Gem) {
    match m.free_socket() {
        Some((slot, _)) => row(ui, |r| {
            button(r, "Socket", Action::Socket(index), false);
            let mut after = m.clone();
            after.slots[slot].skill = Some(gem);
            change(r, m, &after);
        }),
        None => label(ui, "no free skill socket", 14., DIM),
    }
}

/// Who is being edited, with the rest of the roster one tap away.
pub(crate) fn header(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    row(ui, |r| {
        const SHOWN: usize = 8;
        let first = s.merc / SHOWN * SHOWN;
        for (i, m) in p.roster.iter().enumerate().skip(first).take(SHOWN) {
            tile(r, Action::Pick(i), if i == s.merc { CHOSEN } else { IDLE }, color(m.class), |b| {
                icon(b, art.warden(m.class), 28.);
                label(b, m.name.clone(), 13., Color::WHITE);
            });
        }
        if first > 0 {
            button(r, "<", Action::Pick(first - 1), false);
        }
        if first + SHOWN < p.roster.len() {
            button(r, ">", Action::Pick(first + SHOWN), false);
        }
    });
    let m = &p.roster[s.merc];
    row(ui, |r| {
        icon(r, art.warden(m.class), 52.);
        panel(r, 260., color(m.class), |c| {
            label(c, format!("{} the {}", m.name, m.class.name()), 18., color(m.class));
            label(c, format!("Level {} ({}/{} xp) | about {:.0} DPS", m.level, m.xp, 200 * m.level, m.dps()), 14., DIM);
        });
        let points = m.points();
        let badge = |name: &str| if points > 0 { format!("{name} ({points})") } else { name.to_string() };
        for (screen, value) in [(Screen::Gear, "Gear".into()), (Screen::Gems, "Skills".into()), (Screen::Tree, badge("Passives"))] {
            button(r, value, Action::Go(screen), s.screen == screen);
        }
    });
}

fn stats(ui: &mut ChildSpawnerCommands, m: &Merc) {
    for a in &m.fighter().attacks {
        let skill = &SKILLS[a.skill];
        label(ui, skill.name, 15., GOLD);
        let line = if a.rate > 0. {
            format!("{:.1} {:?} damage | {:.2}/s | {:.1} m | {:.0}% crit", a.damage, a.kind, a.rate, a.range, a.crit * 100.)
        } else {
            format!("x{:.2} effect | {:.1} m", a.damage, a.range)
        };
        label(ui, line, 13., DIM);
        if let Some(t) = a.trigger {
            label(ui, format!("Triggered: {}, at most {:.2}/s. Not in the DPS estimate.", trigger_text(t).trim_start_matches("casts only "), a.rate), 13., GOLD);
        }
    }
}

fn item_lines(ui: &mut ChildSpawnerCommands, item: &Item) {
    ui.spawn(Node { flex_direction: FlexDirection::Column, flex_shrink: 1., max_width: px(360), ..default() }).with_children(|c| {
        label(c, item.name(), 15., rarity_color(item.rarity));
        label(c, item.details(), 13., DIM);
    });
}

pub(crate) fn gear(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    let m = &p.roster[s.merc];
    columns(ui, |cols| {
        panel(cols, 420., EDGE, |c| {
            label(c, "Equipped (tap a slot to filter the stash)", 14., DIM);
            for slot in Slot::ALL {
                let item = &m.items[slot as usize];
                let chosen = s.slot == Some(slot);
                row(c, |r| {
                    let edge = item.as_ref().map_or(EDGE, |i| rarity_color(i.rarity));
                    tile(r, Action::Slot((!chosen).then_some(slot)), if chosen { CHOSEN } else { IDLE }, edge, |b| {
                        icon(b, art.slots[slot as usize].clone(), 32.);
                    });
                    match item {
                        Some(item) => {
                            item_lines(r, item);
                            button(r, "Remove", Action::Unequip(slot as usize), false);
                        }
                        None => label(r, format!("{slot:?}: empty"), 15., DIM),
                    }
                });
            }
            stats(c, m);
        });
        panel(cols, 460., EDGE, |c| {
            // Only what this Warden can use, in the chosen slot, biggest gain first.
            let mut locked = 0;
            let mut usable: Vec<(usize, Merc, f32)> = Vec::new();
            for (i, item) in p.stash.iter().enumerate() {
                if item.class.is_some_and(|c| c != m.class) || s.slot.is_some_and(|slot| slot != item.slot) {
                    continue;
                }
                if item.level > m.level {
                    locked += 1;
                    continue;
                }
                let mut after = m.clone();
                after.items[item.slot as usize] = Some(item.clone());
                let dps = after.dps();
                usable.push((i, after, dps));
            }
            usable.sort_by(|a, b| b.2.total_cmp(&a.2));
            let what = s.slot.map_or("all slots".into(), |slot| format!("{slot:?}"));
            label(c, format!("Stash: {} you can equip ({what}), best DPS first", usable.len()), 14., DIM);
            if locked > 0 {
                label(c, format!("{locked} more need a higher level."), 13., DIM);
            }
            if usable.is_empty() {
                text(c, "Nothing to equip here yet. Maps drop items.");
            }
            paged(c, s.page, usable.len(), 4, |r, n| {
                let (i, after, _) = &usable[n];
                button(r, "Equip", Action::Equip(*i), false);
                let item = &p.stash[*i];
                candidate(r, item, m.items[item.slot as usize].as_ref());
                change(r, m, after);
            });
        });
    });
}

pub(crate) fn gems(ui: &mut ChildSpawnerCommands, s: &Session) {
    let p = &s.profile;
    let m = &p.roster[s.merc];
    columns(ui, |cols| {
        panel(cols, 420., EDGE, |c| {
            label(c, "Sockets (tap a gem to take it out)", 14., DIM);
            for (n, slot) in m.slots.iter().enumerate() {
                panel(c, 0., color(m.class), |g| {
                    row(g, |r| match slot.skill {
                        Some(gem) => colored(r, gem.name(), Action::Unsocket(n, None), CHOSEN),
                        None => label(r, "Empty skill socket", 15., DIM),
                    });
                    if let Some(gem) = slot.skill {
                        let GemKind::Skill(k) = gem.kind;
                        label(g, SKILLS[k].blurb(), 13., DIM);
                    }
                    row(g, |r| {
                        for i in 0..slot.supports.len() {
                            match slot.supports[i] {
                                Some(gem) => button(r, gem.name(), Action::Unsocket(n, Some(i)), false),
                                None if i < m.open_supports(n) => label(r, "[ open ]", 14., GOOD),
                                None => label(r, format!("[ locked until level {} ]", SUPPORT_LEVELS[i.min(SUPPORT_LEVELS.len() - 1)]), 14., DIM),
                            }
                        }
                    });
                });
            }
            stats(c, m);
        });
        panel(cols, 460., EDGE, |c| {
            label(c, format!("Gem bag ({})", p.gems.len()), 14., DIM);
            if p.gems.is_empty() {
                text(c, "No spare gems.");
            }
            let owner = |gem: Gem| gem.owner.filter(|&o| o != m.id).map(|o| p.roster.iter().find(|x| x.id == o).map_or("another Warden", |x| x.name.as_str()));
            paged(c, s.page, p.gems.len(), 2, |r, i| {
                let gem = p.gems[i];
                button(r, "Salvage", Action::SalvageGem(i), false);
                r.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2), max_width: px(360), ..default() }).with_children(|d| {
                    label(d, gem.name(), 15., Color::WHITE);
                    let GemKind::Skill(k) = gem.kind;
                    label(d, SKILLS[k].blurb(), 13., DIM);
                    match owner(gem) {
                        Some(name) => label(d, format!("bound to {name}"), 14., BAD),
                        None => gem_choice(d, m, i, gem),
                    }
                });
            });
        });
    });
}

pub(crate) fn mod_text(mods: &[Mod]) -> String {
    let pct = |v: &f32| (v * 100.).round();
    mods.iter()
        .map(|m| match m {
            Mod::Damage(v) => format!("+{}% damage", pct(v)),
            Mod::Speed(v) => format!("+{}% speed", pct(v)),
            Mod::Range(v) => format!("+{v:.1} m range"),
            Mod::Area(v) => format!("+{}% area", pct(v)),
            Mod::Pierce(n) => format!("pierce {n} more"),
            Mod::Crit(v) => format!("+{}% crit chance", pct(v)),
            Mod::CritDamage(v) => format!("+{}% crit damage", pct(v)),
            Mod::Penetration(v) => format!("{}% penetration", pct(v)),
            Mod::Slow(v) => format!("hits slow {}%", pct(v)),
            Mod::AuraEffect(v) => format!("+{}% aura and curse effect", pct(v)),
            Mod::Explode(v) => format!("kills explode for {}%", pct(v)),
            Mod::Proliferate => "burning kills spread fire".into(),
            Mod::Projectiles(n) => format!("+{n} projectile"),
            Mod::Shatter => "frozen kills shatter".into(),
            Mod::ShockJump => "shock jumps on kill".into(),
            Mod::PoisonSpread => "poisoned kills spread poison".into(),
            Mod::Ailment(v) => format!("+{}% ailment damage", pct(v)),
            Mod::Cull(v) => format!("finishes foes below {}% life", pct(v)),
            Mod::BleedSplash => "bleeding kills spread bleed".into(),
            Mod::Knockback(v) => format!("hits knock back {v:.1} m"),
            Mod::Duration(v) => format!("ground and minions last {}% longer", pct(v)),
            Mod::Convert(to) => format!("damage becomes {to:?}"),
            Mod::Flat(v) => format!("+{v:.0} damage"),
            Mod::Trigger(t) => trigger_text(*t),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// When a triggered skill is cast, and what it gives up.
fn trigger_text(t: Trigger) -> String {
    let when = match t {
        Trigger::FrozenKill => "when this Warden kills a frozen enemy".into(),
        Trigger::Kills(n) => format!("every {n} deaths in reach"),
        Trigger::Breach(share) => format!("when an enemy passes {:.0}% of the path", share * 100.),
    };
    format!("casts only {when}")
}

/// The panel under the passive tree; the tree itself is drawn with gizmos.
pub(crate) fn tree(ui: &mut ChildSpawnerCommands, s: &Session) {
    let m = &s.profile.roster[s.merc];
    panel(ui, 0., color(m.class), |c| {
        row(c, |r| {
            label(r, format!("Points to spend: {}", m.points()), 16., if m.points() > 0 { GOOD } else { DIM });
            if let Some(node) = s.node {
                let name = notable(node).map_or("Node", |n| NOTABLES[n].0);
                label(r, format!("{name}: {}", mod_text(node_mod(node))), 16., GOLD);
                if m.passives.contains(&node) {
                    label(r, "taken", 14., DIM);
                } else {
                    let mut after = m.clone();
                    after.passives.push(node);
                    change(r, m, &after);
                    if m.can_take(node) {
                        colored(r, "Take", Action::TakeNode, GO);
                    } else if m.points() > 0 {
                        label(r, "not connected yet", 14., DIM);
                    }
                }
            } else {
                text(r, "Tap a node. White ones can be taken, large ones are notables.");
            }
        });
        row(c, |r| {
            guarded(r, "Reset all", Action::Respec, s.confirm);
            button(r, format!("Zoom {}x", s.zoom), Action::Zoom, s.zoom > 1);
        });
    });
}
