//! The menus. A screen is rebuilt from scratch whenever something changes.
use crate::craft::{COMPONENTS, ORBS, RECIPES, Recipe};
use crate::data::*;
use crate::meta::{GemKind, Item, Rarity, Slot};
use crate::sim::Phase;
use crate::art::Art;
use crate::{Action, M, Screen, Session, color, rarity_color, world};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

const PAGE: usize = 6;

/// Everything a screen spawns, so it can be cleared.
#[derive(Component)]
pub(crate) struct OnScreen;

#[derive(Component)]
pub(crate) struct Status;

fn text(parent: &mut ChildSpawnerCommands, value: impl Into<String>) {
    parent.spawn((Text::new(value), TextFont { font_size: FontSize::Px(15.), ..default() }));
}

const IDLE: Color = Color::srgb(0.21, 0.2, 0.27);
const CHOSEN: Color = Color::srgb(0.52, 0.4, 0.1);
const PANEL: Color = Color::srgba(0.12, 0.11, 0.16, 0.92);

#[derive(Component)]
pub(crate) struct Shade(Color);

/// 44px is the smallest comfortable touch target.
fn button_node() -> Node {
    Node { min_height: px(44), padding: px(10).horizontal(), column_gap: px(6), align_items: AlignItems::Center, border: px(1).all(), border_radius: BorderRadius::all(px(6)), ..default() }
}

fn button(parent: &mut ChildSpawnerCommands, label: impl Into<String>, action: Action, chosen: bool) {
    let shade = if chosen { CHOSEN } else { IDLE };
    parent
        .spawn((action, Button, Hovered::default(), Shade(shade), button_node(), BackgroundColor(shade), BorderColor::all(Color::srgb(0.4, 0.37, 0.48))))
        .with_child((Text::new(label), TextFont { font_size: FontSize::Px(15.), ..default() }));
}

/// Lightens the button under the pointer.
pub(crate) fn hover(mut buttons: Query<(&Hovered, &Shade, &mut BackgroundColor), Changed<Hovered>>) {
    for (hovered, shade, mut background) in &mut buttons {
        background.0 = if hovered.0 { shade.0.mix(&Color::WHITE, 0.15) } else { shade.0 };
    }
}

fn icon(parent: &mut ChildSpawnerCommands, image: Handle<Image>, size: f32) {
    parent.spawn((ImageNode::new(image), Node { width: px(size), height: px(size), ..default() }));
}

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

fn row(parent: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    parent
        .spawn(Node { flex_wrap: FlexWrap::Wrap, column_gap: px(6), row_gap: px(6), align_items: AlignItems::Center, ..default() })
        .with_children(fill);
}

/// Text that wraps beside the buttons of its row instead of dropping below them.
fn prose(parent: &mut ChildSpawnerCommands, value: impl Into<String>) {
    let node = Node { flex_basis: px(300), flex_grow: 1., ..default() };
    parent.spawn((Text::new(value), TextFont { font_size: FontSize::Px(15.), ..default() }, node));
}

/// Shows one page of a list, with arrows when there is more.
fn paged(parent: &mut ChildSpawnerCommands, page: usize, len: usize, size: usize, mut line: impl FnMut(&mut ChildSpawnerCommands, usize)) {
    let pages = len.div_ceil(size).max(1);
    let page = page.min(pages - 1);
    for i in (page * size..len).take(size) {
        row(parent, |r| line(r, i));
    }
    if pages > 1 {
        row(parent, |r| {
            if page > 0 {
                button(r, "< Previous", Action::Page(page - 1), false);
            }
            text(r, format!("page {}/{pages}", page + 1));
            if page + 1 < pages {
                button(r, "Next >", Action::Page(page + 1), false);
            }
        });
    }
}

pub(crate) fn rebuild(mut commands: Commands, mut s: ResMut<Session>, art: Res<Art>, old: Query<Entity, With<OnScreen>>) {
    if !s.dirty {
        return;
    }
    s.dirty = false;
    s.merc = s.merc.min(s.profile.roster.len() - 1);
    for entity in &old {
        commands.entity(entity).despawn();
    }
    if s.screen == Screen::Battle {
        spawn_map(&mut commands, &s);
    }

    let root = Node {
        width: percent(100), height: percent(100), flex_direction: FlexDirection::Column,
        row_gap: px(10), padding: px(8).all(),
        justify_content: if matches!(s.screen, Screen::Battle | Screen::Tree) { JustifyContent::SpaceBetween } else { JustifyContent::FlexStart },
        ..default()
    };
    commands.spawn((OnScreen, root)).with_children(|root| {
        let column = Node { flex_direction: FlexDirection::Column, row_gap: px(6), ..default() };
        root.spawn(column.clone()).with_children(|top| header(top, &s, &art));
        root.spawn(column).with_children(|body| match s.screen {
            Screen::Maps => maps(body, &s),
            Screen::Roster => roster(body, &s, &art),
            Screen::Recruits => recruits(body, &s, &art),
            Screen::Stash => stash(body, &s, &art),
            Screen::Gear => gear(body, &s, &art),
            Screen::Gems => gems(body, &s),
            Screen::Tree => tree(body, &s),
            Screen::Spec => specs(body, &s),
            Screen::Craft => craft(body, &s),
            Screen::Commander => commander(body, &s),
            Screen::Battle => battle(body, &s, &art),
        });
    });
}

fn header(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    if s.screen != Screen::Battle {
        row(ui, |r| {
            let tabs = [(Screen::Maps, "Maps"), (Screen::Roster, "Wardens"), (Screen::Recruits, "Hire"), (Screen::Stash, "Stash"), (Screen::Commander, "Commander")];
            for (screen, label) in tabs {
                button(r, label, Action::Go(screen), s.screen == screen);
            }
            if p.run.is_some() {
                button(r, "Back to the map", Action::Go(Screen::Battle), false);
            }
            text(r, format!("Coin {} | Shards {} | Keys {} | Best tier {} | Endless wave {}", p.coin, p.shards, p.keys, p.best_tier, p.best_wave));
        });
    }
    ui.spawn((Status, Text::default(), TextFont { font_size: FontSize::Px(15.), ..default() }));
    if matches!(s.screen, Screen::Gear | Screen::Gems | Screen::Tree | Screen::Spec) {
        let m = &p.roster[s.merc];
        row(ui, |r| {
            icon(r, art.warden(m.class), 44.);
            text(r, format!("{} the {} | level {} ({} xp of {})", m.name, m.class.name(), m.level, m.xp, 200 * m.level));
            for (screen, label) in [(Screen::Gear, "Gear"), (Screen::Gems, "Gems"), (Screen::Tree, "Passives"), (Screen::Spec, "Path")] {
                button(r, label, Action::Go(screen), s.screen == screen);
            }
        });
    }
}

fn maps(ui: &mut ChildSpawnerCommands, s: &Session) {
    let p = &s.profile;
    if p.run.is_some() {
        text(ui, "A map is open. Go back to it, or leave it from there.");
        return;
    }
    text(ui, format!("Choose a map. It is used up when you start it. Orbs: {} reforge, {} augment.", p.orbs[0], p.orbs[1]));
    row(ui, |r| {
        button(r, "Free tier 1 map", Action::StartMap(None), false);
        if p.keys > 0 {
            button(r, format!("Endless map (keys: {})", p.keys), Action::StartEndless, false);
        }
    });
    paged(ui, s.page, p.maps.len(), PAGE, |r, i| {
        button(r, "Run", Action::StartMap(Some(i)), false);
        for (orb, name) in ORBS.iter().enumerate().take(2) {
            if p.orbs[orb] > 0 && p.maps[i].kind == MapKind::Normal {
                button(r, *name, Action::MapOrb(i, orb), false);
            }
        }
        text(r, p.maps[i].text());
    });
}

fn describe(m: &crate::meta::Merc) -> String {
    let traits: Vec<_> = m.traits.iter().map(|&t| TRAITS[t].name).collect();
    let sockets: Vec<_> = m.slots.iter().map(|sl| sl.supports.len().to_string()).collect();
    format!(
        "{} {} {} lv {} | +{:.1}%/level | skills {} (sockets {}) {}",
        ["Common", "Rare", "Elite"][m.rarity as usize], m.class.name(), m.name, m.level, m.growth * 100., m.slots.len(), sockets.join("/"), traits.join(", "),
    )
}

fn roster(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    text(ui, format!("Your Wardens ({}/20)", p.roster.len()));
    paged(ui, s.page, p.roster.len(), PAGE, |r, i| {
        button(r, "Build", Action::Open(i), false);
        button(r, "Dismiss", Action::Dismiss(i), false);
        icon(r, art.warden(p.roster[i].class), 44.);
        prose(r, describe(&p.roster[i]));
    });
}

fn recruits(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    text(ui, "Mercenaries for hire. The list changes after each map.");
    paged(ui, s.page, p.recruits.len(), PAGE, |r, i| {
        button(r, format!("Hire ({})", p.recruits[i].price()), Action::Hire(i), false);
        icon(r, art.warden(p.recruits[i].class), 44.);
        prose(r, describe(&p.recruits[i]));
    });
}

fn stash(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    row(ui, |r| {
        text(r, format!("Stash {}/{}", p.stash.len(), p.stash_limit()));
        button(r, format!("New drops: keep {} and better", p.filter.name()), Action::Filter, false);
        button(r, "Salvage all Common", Action::SalvageBelow(Rarity::Magic), false);
        button(r, "Salvage all but Rare", Action::SalvageBelow(Rarity::Rare), false);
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

fn gear(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let p = &s.profile;
    let m = &p.roster[s.merc];
    for slot in Slot::ALL {
        match &m.items[slot as usize] {
            Some(item) => row(ui, |r| {
                button(r, "Remove", Action::Unequip(slot as usize), false);
                item_card(r, art, item);
            }),
            None => text(ui, format!("{slot:?}: empty")),
        }
    }
    for a in m.fighter().attacks.iter().filter(|a| a.rate > 0.) {
        text(ui, format!("{}: {:.1} damage, {:.2}/s, {:.1} m", SKILLS[a.skill].name, a.damage, a.rate, a.range));
    }
    text(ui, format!("Stash ({})", p.stash.len()));
    // Only what this Warden can use.
    let usable: Vec<usize> = (0..p.stash.len()).filter(|&i| p.stash[i].class.is_none_or(|c| c == m.class) && p.stash[i].level <= m.level).collect();
    let mut usable = usable;
    usable.sort_by_key(|&i| std::cmp::Reverse((p.stash[i].rarity, p.stash[i].level)));
    paged(ui, s.page, usable.len(), 3, |r, n| {
        button(r, "Equip", Action::Equip(usable[n]), false);
        let item = &p.stash[usable[n]];
        item_card(r, art, item);
        match &m.items[item.slot as usize] {
            Some(worn) => {
                text(r, "replaces");
                item_card(r, art, worn);
            }
            None => text(r, "fills an empty slot"),
        }
    });
}

fn gems(ui: &mut ChildSpawnerCommands, s: &Session) {
    let p = &s.profile;
    let m = &p.roster[s.merc];
    for (n, slot) in m.slots.iter().enumerate() {
        row(ui, |r| {
            match slot.skill {
                Some(g) => button(r, format!("{} x", g.name()), Action::Unsocket(n, None), true),
                None => text(r, "no skill"),
            }
            for i in 0..slot.supports.len() {
                match slot.supports[i] {
                    Some(g) => button(r, format!("{} x", g.name()), Action::Unsocket(n, Some(i)), false),
                    None if i < m.open_supports(n) => text(r, "[open]"),
                    None => text(r, "[locked]"),
                }
            }
        });
    }
    text(ui, format!("Gem bag ({}). A support only works on skills it fits.", p.gems.len()));
    paged(ui, s.page, p.gems.len(), PAGE, |r, i| {
        button(r, "Socket", Action::Socket(i), false);
        button(r, "Salvage", Action::SalvageGem(i), false);
        let fits = match p.gems[i].kind {
            GemKind::Skill(k) => format!("{:?}", SKILLS[k].kind),
            GemKind::Support(k) => {
                                let skill = m.slots.iter().filter_map(|sl| sl.skill).any(|g| matches!(g.kind, GemKind::Skill(x) if m.fits(k, x)));
                (if skill { "fits a skill here" } else { "fits no skill here" }).into()
            }
        };
        text(r, format!("{} | {fits}", p.gems[i].name()));
    });
}

fn mod_text(mods: &[Mod]) -> String {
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
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn tree(ui: &mut ChildSpawnerCommands, s: &Session) {
    let m = &s.profile.roster[s.merc];
    row(ui, |r| {
        text(r, format!("{} points", m.points()));
        if let Some(node) = s.node {
            let name = notable(node).map_or("Node", |n| NOTABLES[n].0);
            text(r, format!("{name}: {}", mod_text(node_mod(node))));
            if m.can_take(node) {
                button(r, "Take", Action::TakeNode, false);
            }
        } else {
            text(r, "Tap a node. White ones can be taken.");
        }
        button(r, "Reset all", Action::Respec, false);
        button(r, format!("Zoom {}x", s.zoom), Action::Zoom, s.zoom > 1);
    });
}

fn specs(ui: &mut ChildSpawnerCommands, s: &Session) {
    let m = &s.profile.roster[s.merc];
    if m.level < SPEC_LEVEL {
        text(ui, format!("A second path opens at level {SPEC_LEVEL}."));
    }
    for (i, spec) in SPECS.iter().enumerate().filter(|(_, sp)| sp.class == m.class) {
        let chosen = m.spec == Some(i);
        row(ui, |r| {
            if m.level >= SPEC_LEVEL && !chosen {
                button(r, "Choose", Action::ChooseSpec(i), false);
            }
            text(r, format!("{}{}: casts {}", spec.name, if chosen { " (chosen)" } else { "" }, SKILLS[spec.skill].name));
        });
        for (n, node) in spec.nodes.iter().enumerate() {
            let mark = if chosen && n < m.spec_taken { "[x]" } else { "[ ]" };
            text(ui, format!("    {mark} {}", mod_text(node)));
        }
        if chosen && m.spec_taken < 5 && m.points() > 0 {
            row(ui, |r| button(r, format!("Take next ({} points)", m.points()), Action::SpecNode, false));
        }
    }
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
    text(ui, format!("Commander points: {} (1 per best tier, 3 per pinnacle win)", p.commander_points()));
    paged(ui, s.page, COMMANDER.len(), PAGE, |r, i| {
        let (name, gives, max) = COMMANDER[i];
        let rank = p.commander[i];
        if rank < max {
            button(r, format!("Buy ({})", crate::meta::Profile::commander_cost(i)), Action::Buy(i), false);
        }
        text(r, format!("{name} {rank}/{max}: {gives}"));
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
    }
}

fn battle(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art) {
    let Some(game) = &s.profile.run else { return };
    if matches!(game.phase, Phase::Won | Phase::Lost) {
        return results(ui, s, art, game.phase == Phase::Won);
    }
    if let Some(m) = s.profile.roster.get(s.merc) {
        let skills: Vec<String> = m.fighter().attacks.iter().map(|a| SKILLS[a.skill].blurb()).collect();
        text(ui, format!("{}: {}", m.name, skills.join(" | ")));
    }
    row(ui, |r| {
        // The roster can hold 20, so the bench is paged.
        let len = s.profile.roster.len();
        let page = s.page.min((len - 1) / PAGE);
        for (i, m) in s.profile.roster.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let shade = if i == s.merc { CHOSEN } else { IDLE };
            r.spawn((Action::Pick(i), Button, Hovered::default(), Shade(shade), button_node(), BackgroundColor(shade), BorderColor::all(color(m.class))))
                .with_children(|b| {
                    icon(b, art.warden(m.class), 36.);
                    b.spawn((Text::new(format!("{}\n{}", m.name, m.class.name())), TextFont { font_size: FontSize::Px(13.), ..default() }));
                });
        }
        if page > 0 {
            button(r, "<", Action::Page(page - 1), false);
        }
        if (page + 1) * PAGE < len {
            button(r, ">", Action::Page(page + 1), false);
        }
    });
    row(ui, |r| {
        match game.phase {
            Phase::Build => {
                button(r, "Start wave", Action::StartWave, false);
                button(r, "Edit build", Action::Go(Screen::Gear), false);
                button(r, "Leave map", Action::LeaveMap, false);
            }
            _ => button(r, "Leave map", Action::LeaveMap, false),
        }
        button(r, "Slower", Action::Speed(-1), false);
        button(r, "Faster", Action::Speed(1), false);
        button(r, if s.profile.auto { "Auto waves: on" } else { "Auto waves: off" }, Action::Auto, s.profile.auto);
        button(r, if s.profile.muted { "Sound: off" } else { "Sound: on" }, Action::Mute, false);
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
            if !t.items.is_empty() {
                button(r, "Open stash", Action::LeaveThen(Screen::Stash), false);
            }
        });
    });
}

/// The line that changes every frame.
pub(crate) fn refresh(s: Res<Session>, mut status: Query<&mut Text, With<Status>>) {
    let line = match (&s.screen, &s.profile.run) {
        (Screen::Battle, Some(g)) => {
            let waves = g.total_waves().map_or("endless".into(), |w| w.to_string());
            let name = match g.kind {
                MapKind::Normal => format!("Tier {} {}", g.tier, LAYOUTS[g.layout].name),
                MapKind::Pinnacle(_) => LAYOUTS[g.layout].name.to_string(),
                MapKind::Endless => "Endless".into(),
            };
            let mut line = format!(
                "{name} | Wave {}/{waves} | Gold {} | Lives {} | Enemies {} | {}x  {}",
                g.wave, g.gold, g.lives, g.enemies.len(), s.speed, s.message,
            );
            if let Some(boss) = g.enemies.iter().find_map(|e| e.boss) {
                line += &format!("\nBoss: {}", boss.name());
            }
            if g.phase == Phase::Build {
                let hint = if g.wardens.is_empty() {
                    "Pick a Warden below, then tap a numbered spot (keys: Q-Y, then 1-0).".into()
                } else if g.wave == 0 {
                    format!("Space or Start wave. First up: {}. Tap your Warden's spot again to take them back.", g.next_wave())
                } else if s.profile.auto {
                    format!("Next: {} in {:.0}...", g.next_wave(), s.countdown.ceil())
                } else {
                    format!("Next: {}. 100 gold places a Warden.", g.next_wave())
                };
                line += &format!("\n{hint}");
            }
            line
        }
        _ => s.message.clone(),
    };
    for mut text in &mut status {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
}
