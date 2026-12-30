//! The menus. A screen is rebuilt from scratch whenever something changes.
use crate::craft::{COMPONENTS, ORBS, RECIPES, Recipe};
use crate::data::*;
use crate::meta::{Item, Profile, Rarity, required_level};
use crate::sim::Phase;
use crate::art::Art;
use crate::build_ui;
use crate::tutorial;
use crate::wiki::wiki;
use crate::ui::*;
use crate::{Action, M, Screen, Session, color, rarity_color, world};
use bevy::prelude::*;

const PAGE: usize = 6;

/// Everything a screen spawns, so it can be cleared.
#[derive(Component)]
pub(crate) struct OnScreen;

#[derive(Component)]
pub(crate) struct Status;

/// The answer to the last action, apart from the running numbers so it stands out.
#[derive(Component)]
pub(crate) struct Notice;

/// An item as a card: its picture, its name in the rarity colour, what it does.
fn item_card(parent: &mut ChildSpawnerCommands, art: &Art, item: &Item) {
    let node = Node { column_gap: px(8), padding: px(6).all(), align_items: AlignItems::Center, border: px(2).left(), flex_shrink: 1., ..default() };
    parent.spawn((node, BackgroundColor(PANEL), BorderColor::all(rarity_color(item.rarity)))).with_children(|card| {
        icon(card, art.slots[item.slot as usize].clone(), 32.);
        card.spawn(Node { flex_direction: FlexDirection::Column, max_width: px(620), ..default() }).with_children(|c| {
            c.spawn((Text::new(item.name()), TextFont { font_size: FontSize::Px(15.), ..default() }, TextColor(rarity_color(item.rarity))));
            c.spawn((Text::new(item.details()), TextFont { font_size: FontSize::Px(13.), ..default() }, TextColor(Color::srgb(0.75, 0.75, 0.78))));
        });
    });
}

pub(crate) fn rebuild(mut commands: Commands, mut s: ResMut<Session>, art: Res<Art>, old: Query<Entity, With<OnScreen>>) {
    if !s.dirty {
        return;
    }
    s.dirty = false;
    s.merc = s.merc.min(s.profile.roster.len() - 1);
    tutorial::advance(&mut s);
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if s.screen == Screen::Battle {
        spawn_map(&mut commands, &s);
    }

    let root = Node {
        width: percent(100), height: percent(100), flex_direction: FlexDirection::Column,
        row_gap: px(10), padding: px(8).all(), overflow: Overflow::clip(),
        justify_content: match s.screen {
            Screen::Battle | Screen::Tree => JustifyContent::SpaceBetween,
            Screen::Title => JustifyContent::Center,
            _ => JustifyContent::FlexStart,
        },
        ..default()
    };
    commands.spawn((OnScreen, root)).with_children(|root| {
        if s.screen == Screen::Title {
            return title(root, &s, &art);
        }
        let column = Node { flex_direction: FlexDirection::Column, row_gap: px(6), ..default() };
        // Where the card would push or cover what it explains, it floats above the screen.
        let floating = matches!(s.screen, Screen::Gear | Screen::Gems | Screen::Tree | Screen::Spec);
        root.spawn(column.clone()).with_children(|top| {
            header(top, &s, &art);
            if !floating {
                tutorial::card(top, &s);
            }
        });
        root.spawn(column).with_children(|body| match s.screen {
            Screen::Title => {}
            Screen::Maps => maps(body, &s),
            Screen::Roster => roster(body, &s, &art),
            Screen::Recruits => recruits(body, &s, &art),
            Screen::Stash => stash(body, &s, &art),
            Screen::Gear => build_ui::gear(body, &s, &art),
            Screen::Gems => build_ui::gems(body, &s),
            Screen::Tree => build_ui::tree(body, &s),
            Screen::Spec => build_ui::specs(body, &s),
            Screen::Craft => craft(body, &s),
            Screen::Commander => commander(body, &s),
            Screen::Wiki(section) => wiki(body, section, s.page, &art),
            Screen::Battle => battle(body, &s, &art),
        });
        // Spawned last so that it is drawn on top.
        if floating {
            tutorial::card(root, &s);
        }
    });
}

/// The first thing a player sees: what the game is, and one button to get going.
fn title(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    let node = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(16), ..default() };
    ui.spawn(node).with_children(|c| {
        label(c, "TOWER OF EXILE", 56., GOLD);
        label(c, "Place exiled Wardens. Grow their builds. Hold the road.", 18., DIM);
        // Not a `row`: its wrapping dropped the last Warden behind the start button.
        c.spawn(Node { column_gap: px(6), ..default() }).with_children(|r| {
            for class in Class::ALL {
                icon(r, art.warden(class), 72.);
            }
        });
        let fresh = p.best_tier == 0 && p.run.is_none();
        let start = if p.run.is_some() { "Return to the map" } else if fresh { "Start playing" } else { "Continue" };
        tile(c, Action::Play, GO, GOLD, |b| label(b, format!("  {start}  (Enter)  "), 24., Color::WHITE));
        // A save that could not be loaded is reported before Play clears the message.
        if !s.message.is_empty() {
            label(c, s.message.clone(), 16., BAD);
        }
        if !fresh {
            label(c, format!("Best tier {} | {} Wardens | {} coin", p.best_tier, p.roster.len(), p.coin), 15., DIM);
        }
        columns(c, |cols| {
            for (head, body) in [("1. Pick a map", "Higher tiers hit harder and drop better loot."), ("2. Place Wardens", "Tap a spot on the road side, then start the wave."), ("3. Grow the build", "Gear, skill gems, passives and a second path.")] {
                panel(cols, 220., EDGE, |card| {
                    label(card, head, 16., GOLD);
                    label(card, body, 14., DIM);
                });
            }
        });
        row(c, |r| {
            button(r, if p.muted { "Sound: off (M)" } else { "Sound: on (M)" }, Action::Mute, false);
            button(r, "Wiki", Action::Go(Screen::Wiki(0)), false);
            if p.tutorial.is_none() {
                button(r, "Play the tutorial", Action::Tutorial(Some(0)), false);
            }
        });
        label(c, format!("v{}", env!("CARGO_PKG_VERSION")), 12., DIM);
    });
}

fn header(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    let build = matches!(s.screen, Screen::Gear | Screen::Gems | Screen::Tree | Screen::Spec);
    if s.screen != Screen::Battle {
        row(ui, |r| {
            button(r, "Title", Action::Go(Screen::Title), false);
            let tabs = [(Screen::Maps, "Maps"), (Screen::Roster, "Wardens"), (Screen::Recruits, "Hire"), (Screen::Stash, "Stash"), (Screen::Commander, "Commander")];
            for (screen, value) in tabs {
                button(r, value, Action::Go(screen), s.screen == screen);
            }
            button(r, "Wiki", Action::Go(Screen::Wiki(0)), matches!(s.screen, Screen::Wiki(_)));
            if p.run.is_some() {
                colored(r, "Back to the map (Esc)", Action::Go(Screen::Battle), GO);
            }
            label(r, format!("Coin {} | Shards {} | Keys {} | Best tier {} | Endless wave {}", p.coin, p.shards, p.keys, p.best_tier, p.best_wave), 14., DIM);
        });
    }
    let status = (Status, Text::default(), TextFont { font_size: FontSize::Px(15.), ..default() });
    let notice = (Notice, Text::default(), TextFont { font_size: FontSize::Px(16.), ..default() }, TextColor(GOLD));
    if s.screen == Screen::Battle {
        let node = Node { flex_direction: FlexDirection::Column, align_self: AlignSelf::FlexStart, padding: UiRect::axes(px(8), px(4)), border_radius: BorderRadius::all(px(8)), ..default() };
        ui.spawn((node, BackgroundColor(PANEL))).with_children(|hud| {
            hud.spawn(status);
            hud.spawn(notice);
        });
    } else {
        ui.spawn(notice);
    }
    if build {
        build_ui::header(ui, s, art);
    }
}

fn maps(ui: &mut ChildSpawnerCommands, s: &Session) {
    let p = &s.profile;
    if p.run.is_some() {
        text(ui, "A map is open. Go back to it, or leave it from there.");
        return;
    }
    let best = p.roster.iter().map(|m| m.level).max().unwrap_or(1);
    label(ui, format!("Choose a map. It is used up when you start it. Orbs: {} reforge, {} augment.", p.orbs[0], p.orbs[1]), 14., DIM);
    columns(ui, |cols| {
        panel(cols, 250., GOOD, |c| {
            label(c, "Tier 1", 22., GOOD);
            label(c, "Always free. No modifiers.", 14., DIM);
            row(c, |r| colored(r, "Run", Action::StartMap(None), GO));
        });
        if p.keys > 0 {
            panel(cols, 250., GOLD, |c| {
                label(c, "Endless", 22., GOLD);
                label(c, format!("Waves until you fall. Keys: {}. Best wave {}.", p.keys, p.best_wave), 14., DIM);
                colored(c, "Run", Action::StartEndless, GO);
            });
        }
        let page = s.page.min(p.maps.len().saturating_sub(1) / PAGE);
        for (i, map) in p.maps.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let needs = required_level(map.tier);
            let hard = needs > best;
            panel(cols, 250., if hard { BAD } else { EDGE }, |c| {
                let name = match map.kind {
                    MapKind::Pinnacle(n) => format!("Pinnacle: {}", LAYOUTS[NORMAL_LAYOUTS + n as usize].name),
                    _ => format!("Tier {}", map.tier),
                };
                label(c, name, 22., if map.kind == MapKind::Normal { Color::WHITE } else { GOLD });
                label(c, format!("Gear level {needs}{}", if hard { ": above your Wardens" } else { "" }), 14., if hard { BAD } else { DIM });
                for m in &map.mods {
                    label(c, format!("- {}", m.name()), 14., Color::WHITE);
                }
                if let Some(family) = map.family {
                    label(c, format!("! {}", family.warning()), 14., BAD);
                }
                row(c, |r| {
                    colored(r, "Run", Action::StartMap(Some(i)), GO);
                    for (orb, name) in ORBS.iter().enumerate().take(2) {
                        if p.orbs[orb] > 0 && map.kind == MapKind::Normal {
                            button(r, *name, Action::MapOrb(i, orb), false);
                        }
                    }
                });
            });
        }
    });
    let pages = p.maps.len().div_ceil(PAGE);
    if pages > 1 {
        let page = s.page.min(pages - 1);
        row(ui, |r| {
            if page > 0 {
                button(r, "< Previous", Action::Page(page - 1), false);
            }
            text(r, format!("maps page {}/{pages}", page + 1));
            if page + 1 < pages {
                button(r, "Next >", Action::Page(page + 1), false);
            }
        });
    }
}

/// A mercenary as two lines: who they are, in the rarity colour, then what they bring.
fn describe(parent: &mut ChildSpawnerCommands, m: &crate::meta::Merc) {
    let traits: Vec<_> = m.traits.iter().map(|&t| TRAITS[t].name).collect();
    let sockets: Vec<_> = m.slots.iter().map(|sl| sl.supports.len().to_string()).collect();
    let tint = [Rarity::Normal, Rarity::Rare, Rarity::Unique].map(rarity_color)[m.rarity as usize];
    parent.spawn(Node { flex_direction: FlexDirection::Column, flex_basis: px(300), flex_grow: 1., ..default() }).with_children(|c| {
        label(c, format!("{} | {} {}, level {}", m.name, ["Common", "Rare", "Elite"][m.rarity as usize], m.class.name(), m.level), 16., tint);
        label(c, format!("+{:.1}%/level | skills {} (sockets {})", m.growth * 100., m.slots.len(), sockets.join("/")), 13., DIM);
        if !traits.is_empty() {
            label(c, traits.join(", "), 13., Color::WHITE);
        }
    });
}

fn roster(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    text(ui, format!("Your Wardens ({}/20)", p.roster.len()));
    paged(ui, s.page, p.roster.len(), PAGE, |r, i| {
        button(r, "Build", Action::Open(i), false);
        guarded(r, "Dismiss", Action::Dismiss(i), s.confirm);
        icon(r, art.warden(p.roster[i].class), 44.);
        describe(r, &p.roster[i]);
    });
}

fn recruits(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    text(ui, "Mercenaries for hire. The list changes after each map.");
    paged(ui, s.page, p.recruits.len(), PAGE, |r, i| {
        let price = p.recruits[i].price();
        // Still pressable when unaffordable, so the press can say why.
        let short = p.coin < price;
        tile(r, Action::Hire(i), if short { PANEL } else { IDLE }, EDGE, |b| {
            label(b, if short { format!("Hire ({price}): not enough coin") } else { format!("Hire ({price})") }, 15., if short { DIM } else { Color::WHITE });
        });
        icon(r, art.warden(p.recruits[i].class), 44.);
        describe(r, &p.recruits[i]);
    });
}

fn stash(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    row(ui, |r| {
        text(r, format!("Stash {}/{}", p.stash.len(), p.stash_limit()));
        button(r, format!("New drops: keep {} and better", p.filter.name()), Action::Filter, false);
        guarded(r, "Salvage all Common", Action::SalvageBelow(Rarity::Magic), s.confirm);
        guarded(r, "Salvage all but Rare", Action::SalvageBelow(Rarity::Rare), s.confirm);
    });
    // Best first.
    let mut order: Vec<usize> = (0..p.stash.len()).collect();
    order.sort_by_key(|&i| std::cmp::Reverse((p.stash[i].rarity, p.stash[i].level)));
    paged(ui, s.page, order.len(), PAGE, |r, n| {
        let i = order[n];
        button(r, "Salvage", Action::Salvage(i), false);
        button(r, "Craft", Action::Craft(i), false);
        item_card(r, art, &p.stash[i]);
    });
}

fn craft(ui: &mut ChildSpawnerCommands, s: &Session) {
    let p = &s.profile;
    let Some(item) = p.stash.get(s.item) else {
        text(ui, "Pick an item from the stash.");
        return;
    };
    text(ui, item.text());
    let parts: Vec<_> = COMPONENTS.iter().zip(p.components).map(|(n, c)| format!("{n} {c}")).collect();
    text(ui, format!("{} | shards {}", parts.join(", "), p.shards));
    row(ui, |r| {
        for (i, name) in ORBS.iter().enumerate() {
            button(r, format!("{name} orb ({})", p.orbs[i]), Action::Orb(i), false);
        }
    });
    text(ui, "Recipes add one bonus, replacing an earlier crafted one.");
    let usable: Vec<usize> = p.recipes.iter().copied().filter(|&r| Recipe::fits(r, item.slot)).collect();
    paged(ui, s.page, usable.len(), PAGE, |r, n| {
        let recipe = &RECIPES[usable[n]];
        button(r, "Craft", Action::Recipe(usable[n]), false);
        text(r, format!("{}: {} {} + {} shards", recipe.name, recipe.amount, COMPONENTS[recipe.component], recipe.shards));
    });
}

fn commander(ui: &mut ChildSpawnerCommands, s: &Session) {
    let p = &s.profile;
    label(ui, format!("Commander skill tree | Points: {} (1 per best tier, 3 per pinnacle win)", p.commander_points()), 16., GOLD);
    label(ui, "Bonuses for every Warden. A skill opens once the one above it has a rank.", 14., DIM);
    columns(ui, |cols| {
        for (branch, path) in COMMANDER_BRANCHES {
            let node = Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, flex_basis: px(300), flex_grow: 1., max_width: px(420), ..default() };
            cols.spawn(node).with_children(|c| {
                label(c, branch, 18., Color::WHITE);
                for i in path {
                    // The line from the skill above; it lights up once the way is open.
                    let link = if commander_parent(i).is_some() && p.commander_open(i) { GOLD } else { EDGE };
                    c.spawn((Node { width: px(4), height: px(22), ..default() }, BackgroundColor(link)));
                    skill_node(c, p, i);
                }
            });
        }
    });
}

fn skill_node(ui: &mut ChildSpawnerCommands, p: &Profile, i: usize) {
    let (name, gives, max) = COMMANDER[i];
    let (rank, cost) = (p.commander[i], Profile::commander_cost(i));
    let open = p.commander_open(i);
    let state = match commander_parent(i) {
        _ if rank == max => "Complete".to_string(),
        Some(parent) if !open => format!("Locked: needs {}", COMMANDER[parent].0),
        _ if p.commander_points() < cost => format!("Costs {cost}: not enough points"),
        _ => format!("Tap to learn (costs {cost})"),
    };
    let ready = open && rank < max && p.commander_points() >= cost;
    let shade = if rank == max { CHOSEN } else if rank > 0 { GO } else if open { IDLE } else { PANEL };
    let edge = if ready { GOOD } else if rank > 0 { GOLD } else { EDGE };
    tile(ui, Action::Buy(i), shade, edge, |t| {
        t.spawn(Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, width: px(260), padding: px(6).vertical(), ..default() }).with_children(|c| {
            label(c, format!("{name} {rank}/{max}"), 16., if open { Color::WHITE } else { DIM });
            label(c, gives, 13., DIM);
            label(c, state, 13., if ready { GOOD } else { DIM });
        });
    });
}

/// Spot numbers and Warden names; the pictures are drawn by `view`.
fn spawn_map(commands: &mut Commands, s: &Session) {
    let Some(game) = &s.profile.run else { return };
    let small = TextFont { font_size: FontSize::Px(13.), ..default() };
    for (i, spot) in LAYOUTS[game.layout].spots.iter().enumerate() {
        let w = game.wardens.iter().find(|w| w.spot == i);
        let (label, tint) = match w {
            Some(w) => (s.profile.roster.iter().find(|m| m.id == w.fighter.id).map_or(String::new(), |m| m.name.clone()), color(w.fighter.class)),
            None => (((i + 1) % 10).to_string(), Color::srgb(0.85, 0.85, 0.85)),
        };
        let below = if w.is_some() { 0.55 } else { 0.05 };
        commands.spawn((OnScreen, Text2d::new(label), small.clone(), TextColor(tint), Transform::from_translation((world(*spot) - Vec2::Y * below * M).extend(8.8))));
        if let Some(t) = game.terrain(i) {
            let note = format!("{}\n{}", t.name(), t.effect());
            // Under the spot, or over it along the bottom edge so it stays on the field.
            let lift = if spot.1 > 8. { 1.15 } else { -(below + 0.5) };
            let at = Transform::from_translation((world(*spot) + Vec2::Y * lift * M).extend(8.8));
            commands.spawn((OnScreen, Text2d::new(note), TextFont { font_size: FontSize::Px(11.), ..default() }, TextLayout::justify(Justify::Center), TextColor(Color::srgb(1., 0.85, 0.45)), at));
        }
    }
}

fn battle(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let Some(game) = &s.profile.run else { return };
    if matches!(game.phase, Phase::Won | Phase::Lost) {
        return results(ui, s, art, game.phase == Phase::Won);
    }
    panel(ui, 0., EDGE, |bar| {
        if let Some(m) = s.profile.roster.get(s.merc) {
            let skills: Vec<String> = m.fighter().attacks.iter().map(|a| SKILLS[a.skill].blurb()).collect();
            label(bar, format!("{}: {}", m.name, skills.join(" | ")), 14., color(m.class));
        }
        row(bar, |r| {
            // The roster can hold 20, so the bench is paged.
            let len = s.profile.roster.len();
            let page = s.page.min((len - 1) / PAGE);
            for (i, m) in s.profile.roster.iter().enumerate().skip(page * PAGE).take(PAGE) {
                let placed = game.wardens.iter().any(|w| w.fighter.id == m.id);
                tile(r, Action::Pick(i), if i == s.merc { CHOSEN } else { IDLE }, color(m.class), |b| {
                    icon(b, art.warden(m.class), 36.);
                    let key = ["Q", "W", "E", "R", "T", "Y"].get(i).copied().unwrap_or("-");
                    label(b, format!("{} [{key}]\n{}", m.name, if placed { "on the field" } else { m.class.name() }), 13., if placed { GOOD } else { Color::WHITE });
                });
            }
            if page > 0 {
                button(r, "<", Action::Page(page - 1), false);
            }
            if (page + 1) * PAGE < len {
                button(r, ">", Action::Page(page + 1), false);
            }
        });
        if let Some(offer) = game.omens() {
            let answered = !game.omen_pending();
            row(bar, |r| {
                for (i, (omen, key)) in offer.into_iter().zip(["Z", "X", "C"]).enumerate() {
                    button(r, format!("[{key}] {}\nfor {}", omen.curse.name(), omen.prize.name()), Action::Omen(Some(i)), answered && game.omen == Some(omen));
                }
                button(r, "[V] Refuse all", Action::Omen(None), answered && game.omen.is_none());
            });
        }
        row(bar, |r| {
            if game.phase == Phase::Build {
                colored(r, "Start wave (Space)", Action::StartWave, GO);
                button(r, "Edit build", Action::Open(s.merc), false);
                if let Some(m) = s.profile.roster.get(s.merc) {
                    let order = if m.elite_first { "Target: elite/boss" } else { "Target: front" };
                    button(r, order, Action::TargetOrder, m.elite_first);
                }
            }
            button(r, "Slower", Action::Speed(-1), false);
            button(r, "Faster", Action::Speed(1), false);
            button(r, if s.profile.auto { "Auto waves: on" } else { "Auto waves: off" }, Action::Auto, s.profile.auto);
            button(r, if s.profile.muted { "Sound: off" } else { "Sound: on" }, Action::Mute, false);
            button(r, "Stats (Tab)", Action::Stats, s.stats);
            guarded(r, "Leave map", Action::LeaveMap, s.confirm);
        });
    });
}

/// The end of a map: what it cost, what it gave, and the best finds.
fn results(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art, won: bool) {
    let t = &s.profile.tally;
    let node = Node { flex_direction: FlexDirection::Column, align_self: AlignSelf::Center, row_gap: px(6), padding: px(14).all(), border: px(2).all(), border_radius: BorderRadius::all(px(8)), ..default() };
    let edge = if won { Color::srgb(0.85, 0.7, 0.2) } else { Color::srgb(0.7, 0.15, 0.2) };
    ui.spawn((node, BackgroundColor(Color::srgba(0.07, 0.06, 0.1, 0.96)), BorderColor::all(edge))).with_children(|p| {
        p.spawn((Text::new(if won { "MAP WON" } else { "MAP LOST" }), TextFont { font_size: FontSize::Px(28.), ..default() }, TextColor(edge)));
        let coin = i64::from(s.profile.coin) - i64::from(t.coin_before);
        text(p, format!("{} kills | {coin:+} coin | {} level ups", t.kills, t.levels));
        text(p, format!("{} items, {} gems, {} maps kept", t.items.len(), t.gems, t.maps));
        if !won {
            text(p, "Try a lower tier, better gear or another Warden mix.");
        }
        let mut best: Vec<&Item> = t.items.iter().collect();
        best.sort_by_key(|i| std::cmp::Reverse((i.rarity, i.affixes.len())));
        for item in best.into_iter().take(3) {
            item_card(p, art, item);
        }
        row(p, |r| {
            button(r, "Continue", Action::LeaveMap, true);
            button(r, "Stats (Tab)", Action::Stats, s.stats);
            if !t.items.is_empty() {
                button(r, "Open stash", Action::LeaveThen(Screen::Stash), false);
            }
        });
    });
}

/// The line that changes every frame.
pub(crate) fn refresh(s: Res<Session>, mut status: Query<&mut Text, With<Status>>, mut notice: Query<&mut Text, (With<Notice>, Without<Status>)>) {
    for mut text in &mut notice {
        if text.0 != s.message {
            text.0.clone_from(&s.message);
        }
    }
    let line = match (&s.screen, &s.profile.run) {
        (Screen::Battle, Some(g)) => {
            let waves = g.total_waves().map_or("endless".into(), |w| w.to_string());
            let name = match g.kind {
                MapKind::Normal => format!("Tier {} {}", g.tier, LAYOUTS[g.layout].name),
                MapKind::Pinnacle(_) => LAYOUTS[g.layout].name.to_string(),
                MapKind::Endless => "Endless".into(),
            };
            let mut line = format!(
                "{name} | Wave {}/{waves} | Gold {} | Lives {} | Enemies {} | {}x",
                g.wave, g.gold, g.lives, g.enemies.len(), s.speed,
            );
            if let Some(boss) = g.enemies.iter().find_map(|e| e.boss) {
                line += &format!("\nBoss: {}", boss.name());
            }
            if let Some(o) = g.omen().filter(|_| g.phase == Phase::Wave) {
                line += &format!("\nOmen: {} for {}", o.curse.name(), o.prize.name());
            }
            if g.phase == Phase::Build {
                let hint = if g.wardens.is_empty() {
                    "Pick a Warden below, then tap a numbered spot (keys: Q-Y, then 1-0).".into()
                } else if g.wave == 0 {
                    format!("Space or Start wave. First up: {}. Tap your Warden's spot again to take them back.", g.next_wave())
                } else if g.omen_pending() {
                    format!("Next: {}.\nOmens: take a harder wave for a prize, or refuse, to go on.", g.next_wave())
                } else if s.profile.auto {
                    format!("Next: {} in {:.0}...", g.next_wave(), s.countdown.ceil())
                } else {
                    format!("Next: {}. 100 gold places a Warden.", g.next_wave())
                };
                line += &format!("\n{hint}");
            }
            line
        }
        _ => return,
    };
    for mut text in &mut status {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}
