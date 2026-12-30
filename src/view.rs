//! The battlefield: sprites rebuilt each frame from a pool, plus sparks, shots and dropped loot.
use crate::art::{self, Art};
use crate::data::*;
use crate::meta::{Drop, Rarity, Slot};
use crate::sim::{self, Effect, Game};
use crate::{M, Screen, Session, color, damage_color, rarity_color, world};
use bevy::prelude::*;
use std::collections::VecDeque;

/// A sprite that is reused from frame to frame.
#[derive(Component)]
pub(crate) struct Pooled;

#[derive(Component)]
pub(crate) struct DropLabel;

struct Spark {
    at: Vec2,
    speed: Vec2,
    color: Color,
    size: f32,
    left: f32,
}

struct Shot {
    from: Vec2,
    to: Vec2,
    kind: Damage,
    age: f32,
}

struct Stain {
    at: Vec2,
    size: f32,
    left: f32,
}

struct Ground {
    at: Vec2,
    rarity: Option<Rarity>,
    slot: Option<Slot>,
    name: String,
    age: f32,
    label: Option<Entity>,
}

/// Purely cosmetic state: nothing here changes a run.
#[derive(Resource, Default)]
pub(crate) struct Fx {
    sparks: Vec<Spark>,
    shots: Vec<Shot>,
    rings: Vec<(Vec2, Damage, f32)>,
    drops: Vec<Ground>,
    stains: VecDeque<Stain>,
    shake: f32,
    flash: f32,
    time: f32,
}

const SHOT_TIME: f32 = 0.12;
const DROP_TIME: f32 = 8.;
/// Weaker loot gives way first when the ground fills up.
const MAX_DROPS: usize = 14;
const MAX_SPARKS: usize = 600;
const STAIN_TIME: f32 = 8.;
/// The oldest remains go first.
const MAX_STAINS: usize = 150;

impl Fx {
    pub fn clear(&mut self, commands: &mut Commands) {
        for d in self.drops.drain(..) {
            if let Some(e) = d.label {
                commands.entity(e).despawn();
            }
        }
        self.sparks.clear();
        self.shots.clear();
        self.rings.clear();
        self.stains.clear();
        self.shake = 0.;
    }

    pub fn hurt(&mut self) {
        self.flash = 0.35;
    }

    fn burst(&mut self, at: Vec2, color: Color, count: usize, reach: f32) {
        for i in 0..count {
            if self.sparks.len() >= MAX_SPARKS {
                return;
            }
            // Golden-angle spread: even, and no random numbers.
            let n = self.sparks.len() + i;
            let speed = Vec2::from_angle(n as f32 * 2.4) * reach * (0.5 + (n % 5) as f32 * 0.15) * M;
            self.sparks.push(Spark { at, speed, color, size: 0.12 * M, left: 0.35 });
        }
    }

    pub fn take(&mut self, effect: Effect) {
        match effect {
            Effect::Shot { kind, from, to } => {
                if self.shots.len() < 200 {
                    self.shots.push(Shot { from: world(from), to: world(to), kind, age: 0. });
                }
            }
            Effect::Blast { kind, at } => {
                if self.rings.len() < 60 {
                    self.rings.push((world(at), kind, 0.2));
                }
                self.burst(world(at), damage_color(kind), 6, 3.);
            }
            Effect::Death { at, elite, boss, .. } => {
                if self.stains.len() >= MAX_STAINS {
                    self.stains.pop_front();
                }
                let size = if boss { 2. } else if elite { 1.1 } else { 0.55 };
                self.stains.push_back(Stain { at: world(at), size, left: STAIN_TIME });
                let blood = Color::srgb(0.75, 0.12, 0.15);
                if boss {
                    self.shake = 0.6;
                    self.burst(world(at), Color::srgb(1., 0.85, 0.3), 80, 5.);
                } else if elite {
                    self.shake = self.shake.max(0.25);
                    self.burst(world(at), Color::srgb(0.8, 0.5, 1.), 24, 3.5);
                } else {
                    self.burst(world(at), blood, 4, 2.);
                }
            }
        }
    }

    pub fn drop_at(&mut self, d: &Drop, commands: &mut Commands) {
        // Scatter so a shower does not stack on one point.
        let n = self.drops.len();
        let at = world(d.at) + Vec2::from_angle(n as f32 * 2.4) * (0.2 + (n % 3) as f32 * 0.2) * M;
        if self.drops.len() >= MAX_DROPS {
            // Keys, maps, orbs and gems matter as much as a Rare.
            let rank = |r: Option<Rarity>| r.unwrap_or(Rarity::Rare);
            let weakest = (0..self.drops.len()).min_by_key(|&i| rank(self.drops[i].rarity)).unwrap();
            if rank(self.drops[weakest].rarity) >= rank(d.rarity) {
                return;
            }
            if let Some(e) = self.drops.remove(weakest).label {
                commands.entity(e).despawn();
            }
        }
        // Common loot stays quiet; anything better gets its name shown.
        let label = (d.rarity != Some(Rarity::Normal)).then(|| {
            commands
                .spawn((
                    DropLabel,
                    Text2d::new(d.name.clone()),
                    TextFont { font_size: FontSize::Px(13.), ..default() },
                    TextColor(d.rarity.map_or(Color::srgb(0.6, 0.95, 0.9), rarity_color)),
                    Transform::from_translation((at + Vec2::Y * (0.45 + (n % 3) as f32 * 0.25) * M).extend(9.)),
                ))
                .id()
        });
        if d.rarity == Some(Rarity::Unique) {
            self.shake = self.shake.max(0.4);
            self.burst(at, rarity_color(Rarity::Unique), 30, 3.);
        }
        self.drops.push(Ground { at, rarity: d.rarity, slot: d.slot, name: d.name.clone(), age: 0., label });
    }

    fn age(&mut self, dt: f32, commands: &mut Commands) {
        self.time += dt;
        self.shake = (self.shake - dt * 1.5).max(0.);
        self.flash = (self.flash - dt).max(0.);
        for s in &mut self.sparks {
            s.at += s.speed * dt;
            s.speed *= 1. - 4. * dt;
            s.left -= dt;
        }
        self.sparks.retain(|s| s.left > 0.);
        self.shots.iter_mut().for_each(|s| s.age += dt);
        self.shots.retain(|s| s.age < SHOT_TIME);
        self.rings.iter_mut().for_each(|r| r.2 -= dt);
        self.rings.retain(|r| r.2 > 0.);
        self.stains.iter_mut().for_each(|s| s.left -= dt);
        self.stains.retain(|s| s.left > 0.);
        for d in &mut self.drops {
            d.age += dt;
        }
        self.drops.retain(|d| {
            let keep = d.age < DROP_TIME;
            if let (false, Some(e)) = (keep, d.label) {
                commands.entity(e).despawn();
            }
            keep
        });
    }
}

struct Draw {
    image: Handle<Image>,
    at: Vec2,
    size: Vec2,
    tint: Color,
    z: f32,
    angle: f32,
    flip: bool,
}

#[derive(Default)]
struct List(Vec<Draw>);

impl List {
    fn add(&mut self, image: &Handle<Image>, at: Vec2, size: f32, z: f32) -> &mut Draw {
        self.0.push(Draw { image: image.clone(), at, size: Vec2::splat(size * M), tint: Color::WHITE, z, angle: 0., flip: false });
        self.0.last_mut().unwrap()
    }

    /// A contact shadow under something `width` meters wide, standing on `feet`.
    fn shadow(&mut self, art: &Art, feet: Vec2, width: f32) {
        let d = self.add(&art.glow, feet, 1., 2.95);
        (d.size, d.tint) = (Vec2::new(width, width * 0.45) * M, Color::BLACK);
    }
}

/// Rocks, dead trees and bones, placed the same way every time and clear of the road and spots.
fn scenery(list: &mut List, art: &Art, layout: usize) {
    let map = &LAYOUTS[layout];
    // Past the edges too, so wide screens see no bare border.
    for y in -2..12 {
        for x in -5..21 {
            let h = ((x * 73 + y * 151 + layout as i32 * 37 + 1009) as u32).wrapping_mul(2_654_435_761) >> 16;
            let at = (x as f32 + (h % 7) as f32 * 0.1, y as f32 + (h % 5) as f32 * 0.14);
            let clear = art::road_distance(layout, at.into()) > 1. && map.spots.iter().all(|&s| sim::distance(s, at) > 1.);
            if h.is_multiple_of(4) && clear {
                let kind = (h / 4 % 4) as usize;
                let size = [0.7, 1.0, 0.55, 0.6][kind];
                let light = art::daylight(at.into());
                list.add(&art.decor[kind], world(at), size, 1.).tint = Color::srgba(light, light, light, 0.7);
            }
        }
    }
}

fn terrain(list: &mut List, art: &Art, game: &Game, time: f32) {
    let field = list.add(&art.fields[game.layout], world((art::FIELD_MIN + art::FIELD_SIZE / 2.).into()), 1., 0.);
    field.size = art::FIELD_SIZE * M;
    let path = LAYOUTS[game.layout].path;
    scenery(list, art, game.layout);
    // The portal and the keep throw their own light on the road.
    for (i, (at, tint)) in [(path[0], Color::srgb(0.65, 0.3, 0.95)), (path[path.len() - 1], Color::srgb(1., 0.65, 0.25))].into_iter().enumerate() {
        let flicker = (time * 7. + i as f32 * 2.).sin() * (time * 3.1).sin() * 0.03;
        list.add(&art.glow, world(at), 3.2, 0.8).tint = tint.with_alpha(0.22 + flicker);
    }
    list.add(&art.gate, world(path[0]) + Vec2::new(0.1, 0.2) * M, 1.3, 2.);
    list.add(&art.keep, world(path[path.len() - 1]) + Vec2::new(-0.1, 0.25) * M, 1.4, 2.);
}

fn collect(list: &mut List, art: &Art, fx: &Fx, s: &Session, game: &Game) {
    let t = fx.time;
    terrain(list, art, game, t);
    let selected = s.profile.roster.get(s.merc).map(|m| m.id);
    for (i, &spot) in LAYOUTS[game.layout].spots.iter().enumerate() {
        let taken = game.wardens.iter().any(|w| w.spot == i);
        let pad = list.add(&art.pad, world(spot) - Vec2::Y * 0.1 * M, 1.0, 1.5);
        if !taken {
            pad.tint = Color::srgba(0.8, 0.8, 0.85, 0.8);
        }
        if let Some(terrain) = game.terrain(i) {
            // At the pad's corner and above the sprites, so a Warden does not hide it.
            list.add(&art.terrains[terrain as usize], world(spot) + Vec2::new(-0.45, 0.35) * M, 0.45, 5.5);
        }
    }

    for stain in &fx.stains {
        // Turned and nudged by where it fell, so a line of kills does not look stamped.
        let turn = stain.at.x * 0.37 + stain.at.y * 0.91;
        let at = stain.at + Vec2::from_angle(turn) * 0.15 * M;
        let d = list.add(&art.splat, at, stain.size, 0.9);
        d.angle = turn;
        d.tint = Color::srgba(1., 1., 1., 0.6 * (stain.left / 3.).min(1.));
    }

    for stain in &fx.stains {
        // Turned and nudged by where it fell, so a line of kills does not look stamped.
        let turn = stain.at.x * 0.37 + stain.at.y * 0.91;
        let at = stain.at + Vec2::from_angle(turn) * 0.15 * M;
        let d = list.add(&art.splat, at, stain.size, 0.9);
        d.angle = turn;
        d.tint = Color::srgba(1., 1., 1., 0.6 * (stain.left / 3.).min(1.));
    }

    for z in &game.zones {
        let fade = z.left.min(1.);
        let d = list.add(&art.glow, world((z.x, z.y)), z.radius * 2.4, 2.5);
        d.tint = damage_color(z.attack.kind).with_alpha(0.2 * fade);
        // Bare steel reads as spikes rather than mist.
        let speck = if z.attack.kind == Damage::Physical { 0.28 } else { 0.18 };
        // Specks around the rim show the exact reach.
        for k in 0..6 {
            let a = k as f32 + t * 0.8;
            let at = world((z.x, z.y)) + Vec2::from_angle(a * std::f32::consts::TAU / 6.) * z.radius * 0.85 * M;
            list.add(&art.glow, at, speck, 2.6).tint = damage_color(z.attack.kind).with_alpha(0.9 * fade);
        }
    }

    for w in &game.wardens {
        let at = world(game.spot(w.spot));
        if Some(w.fighter.id) == selected {
            list.add(&art.glow, at - Vec2::Y * 0.25 * M, 1.5, 2.8).tint = color(w.fighter.class).with_alpha(0.55);
        }
        // Idle bob, offset per Warden.
        let bob = (t * 2.5 + w.spot as f32).sin() * 0.03 * M;
        let d = list.add(&art.warden(w.fighter.class), at + Vec2::Y * (0.2 * M + bob), 1.05, 5. - at.y * 0.0001);
        d.flip = w.spot % 2 == 1;
        if w.debuffed() {
            d.tint = Color::srgb(0.6, 0.45, 0.8);
        }
        if w.stun > 0. {
            for k in 0..3 {
                let a = t * 5. + k as f32 * 2.1;
                list.add(&art.glow, at + Vec2::new(a.cos() * 0.3, 0.75 + a.sin() * 0.1) * M, 0.2, 6.).tint = Color::srgb(1., 0.9, 0.3);
            }
        }
    }

    for m in &game.minions {
        let p = sim::point_at(game.layout, m.distance);
        let at = world(p) + Vec2::Y * (t * 9. + m.distance * 7.).sin() * 0.03 * M;
        list.shadow(art, at - Vec2::Y * 0.18 * M, 0.75);
        list.add(&art.glow, at, 0.8, 3.4).tint = damage_color(m.attack.kind).with_alpha(0.35);
        let d = list.add(&art.skeleton, at + Vec2::Y * 0.1 * M, 0.55, 3.5);
        d.tint = damage_color(m.attack.kind).mix(&Color::WHITE, 0.6);
    }

    for (i, e) in game.enemies.iter().enumerate() {
        let ahead = sim::point_at(game.layout, e.distance + 0.2);
        let across = (world(ahead) - world((e.x, e.y))).perp().normalize_or_zero();
        let side = if e.boss.is_some() { 0. } else { e.lane * 0.6 * M };
        let feet = world((e.x, e.y)) + across * side;
        // The hop leaves the shadow on the ground.
        let at = feet + Vec2::Y * ((t * 10. + e.distance * 9.).sin().abs() * 0.05) * M;
        let (drop, width) = if e.boss.is_some() { (0.45, 2.) } else if e.elite { (0.35, 1.3) } else { (0.22, 0.75) };
        list.shadow(art, feet - Vec2::Y * drop * M, width);
        let status = if e.frozen > 0. {
            Some(Color::srgb(0.45, 0.75, 1.))
        } else if e.ignite.1 > 0. {
            Some(Color::srgb(1., 0.6, 0.3))
        } else if e.poison.1 > 0. {
            Some(Color::srgb(0.6, 1., 0.45))
        } else if e.shock > 0. {
            Some(Color::srgb(1., 0.95, 0.5))
        } else if e.slow_for > 0. {
            Some(Color::srgb(0.7, 0.85, 1.))
        } else {
            None
        };
        // Newer enemies draw over older ones by a hair, so the order never flickers.
        let z = 3. + (i % 1000) as f32 * 0.0001;
        let d = if e.boss.is_some() {
            list.add(&art.glow, at, 2., 3.2).tint = Color::srgba(1., 0.2, 0.5, 0.35);
            list.add(&art.boss, at + Vec2::Y * 0.2 * M, 1.4, 4.)
        } else if e.elite {
            list.add(&art.glow, at, 1.2, 2.9).tint = Color::srgba(0.7, 0.3, 1., 0.35);
            list.add(&art.brute, at, 0.85, 3.9)
        } else if e.family == Some(Family::Runners) {
            list.add(&art.runner, at, 0.5, z)
        } else if e.family == Some(Family::Splitters) {
            list.add(&art.splitter, at, 0.6, z)
        } else if e.child {
            list.add(&art.splitter, at, 0.34, z)
        } else {
            let kind = (game.wave as usize / 3 + usize::from(e.lane > 0.35)) % 3;
            list.add(&art.foes[kind], at, 0.46, z)
        };
        d.flip = ahead.0 < e.x;
        if let Some(c) = status {
            // Softened, or green foes under a red or blue tint turn nearly black.
            d.tint = c.mix(&Color::WHITE, 0.35);
        }
        if e.boss.is_some() || (e.elite && e.hp < e.max_hp) {
            let width = if e.boss.is_some() { 1.4 } else { 0.8 };
            let above = at + Vec2::Y * if e.boss.is_some() { 1.05 } else { 0.55 } * M;
            // The default handle is a plain white square.
            let back = list.add(&Handle::default(), above, 1., 6.);
            (back.size, back.tint) = (Vec2::new(width + 0.06, 0.16) * M, Color::BLACK);
            let left = (e.hp / e.max_hp).clamp(0., 1.);
            let bar = list.add(&Handle::default(), above - Vec2::X * width * (1. - left) * 0.5 * M, 1., 6.1);
            (bar.size, bar.tint) = (Vec2::new(width * left, 0.1) * M, Color::srgb(0.95, 0.2, 0.25));
        }
    }

    for shot in &fx.shots {
        let p = shot.age / SHOT_TIME;
        let angle = (shot.to - shot.from).to_angle();
        for (lag, alpha) in [(0., 1.), (0.12, 0.45), (0.24, 0.2)] {
            let d = list.add(&art.glow, shot.from.lerp(shot.to, (p - lag).max(0.)), 0.3, 7.);
            d.tint = damage_color(shot.kind).with_alpha(alpha);
            d.angle = angle;
            d.size = Vec2::new(0.55, 0.22) * M;
        }
    }
    for &(at, kind, left) in &fx.rings {
        let grow = 1. - left / 0.2;
        list.add(&art.glow, at, 1. + grow * 2., 6.5).tint = damage_color(kind).with_alpha(0.55 * (1. - grow));
    }
    for sp in &fx.sparks {
        let d = list.add(&art.glow, sp.at, 0.2, 7.5);
        (d.size, d.tint) = (Vec2::splat(sp.size), sp.color.with_alpha((sp.left / 0.35).min(1.)));
    }

    for drop in &fx.drops {
        let tint = drop.rarity.map_or(Color::srgb(0.6, 0.95, 0.9), rarity_color);
        // A hop on landing, then a slow bob.
        let hop = if drop.age < 0.4 { (drop.age / 0.4 * std::f32::consts::PI).sin() * 0.6 } else { (drop.age * 3.).sin() * 0.04 };
        let at = drop.at + Vec2::Y * hop * M;
        list.add(&art.glow, drop.at, 0.8, 7.9).tint = tint.with_alpha(0.45);
        if drop.rarity >= Some(Rarity::Rare) {
            let tall = if drop.rarity == Some(Rarity::Unique) { 3.4 } else { 2.2 };
            let beam = list.add(&art.glow, drop.at + Vec2::Y * tall * 0.4 * M, 1., 8.);
            (beam.size, beam.tint) = (Vec2::new(0.3, tall) * M, tint.with_alpha(0.7));
        }
        let image = match drop.slot {
            Some(slot) => &art.slots[slot as usize],
            None if drop.name.ends_with("map") || drop.name.ends_with("recipe") => &art.scroll,
            None => &art.gem,
        };
        let size = if drop.rarity == Some(Rarity::Normal) { 0.35 } else { 0.55 };
        list.add(image, at, size, 8.5);
    }

    if fx.flash > 0. {
        // A red wash when something gets through.
        let wash = list.add(&Handle::default(), Vec2::ZERO, 1., 8.7);
        (wash.size, wash.tint) = (Vec2::new(40., 24.) * M, Color::srgba(0.9, 0.05, 0.1, fx.flash * 0.6));
    }
}

pub(crate) fn draw(
    mut commands: Commands,
    time: Res<Time>,
    s: Res<Session>,
    art: Res<Art>,
    mut fx: ResMut<Fx>,
    mut pool: Query<(&mut Sprite, &mut Transform, &mut Visibility), With<Pooled>>,
    mut gizmos: Gizmos,
) {
    let mut list = List::default();
    if s.screen == Screen::Battle
        && let Some(game) = &s.profile.run {
            fx.age(time.delta_secs().min(0.1) * (s.speed as f32).min(3.), &mut commands);
            collect(&mut list, &art, &fx, &s, game);
            // Range of the selected Warden.
            for w in &game.wardens {
                if s.profile.roster.get(s.merc).is_some_and(|m| m.id == w.fighter.id) {
                    for a in &w.fighter.attacks {
                        gizmos.circle_2d(world(game.spot(w.spot)), a.range * M, color(w.fighter.class).with_alpha(0.5));
                    }
                }
            }
            for &(at, kind, left) in &fx.rings {
                gizmos.circle_2d(at, 1.5 * M * (1. - left / 0.2 * 0.5), damage_color(kind).with_alpha(left / 0.2));
            }
            // Lightning reads as jagged lines.
            for shot in fx.shots.iter().filter(|s| s.kind == Damage::Lightning) {
                let side = (shot.to - shot.from).perp().normalize_or_zero() * 0.15 * M;
                let points = (0..=5).map(|k| shot.from.lerp(shot.to, k as f32 / 5.) + if k % 5 == 0 { Vec2::ZERO } else if k % 2 == 0 { side } else { -side });
                gizmos.linestrip_2d(points, damage_color(shot.kind));
            }
        }

    let shake = Vec2::new((fx.time * 53.).sin(), (fx.time * 71.).cos()) * fx.shake * 0.08 * M;
    let mut wanted = list.0.into_iter();
    for (mut sprite, mut transform, mut visibility) in &mut pool {
        match wanted.next() {
            Some(d) => {
                (sprite.image, sprite.custom_size, sprite.color, sprite.flip_x) = (d.image, Some(d.size), d.tint, d.flip);
                *transform = Transform::from_translation((d.at + shake).extend(d.z)).with_rotation(Quat::from_rotation_z(d.angle));
                *visibility = Visibility::Inherited;
            }
            None if *visibility != Visibility::Hidden => *visibility = Visibility::Hidden,
            None => {}
        }
    }
    for d in wanted {
        commands.spawn((
            Pooled,
            Sprite { image: d.image, custom_size: Some(d.size), color: d.tint, flip_x: d.flip, ..default() },
            Transform::from_translation((d.at + shake).extend(d.z)).with_rotation(Quat::from_rotation_z(d.angle)),
        ));
    }
}

#[derive(Component)]
pub(crate) struct Banner(f32);

const BANNER_TIME: f32 = 1.8;

/// The big headline that names a new wave, then fades.
pub(crate) fn banner(mut commands: Commands, time: Res<Time>, mut s: ResMut<Session>, mut shown: Query<(Entity, &mut Banner, &mut TextColor)>) {
    if s.screen != Screen::Battle {
        s.banner = None;
    }
    let new = s.banner.take();
    for (entity, mut banner, mut color) in &mut shown {
        banner.0 -= time.delta_secs();
        if banner.0 <= 0. || new.is_some() || s.screen != Screen::Battle {
            commands.entity(entity).despawn();
        } else {
            color.0.set_alpha(banner.0.min(1.));
        }
    }
    if let Some(text) = new {
        commands.spawn((
            Banner(BANNER_TIME),
            Text2d::new(text),
            TextFont { font_size: FontSize::Px(40.), ..default() },
            TextColor(Color::srgb(1., 0.9, 0.6)),
            Transform::from_translation(world((sim::WIDTH / 2., 0.2)).extend(9.5)),
        ));
    }
}
