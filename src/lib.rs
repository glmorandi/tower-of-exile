//! Bevy front end: draws the profile and the running map, and feeds them input.
mod art;
mod build_ui;
pub mod craft;
pub mod data;
pub mod meta;
mod save;
mod screens;
mod sfx;
pub mod sim;
mod stats_ui;
mod tutorial;
mod ui;
mod view;
mod wiki;

use bevy::camera::ScalingMode;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use data::*;
use meta::{Profile, Rarity};
use sfx::Sfx;
use sim::Phase;

const M: f32 = 60.; // world pixels per meter
const DT: f32 = 1. / 60.;
const AUTO_DELAY: f32 = 4.;

#[derive(Clone, Copy, PartialEq, Default)]
pub(crate) enum Screen {
    #[default]
    Title,
    Maps,
    Roster,
    Recruits,
    Stash,
    Gear,
    Gems,
    Tree,
    Spec,
    Craft,
    Commander,
    /// The reference pages: Wardens, skills, supports.
    Wiki(u8),
    Battle,
}

#[derive(Resource)]
pub(crate) struct Session {
    pub profile: Profile,
    pub screen: Screen,
    /// Selected Warden (index into the roster).
    pub merc: usize,
    pub page: usize,
    /// Gear slot the stash is filtered to.
    pub slot: Option<meta::Slot>,
    /// Selected passive node.
    pub node: Option<usize>,
    /// Stash item being crafted.
    pub item: usize,
    pub zoom: u32,
    pub speed: u32,
    pub message: String,
    pub dirty: bool,
    /// The statistics overlay is open over the map.
    pub stats: bool,
    /// An irreversible action waiting for its second press.
    pub confirm: Option<Action>,
    /// The wiki was opened from the title, so Esc returns there.
    from_title: bool,
    pending: f32,
    /// Sounds and a headline waiting to be shown.
    pub sounds: Vec<Sfx>,
    pub banner: Option<String>,
    /// Seconds until the next wave starts by itself.
    pub countdown: f32,
}

/// What a button does.
#[derive(Component, Clone, Copy, PartialEq)]
pub(crate) enum Action {
    Go(Screen),
    Page(usize),
    Pick(usize),
    Open(usize),
    StartMap(Option<usize>),
    LeaveMap,
    StartWave,
    /// Switch the selected Warden between shooting the leader and elites first.
    TargetOrder,
    /// Accept one of the three omens, or None to refuse them.
    Omen(Option<usize>),
    Speed(i32),
    Hire(usize),
    Dismiss(usize),
    Equip(usize),
    Unequip(usize),
    Salvage(usize),
    Filter,
    SalvageBelow(Rarity),
    SalvageGem(usize),
    Socket(usize),
    Unsocket(usize, Option<usize>),
    /// Put a bag gem where a support already is: gem, skill slot, socket.
    Swap(usize, usize, usize),
    TakeNode,
    Respec,
    Zoom,
    Craft(usize),
    Recipe(usize),
    Orb(usize),
    MapOrb(usize, usize),
    StartEndless,
    Buy(usize),
    ChooseSpec(usize),
    SpecNode,
    Mute,
    Auto,
    /// Close a finished map and go straight to a screen.
    LeaveThen(Screen),
    /// Leave the title screen.
    Play,
    Slot(Option<meta::Slot>),
    Stats,
    /// Move the tutorial to a step, or close it.
    Tutorial(Option<u8>),
}

#[bevy_main]
pub fn main() {
    let mut message = String::new();
    let profile = match save::read() {
        Some(text) => Profile::load(&text).unwrap_or_else(|| {
            save::set_aside();
            message = "The save could not be read. It was kept aside and a new game started.".into();
            new_profile()
        }),
        None => new_profile(),
    };
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Tower of Exile".into(),
                canvas: Some("#bevy".into()),
                fit_canvas_to_parent: true,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.09, 0.09, 0.11)))
        .insert_resource(Session {
            profile, screen: Screen::Title, merc: 0, page: 0, slot: None, node: None, item: 0, zoom: 1, speed: 1, message, dirty: true, stats: false, confirm: None, from_title: false, pending: 0., sounds: Vec::new(), banner: None, countdown: AUTO_DELAY,
        })
        .init_resource::<view::Fx>()
        .add_observer(activate)
        .add_systems(Startup, (setup, art::load, sfx::load))
        .add_systems(Update, (keys, pointer, advance, screens::rebuild, screens::refresh, stats_ui::overlay, ui::hover, look, view::draw, view::banner, draw_tree, draw_spots, fit_ui, sfx::play).chain())
        .run();
}

fn new_profile() -> Profile {
    // The only nondeterminism in the game: the seed of a new save.
    Profile::new(web_time())
}

#[cfg(not(target_arch = "wasm32"))]
fn web_time() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64)
}

#[cfg(target_arch = "wasm32")]
fn web_time() -> u64 {
    js_sys::Date::now() as u64
}

pub(crate) fn world((x, y): (f32, f32)) -> Vec2 {
    Vec2::new(x - sim::WIDTH / 2., sim::HEIGHT / 2. - y) * M
}

/// Zooms the passive tree towards the selected node, and lifts the map above the bottom bar.
fn look(s: Res<Session>, camera: Single<(&mut Transform, &mut Projection), With<Camera2d>>) {
    let (mut transform, mut projection) = camera.into_inner();
    let zoom = if s.screen == Screen::Tree { s.zoom } else { 1 };
    let focus = s.profile.roster.get(s.merc).map_or(Vec2::ZERO, |m| node_position(s.node.unwrap_or(class_start(m.class))));
    // The omen row makes the bottom bar taller, so the whole field has to fit above it.
    let omens = s.screen == Screen::Battle && s.profile.run.as_ref().is_some_and(|g| g.omens().is_some());
    let at = match s.screen {
        Screen::Battle => Vec2::Y * if omens { -1.08 } else { -0.5 } * M,
        _ if zoom > 1 => focus,
        _ => Vec2::ZERO,
    };
    if transform.translation.truncate() != at {
        transform.translation = at.extend(transform.translation.z);
    }
    if let Projection::Orthographic(o) = &mut *projection {
        let scale = if omens { 1.1 } else { 1. / zoom as f32 };
        if o.scale != scale {
            o.scale = scale;
        }
    }
}

pub(crate) fn node_position(node: usize) -> Vec2 {
    let (ring, spoke) = (node / SPOKES, node % SPOKES);
    let angle = spoke as f32 / SPOKES as f32 * std::f32::consts::TAU;
    // Sized and lowered to sit between the header and the panel under it.
    (Vec2::from_angle(angle) * (1.0 + ring as f32 * 0.37) - Vec2::Y * 0.65) * M
}

pub(crate) fn color(class: Class) -> Color {
    match class {
        Class::Ranger => Color::srgb(0.4, 0.8, 0.4),
        Class::Mage => Color::srgb(1., 0.45, 0.2),
        Class::Warrior => Color::srgb(0.6, 0.67, 0.73),
        Class::Templar => Color::srgb(0.4, 0.65, 1.),
    }
}

pub(crate) fn rarity_color(rarity: Rarity) -> Color {
    match rarity {
        Rarity::Normal => Color::srgb(0.82, 0.82, 0.82),
        Rarity::Magic => Color::srgb(0.45, 0.6, 1.),
        Rarity::Rare => Color::srgb(1., 0.9, 0.3),
        Rarity::Unique => Color::srgb(0.95, 0.55, 0.15),
    }
}

pub(crate) fn damage_color(kind: Damage) -> Color {
    match kind {
        Damage::Physical => Color::srgb(0.8, 0.8, 0.7),
        Damage::Fire => Color::srgb(1., 0.5, 0.1),
        Damage::Cold => Color::srgb(0.4, 0.8, 1.),
        Damage::Lightning => Color::srgb(1., 0.95, 0.3),
        Damage::Poison => Color::srgb(0.5, 0.9, 0.3),
    }
}

fn setup(mut commands: Commands, mut gizmos: ResMut<GizmoConfigStore>) {
    gizmos.config_mut::<DefaultGizmoConfigGroup>().0.line.width = 3.;
    // Extra height keeps the map clear of the top and bottom bars.
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin { min_width: sim::WIDTH * M, min_height: (sim::HEIGHT + 3.) * M },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn activate(event: On<Activate>, mut session: ResMut<Session>, actions: Query<&Action>) {
    if let Ok(&action) = actions.get(event.entity) {
        act(&mut session, action);
    }
}

fn autosave(s: &mut Session) {
    if !save::write(&s.profile.save()) {
        s.message = "Could not save the game.".into();
    }
}

/// What a single stray tap must not be able to do.
fn irreversible(p: &Profile, action: Action) -> bool {
    match action {
        // "Continue" on a finished map is also LeaveMap, and loses nothing.
        Action::LeaveMap => p.run.as_ref().is_some_and(|g| matches!(g.phase, Phase::Build | Phase::Wave)),
        Action::Dismiss(_) | Action::SalvageBelow(_) | Action::Respec => true,
        _ => false,
    }
}

/// Arms an irreversible action on its first press. Any other action disarms it.
fn held(s: &mut Session, action: Action) -> bool {
    let first = s.confirm.take() != Some(action) && irreversible(&s.profile, action);
    if first {
        s.confirm = Some(action);
        s.message = "This can't be undone. Press the button again to confirm.".into();
    }
    first
}

fn act(s: &mut Session, action: Action) {
    s.message.clear();
    s.dirty = true;
    if held(s, action) {
        return;
    }
    let merc = s.merc;
    let p = &mut s.profile;
    let in_wave = p.run.as_ref().is_some_and(|g| g.phase == Phase::Wave);
    match action {
        // Builds are locked while a wave runs.
        Action::Go(screen) if !in_wave => {
            // Changing wiki section keeps where it was opened from.
            if !matches!(s.screen, Screen::Wiki(_)) {
                s.from_title = s.screen == Screen::Title;
            }
            s.screen = screen;
            s.page = 0;
            s.node = None;
        }
        Action::Go(_) => s.message = "Wait for the wave to end.".into(),
        Action::Page(page) => s.page = page,
        Action::Pick(i) => {
            s.merc = i;
            s.node = None;
            // The battle bench keeps its page; lists in the editor start over.
            if s.screen != Screen::Battle {
                s.page = 0;
            }
        }
        Action::Play => {
            s.screen = if p.run.is_some() { Screen::Battle } else { Screen::Maps };
            s.page = 0;
        }
        Action::Stats => s.stats = !s.stats,
        Action::Tutorial(step) => {
            p.tutorial = step;
            // Replaying starts from the title, which has no tutorial card.
            if s.screen == Screen::Title {
                s.screen = if p.run.is_some() { Screen::Battle } else { Screen::Maps };
                s.page = 0;
            }
        }
        Action::Slot(slot) => (s.slot, s.page) = (slot, 0),
        Action::Open(i) => {
            s.merc = i;
            s.screen = Screen::Gear;
            s.page = 0;
        }
        Action::StartMap(i) => {
            if p.start_map(i) {
                s.screen = Screen::Battle;
            }
        }
        Action::LeaveMap => {
            p.leave_map();
            (s.screen, s.stats) = (Screen::Maps, false);
        }
        Action::Omen(pick) => {
            if let Some(g) = p.run.as_mut() {
                g.choose_omen(pick);
            }
        }
        Action::StartWave if p.run.as_ref().is_some_and(|g| g.omen_pending()) => s.message = "Choose an omen or refuse them first.".into(),
        Action::StartWave => {
            if p.start_wave() {
                let g = p.run.as_ref().unwrap();
                let boss = g.total_waves().map_or(g.wave.is_multiple_of(10), |last| g.wave == last);
                s.sounds.push(if boss { Sfx::Boss } else { Sfx::Wave });
                s.banner = Some(match (boss, g.wave.is_multiple_of(5)) {
                    (true, _) => format!("WAVE {}: BOSS", g.wave),
                    (false, true) => format!("WAVE {}: ELITE", g.wave),
                    _ => format!("WAVE {}", g.wave),
                });
            }
        }
        Action::LeaveThen(screen) => {
            p.leave_map();
            (s.screen, s.page, s.stats) = (screen, 0, false);
        }
        Action::Mute => p.muted = !p.muted,
        Action::Auto => {
            p.auto = !p.auto;
            s.countdown = AUTO_DELAY;
        }
        Action::Speed(by) => s.speed = s.speed.saturating_add_signed(by).clamp(1, 10),
        Action::Hire(i) => {
            if !p.hire(i) {
                s.message = "Not enough coin, or the roster is full.".into();
            }
        }
        Action::Dismiss(i) => {
            if p.dismiss(i) {
                s.merc = 0;
            } else {
                s.message = "You can't dismiss your last Warden, or one while a map is open.".into();
            }
        }
        Action::Equip(i) => {
            if !p.equip(merc, i) {
                s.message = "Wrong class, or the Warden's level is too low.".into();
            }
        }
        Action::Unequip(slot) => p.unequip(merc, slot),
        Action::Salvage(i) => p.salvage(i),
        Action::SalvageBelow(keep) => p.salvage_below(keep),
        Action::SalvageGem(i) => p.salvage_gem(i),
        Action::Filter => {
            p.filter = match p.filter {
                Rarity::Normal => Rarity::Magic,
                Rarity::Magic => Rarity::Rare,
                Rarity::Rare => Rarity::Unique,
                Rarity::Unique => Rarity::Normal,
            }
        }
        Action::Socket(gem) => {
            let free = p.gems.get(gem).and_then(|g| p.roster[merc].free_socket(g.kind));
            match free {
                Some((slot, support)) => {
                    if !p.socket(merc, slot, support, gem) {
                        s.message = "That gem belongs to another Warden.".into();
                    }
                }
                None => s.message = "No free socket for that gem. Remove one first.".into(),
            }
        }
        Action::Unsocket(slot, support) => p.unsocket(merc, slot, support),
        Action::Swap(gem, slot, support) => {
            if !p.socket(merc, slot, Some(support), gem) {
                s.message = "That gem belongs to another Warden.".into();
            }
        }
        Action::TakeNode => {
            if let Some(node) = s.node {
                p.take_passive(merc, node);
            }
        }
        Action::Respec => p.respec(merc),
        Action::Zoom => s.zoom = s.zoom % 3 + 1,
        Action::Craft(i) => {
            s.item = i;
            s.screen = Screen::Craft;
            s.page = 0;
        }
        Action::Recipe(r) => {
            if !p.craft(s.item, r) {
                s.message = "Missing components or shards, or it doesn't fit this item.".into();
            }
        }
        Action::Orb(orb) => {
            if !p.use_orb(s.item, orb) {
                s.message = "That orb can't be used on this item.".into();
            }
        }
        Action::MapOrb(map, orb) => {
            if !p.orb_on_map(map, orb) {
                s.message = "That orb can't be used on this map.".into();
            }
        }
        Action::TargetOrder if !in_wave => p.roster[merc].elite_first ^= true,
        Action::TargetOrder => {}
        Action::StartEndless => {
            if p.start_endless() {
                s.screen = Screen::Battle;
            }
        }
        Action::Buy(node) => {
            p.buy_commander(node);
        }
        Action::ChooseSpec(spec) => {
            p.choose_spec(merc, spec);
        }
        Action::SpecNode => {
            p.take_spec_node(merc);
        }
    }
    // Mid-wave, the save made at the start of the wave stays the resume point.
    if !in_wave || !s.profile.run.as_ref().is_some_and(|g| g.phase == Phase::Wave) {
        autosave(s);
    }
}

/// Number keys place the selected Warden, Space starts the wave.
fn keys(mut s: ResMut<Session>, keys: Res<ButtonInput<KeyCode>>) {
    use KeyCode::*;
    if keys.just_pressed(KeyM) {
        act(&mut s, Action::Mute);
    }
    if s.screen == Screen::Title && keys.just_pressed(Enter) {
        act(&mut s, Action::Play);
    }
    if s.screen == Screen::Battle && (keys.just_pressed(Tab) || (s.stats && keys.just_pressed(Escape))) {
        act(&mut s, Action::Stats);
    }
    if keys.just_pressed(Escape) && !matches!(s.screen, Screen::Title | Screen::Battle) {
        let back = match s.screen {
            Screen::Wiki(_) if s.from_title => Screen::Title,
            _ if s.profile.run.is_some() => Screen::Battle,
            _ => Screen::Maps,
        };
        act(&mut s, Action::Go(back));
    }
    if s.screen != Screen::Battle {
        return;
    }
    // Q to Y pick a Warden, so a whole defence can be set from the keyboard.
    for (i, key) in [KeyQ, KeyW, KeyE, KeyR, KeyT, KeyY].into_iter().enumerate() {
        if keys.just_pressed(key) && i < s.profile.roster.len() {
            act(&mut s, Action::Pick(i));
        }
    }
    for (key, pick) in [(KeyZ, Some(0)), (KeyX, Some(1)), (KeyC, Some(2)), (KeyV, None)] {
        if keys.just_pressed(key) {
            act(&mut s, Action::Omen(pick));
        }
    }
    if keys.just_pressed(KeyF) {
        act(&mut s, Action::Auto);
    }
    let digits = [Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9, Digit0];
    for (spot, key) in digits.into_iter().enumerate() {
        if keys.just_pressed(key) {
            place(&mut s, spot);
        }
    }
    if keys.just_pressed(Space) {
        act(&mut s, Action::StartWave);
    }
}

fn place(s: &mut Session, spot: usize) {
    let merc = s.merc;
    // Tapping the selected Warden again takes them off the field.
    if s.profile.bench(merc, spot) || s.profile.place(merc, spot) {
        s.message.clear();
        s.dirty = true;
        autosave(s);
    } else if let Some(g) = s.profile.run.as_ref() {
        s.message = if g.phase != Phase::Build {
            "Wardens move between waves."
        } else if g.wardens.iter().any(|w| w.spot == spot) {
            "That spot is taken."
        } else if g.wardens.len() >= g.cap {
            "No more Wardens fit on the field."
        } else {
            "Not enough gold."
        }
        .into();
        s.dirty = true;
    }
}

fn pointer(
    mut s: ResMut<Session>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    buttons: Query<&Hovered>,
) {
    let clicked = mouse.just_pressed(MouseButton::Left).then(|| window.cursor_position()).flatten();
    let Some(screen) = touches.iter_just_pressed().next().map(|t| t.position()).or(clicked) else { return };
    if buttons.iter().any(|h| h.0) {
        return;
    }
    let (camera, transform) = *camera;
    let Ok(at) = camera.viewport_to_world_2d(transform, screen) else { return };
    match s.screen {
        // The overlay hides the map, so taps must not reach it.
        Screen::Battle if !s.stats => {
            let Some(layout) = s.profile.run.as_ref().map(|g| g.layout) else { return };
            if let Some(spot) = LAYOUTS[layout].spots.iter().position(|p| world(*p).distance(at) <= 0.7 * M) {
                place(&mut s, spot);
            }
        }
        Screen::Tree => {
            if let Some(node) = (0..NODES).find(|&n| node_position(n).distance(at) <= 0.2 * M) {
                // A second tap on the selected node takes it.
                if s.node == Some(node) {
                    act(&mut s, Action::TakeNode);
                } else {
                    s.node = Some(node);
                    s.dirty = true;
                }
            }
        }
        _ => {}
    }
}

fn auto_may_start(g: &sim::Game) -> bool {
    g.phase == Phase::Build && g.wave > 0 && !g.wardens.is_empty() && !g.omen_pending()
}

/// Fixed timestep: speed runs more steps, so it never changes outcomes.
fn advance(mut commands: Commands, time: Res<Time>, mut s: ResMut<Session>, mut fx: ResMut<view::Fx>) {
    if s.screen != Screen::Battle {
        fx.clear(&mut commands);
        return;
    }
    let s = &mut *s;
    // Auto-start waits a moment so loot can be seen, and never starts an unmanned map.
    let ready = s.profile.auto && s.profile.run.as_ref().is_some_and(auto_may_start);
    if ready {
        s.countdown -= time.delta_secs().min(0.1);
        if s.countdown <= 0. {
            s.countdown = AUTO_DELAY;
            act(s, Action::StartWave);
        }
    } else {
        s.countdown = AUTO_DELAY;
    }
    s.pending += time.delta_secs().min(0.1) * s.speed as f32;
    while s.pending >= DT {
        s.pending -= DT;
        // Between waves the run keeps its last effects; taking them again would replay them.
        let running = s.profile.run.as_ref().is_some_and(|g| g.phase == Phase::Wave);
        let lives = s.profile.run.as_ref().map_or(0, |g| g.lives);
        let report = s.profile.step(DT);
        let Some(game) = s.profile.run.as_ref() else { break };
        if running {
            for &effect in &game.effects {
                s.sounds.push(match effect {
                    sim::Effect::Shot { .. } => Sfx::Shot,
                    sim::Effect::Blast { .. } => Sfx::Blast,
                    sim::Effect::Death { boss: true, .. } => Sfx::Blast,
                    sim::Effect::Death { .. } => Sfx::Kill,
                });
                fx.take(effect);
            }
            if game.lives < lives {
                s.sounds.push(Sfx::Leak);
                fx.hurt();
            }
            match game.phase {
                Phase::Won => s.sounds.push(Sfx::Won),
                Phase::Lost => s.sounds.push(Sfx::Lost),
                _ => {}
            }
        }
        for drop in std::mem::take(&mut s.profile.drops) {
            s.sounds.push(match drop.rarity {
                Some(Rarity::Unique) => Sfx::Unique,
                Some(Rarity::Rare) => Sfx::Rare,
                _ => Sfx::Drop,
            });
            fx.drop_at(&drop, &mut commands);
        }
        if let Some(r) = report {
            s.message = format!("Wave done: {} items, {} gems, {} maps, {} level ups.", r.items, r.gems, r.maps, r.levels);
            if !r.finds.is_empty() {
                let mut finds = r.finds.clone();
                finds.dedup();
                s.message += &format!(" Found {}.", finds.join(", "));
            }
            s.dirty = true;
            s.pending = 0.;
            if !save::write(&s.profile.save()) {
                s.message = "Could not save the game.".into();
            }
        }
    }
}

/// Menus are laid out for 1200x800; smaller and larger windows scale them.
fn fit_ui(window: Single<&Window>, mut scale: ResMut<UiScale>) {
    let fit = (window.width() / 1200.).min(window.height() / 800.).clamp(0.6, 1.5);
    if (scale.0 - fit).abs() > 0.01 {
        scale.0 = fit;
    }
}

/// Rings the free spots, and previews the chosen Warden's reach under the pointer.
fn draw_spots(s: Res<Session>, window: Single<&Window>, camera: Single<(&Camera, &GlobalTransform)>, mut gizmos: Gizmos) {
    let Some(game) = s.profile.run.as_ref().filter(|g| s.screen == Screen::Battle && g.phase == Phase::Build) else { return };
    let Some(m) = s.profile.roster.get(s.merc) else { return };
    let (camera, transform) = *camera;
    let pointer = window.cursor_position().and_then(|p| camera.viewport_to_world_2d(transform, p).ok());
    for (i, &spot) in LAYOUTS[game.layout].spots.iter().enumerate() {
        if game.wardens.iter().any(|w| w.spot == i) {
            continue;
        }
        let at = world(spot);
        gizmos.circle_2d(at, 0.5 * M, color(m.class).with_alpha(0.7));
        if pointer.is_some_and(|p| p.distance(at) <= 0.7 * M) {
            for a in &m.fighter_on(game.terrain(i)).attacks {
                gizmos.circle_2d(at, a.range * M, color(m.class));
            }
        }
    }
}

fn draw_tree(s: Res<Session>, mut gizmos: Gizmos) {
    if s.screen != Screen::Tree {
        return;
    }
    let Some(m) = s.profile.roster.get(s.merc) else { return };
    let dim = Color::srgb(0.3, 0.3, 0.3);
    for node in 0..NODES {
        let at = node_position(node);
        for other in neighbours(node).into_iter().flatten().filter(|&o| o > node) {
            let taken = m.passives.contains(&node) && m.passives.contains(&other);
            gizmos.line_2d(at, node_position(other), if taken { color(m.class) } else { dim });
        }
        let radius = if notable(node).is_some() { 0.16 } else { 0.09 } * M;
        let tint = if m.passives.contains(&node) {
            color(m.class)
        } else if m.can_take(node) {
            Color::WHITE
        } else {
            dim
        };
        gizmos.circle_2d(at, radius, tint);
        if m.passives.contains(&node) {
            gizmos.circle_2d(at, radius * 0.5, tint);
        }
        if node == class_start(m.class) {
            gizmos.circle_2d(at, radius * 1.6, color(m.class));
        }
        if s.node == Some(node) {
            gizmos.circle_2d(at, 0.24 * M, Color::srgb(1., 0.8, 0.2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_leaving_a_live_map_needs_a_second_press() {
        let mut p = Profile::new(7);
        p.start_map(None);
        assert!(irreversible(&p, Action::LeaveMap));
        p.run.as_mut().unwrap().phase = Phase::Lost;
        assert!(!irreversible(&p, Action::LeaveMap));
    }

    #[test]
    fn auto_waves_wait_for_the_omen_answer() {
        let mut p = Profile::new(7);
        p.start_map(None);
        p.place(0, 4);
        let g = p.run.as_mut().unwrap();
        g.wave = 4;
        assert!(!auto_may_start(g));
        g.choose_omen(None);
        assert!(auto_may_start(g));
    }

    #[test]
    fn only_the_same_press_twice_goes_through() {
        let mut s = Session { profile: Profile::new(7), screen: Screen::Roster, merc: 0, page: 0, slot: None, node: None, item: 0, zoom: 1, speed: 1, message: String::new(), dirty: false, stats: false, confirm: None, from_title: false, pending: 0., sounds: Vec::new(), banner: None, countdown: 0. };
        assert!(held(&mut s, Action::Dismiss(1)));
        assert!(!held(&mut s, Action::Dismiss(1)));
        // Another row, or anything else in between, asks again.
        assert!(held(&mut s, Action::Dismiss(1)));
        assert!(held(&mut s, Action::Dismiss(2)));
        assert!(!held(&mut s, Action::Go(Screen::Stash)));
        assert!(held(&mut s, Action::Dismiss(2)));
    }
}
