//! The statistics overlay: who is doing the work on this map.
use crate::art::Art;
use crate::data::SKILLS;
use crate::sim::{Game, Phase, Stat};
use crate::ui::*;
use crate::{Screen, Session, color};
use bevy::prelude::*;

/// Numbers move all the time in a wave; twice a second is readable and cheap.
const REFRESH: f32 = 0.5;

#[derive(Component)]
pub(crate) struct Overlay;

/// It holds no buttons, so rebuilding it can never swallow a click.
pub(crate) fn overlay(mut commands: Commands, time: Res<Time>, s: Res<Session>, art: Res<Art>, old: Query<Entity, With<Overlay>>, mut wait: Local<f32>) {
    let game = s.profile.run.as_ref().filter(|_| s.stats && s.screen == Screen::Battle);
    *wait -= time.delta_secs();
    let open = !old.is_empty();
    if open == game.is_some() && (!open || *wait > 0.) {
        return;
    }
    *wait = REFRESH;
    for entity in &old {
        commands.entity(entity).despawn();
    }
    let Some(game) = game else { return };
    let node = Node { position_type: PositionType::Absolute, top: px(90), width: percent(100), justify_content: JustifyContent::Center, ..default() };
    commands.spawn((Overlay, node, GlobalZIndex(10))).with_children(|root| {
        let card = Node { flex_direction: FlexDirection::Column, width: px(760), max_width: percent(96), row_gap: px(3), padding: px(14).all(), border: px(2).all(), border_radius: BorderRadius::all(px(8)), ..default() };
        root.spawn((card, BackgroundColor(Color::srgba(0.07, 0.06, 0.1, 0.96)), BorderColor::all(GOLD))).with_children(|c| body(c, &s, &art, game));
    });
}

fn number(value: f32) -> String {
    match value {
        v if v >= 1e6 => format!("{:.1}M", v / 1e6),
        v if v >= 1e3 => format!("{:.1}k", v / 1e3),
        v => format!("{v:.0}"),
    }
}

/// Portrait or indent, name, a bar for the share of all damage, then the figures.
fn line(ui: &mut ChildSpawnerCommands, portrait: Option<Handle<Image>>, name: String, tint: Color, stat: (f32, u32), total: f32) {
    let share = if total > 0. { stat.0 / total } else { 0. };
    let size = if portrait.is_some() { 15. } else { 13. };
    row(ui, |r| {
        let cell = |r: &mut ChildSpawnerCommands, width: f32, value: String, color: Color| {
            r.spawn(Node { width: px(width), ..default() }).with_children(|c| label(c, value, size, color));
        };
        // Both kinds of line lead with a box of one width, so the columns line up.
        r.spawn(Node { width: px(28), ..default() }).with_children(|lead| {
            if let Some(image) = portrait {
                icon(lead, image, 28.);
            }
        });
        cell(r, 220., name, tint);
        r.spawn((Node { width: px(180), height: px(10), ..default() }, BackgroundColor(IDLE))).with_children(|bar| {
            bar.spawn((Node { width: percent(share * 100.), height: percent(100), ..default() }, BackgroundColor(tint)));
        });
        cell(r, 70., number(stat.0), Color::WHITE);
        cell(r, 50., format!("{:.0}%", share * 100.), DIM);
        cell(r, 100., format!("{} kills", stat.1), Color::WHITE);
    });
}

fn body(ui: &mut ChildSpawnerCommands, s: &Session, art: &Art, game: &Game) {
    let t = &s.profile.tally;
    // An empty float sum is -0.0, which prints as such.
    let total: f32 = game.stats.iter().fold(0., |a, x| a + x.damage);
    let kills: u32 = game.stats.iter().map(|x| x.kills).sum();
    let phase = match game.phase {
        Phase::Build => "between waves",
        Phase::Wave => "wave running",
        Phase::Won => "won",
        Phase::Lost => "lost",
    };
    label(ui, "MAP STATISTICS  (Tab to close)", 20., GOLD);
    let time = game.time as u32;
    label(ui, format!("Wave {} ({phase}) | {}:{:02} of combat | {} damage, {:.0}/s | {kills} kills", game.wave, time / 60, time % 60, number(total), total / game.time.max(1.)), 14., DIM);
    label(ui, format!("Lives {} ({} lost) | Gold {} | Wardens {}/{} | Found {} items, {} gems, {} maps, {} level ups", game.lives, game.leaked, game.gold, game.wardens.len(), game.cap, t.items.len(), t.gems, t.maps, t.levels), 14., DIM);
    if game.stats.is_empty() {
        text(ui, "No damage yet. Start a wave.");
        return;
    }

    // Every Warden that has dealt damage, best first, each with their skills.
    let sum = |list: &[&Stat]| list.iter().fold((0., 0), |a, x| (a.0 + x.damage, a.1 + x.kills));
    let mut owners: Vec<(u32, Vec<&Stat>)> = Vec::new();
    for stat in &game.stats {
        match owners.iter_mut().find(|o| o.0 == stat.by.owner) {
            Some(o) => o.1.push(stat),
            None => owners.push((stat.by.owner, vec![stat])),
        }
    }
    owners.sort_by(|a, b| sum(&b.1).0.total_cmp(&sum(&a.1).0));
    let name = |id: u32| s.profile.roster.iter().find(|m| m.id == id);
    let killer = owners.iter().max_by_key(|o| sum(&o.1).1).and_then(|o| name(o.0));
    if let (Some(top), Some(killer)) = (name(owners[0].0), killer) {
        label(ui, format!("Most damage: {} | Most kills: {}", top.name, killer.name), 16., GOOD);
    }
    for (id, mut skills) in owners {
        let merc = name(id);
        let (title, tint) = merc.map_or(("Dismissed".to_string(), DIM), |m| (format!("{} ({})", m.name, m.class.name()), color(m.class)));
        // A dismissed Warden has no portrait left to show.
        line(ui, merc.map(|m| art.warden(m.class)), title, tint, sum(&skills), total);
        skills.sort_by(|a, b| b.damage.total_cmp(&a.damage));
        for x in skills {
            line(ui, None, format!("  {}", SKILLS[x.by.skill].name), tint.with_alpha(0.7), (x.damage, x.kills), total);
        }
    }
    label(ui, "Ailments and death blasts count for the skill that caused them. Auras and curses show up in others' numbers.", 12., DIM);
}
