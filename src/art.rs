//! Pixel art drawn from text at startup, so the game ships no image files.
use crate::data::{Class, LAYOUTS};
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// One letter per pixel; `.` is see-through.
fn palette(c: char) -> Option<[u8; 3]> {
    Some(match c {
        'k' => [20, 16, 24],
        'w' => [235, 232, 224],
        'W' => [172, 172, 184],
        'g' => [112, 118, 134],
        'G' => [66, 70, 86],
        'r' => [208, 60, 56],
        'R' => [128, 32, 40],
        'o' => [240, 140, 44],
        'y' => [250, 214, 90],
        'n' => [146, 98, 58],
        'N' => [94, 62, 40],
        's' => [228, 180, 138],
        'e' => [96, 172, 76],
        'E' => [48, 108, 52],
        'b' => [78, 138, 222],
        'B' => [40, 74, 138],
        'c' => [142, 224, 240],
        'p' => [160, 96, 208],
        'P' => [92, 52, 132],
        _ => return None,
    })
}

const RANGER: &[&str] = &[
    ".....EEE....n...",
    "....EeeeE...wn..",
    "....Eesse...w.n.",
    "....EsksE...w..n",
    ".....sss....w..n",
    "....EeeeE...w..n",
    "...EeNeeeesss..n",
    "...seeNeeE..w..n",
    "...s.eeNe...w..n",
    ".....NNNN...w.n.",
    ".....eEee...wn..",
    ".....EE.EE..n...",
    ".....nn.nn......",
    "....NNn.nNN.....",
];
const MAGE: &[&str] = &[
    "......rr....y...",
    ".....rrrr..yoy..",
    "....rrRRrr.oro..",
    "....rRssRr..n...",
    "....rRksRr..n...",
    ".....rssr...n...",
    "....orrrro..n...",
    "...rorrrrorsn...",
    "...srrooRr..n...",
    "...srroorr..n...",
    "....rroorr..n...",
    "...rrrrrrrr.n...",
    "...RoRRRRoR.n...",
    "....NN..NN......",
];
const WARRIOR: &[&str] = &[
    ".....gwwg.......",
    "....gwWWWg...ww.",
    "....gkkkkg..wWWw",
    "....gWWWWg..wggw",
    "...GGgWWgGG..n..",
    "..wWWgggggWW.n..",
    "..wbbwWWWWgWsn..",
    "..wbbwWggWg..n..",
    "..wwwwWWWWg..n..",
    "...ww.NNNN...n..",
    ".....gGggG......",
    ".....gG.gG......",
    ".....WG.WG......",
    "....GGG.GGG.....",
];
const TEMPLAR: &[&str] = &[
    "........y.......",
    "......wwy...y...",
    ".....wwwwy.ycy..",
    ".....wsssw..y...",
    ".....wksks..W...",
    "......sss...W...",
    "....bbwwwbb.W...",
    "...bBbywybBbW...",
    "...sbbyybb..s...",
    "....bbbybb..W...",
    "....BbybbB..W...",
    "...bbyybbbb.W...",
    "...BBBBBBBB.W...",
    "....WW..WW......",
];

pub const GHOUL: &[&str] = &[
    "....EEEE....",
    "...EeeeeE...",
    "...ereeree..",
    "...eeeeee...",
    "....ekke....",
    "..eeNNNNee..",
    "..e.NnnN.e..",
    "..e.nnnn.e..",
    "....n..n....",
    "...Ee..eE...",
];
pub const IMP: &[&str] = &[
    "..k......k..",
    "..kr....rk..",
    "...rrrrrr...",
    "...ryrryr...",
    "R..rrrrrr..R",
    "RR..rwwr..RR",
    "RRRrrrrrrRRR",
    ".R..rrrr..R.",
    "....r..r....",
    "...kk..kk...",
];
pub const BEETLE: &[&str] = &[
    "...k....k...",
    "....k..k....",
    "..k.kkkk.k..",
    "...kPPPPk...",
    ".kkPpPPpPkk.",
    "...PpPPpP...",
    ".kkPPkkPPkk.",
    "...PPkkPP...",
    "..k.kPPk.k..",
    ".....kk.....",
];
pub const RUNNER: &[&str] = &[
    ".........oo.",
    "........ooko",
    ".......oooo.",
    "..y...ooo...",
    "...yyooooyy.",
    "....ooo.....",
    "...oooo.....",
    "..oo..oo....",
    ".oo....oo...",
    "oo......n...",
];
pub const SPLITTER: &[&str] = &[
    "..cc....cc..",
    ".cccc..cccc.",
    "cckcc..cckcc",
    "cccccbbccccc",
    "cccccbbccccc",
    "cbccc..cccbc",
    "cbbcc..ccbbc",
    ".bbbb..bbbb.",
];
pub const BRUTE: &[&str] = &[
    "..w........w..",
    "..ww......ww..",
    "...wgggggg w..",
    "....gygggyg...",
    "....gggggg....",
    "..gggkwkwggg..",
    ".gGgGGGGGGgGg.",
    ".gG.GnnnnG.Gg.",
    ".ss.GGGGGG.ss.",
    "....GG..GG....",
    "...GGG..GGG...",
];
pub const BOSS: &[&str] = &[
    "...y..yy..y.....",
    "...yy.yy.yy.....",
    "...yyyyyyyy.....",
    "....wwwwww......",
    "...wwrwwrww.....",
    "...wwwwwwww.....",
    "....wkwkwk......",
    "..PPPwwwwPPP....",
    ".PppPPPPPPppP...",
    "PpPrPPyyPPrPpP..",
    "w.PPPPyyPPPP.w..",
    "ww.PPPPPPPP.ww..",
    "...PpPPPPpP.....",
    "..PPPPPPPPPP....",
    "..kkk....kkk....",
];
pub const SKELETON: &[&str] = &[
    "...wwww...",
    "..wkwwkw..",
    "..wwwwww..",
    "...wkkw.W.",
    "..wwwwwwW.",
    ".w.wkkw.W.",
    "...wwww...",
    "...w..w...",
    "..ww..ww..",
];

pub const WEAPON: &[&str] = &[
    "..........ww",
    ".........wWw",
    "........wWw.",
    ".......wWw..",
    "......wWw...",
    "..y..wWw....",
    "..yywWw.....",
    "...yyw......",
    "...nyy......",
    "..nn..y.....",
    ".nn.........",
    "yn..........",
];
pub const ARMOUR: &[&str] = &[
    ".ww......ww.",
    "wWWw....wWWw",
    "wWWWwwwwWWWw",
    "gWWWWWWWWWWg",
    ".gWWWyyWWWg.",
    "..gWWyyWWg..",
    "..gWWWWWWg..",
    "..gWWWWWWg..",
    "..ggWWWWgg..",
    "...gggggg...",
];
pub const AMULET: &[&str] = &[
    ".yy......yy.",
    ".y........y.",
    "..y......y..",
    "...y....y...",
    "....y..y....",
    ".....yy.....",
    "....yrry....",
    "...yrwrry...",
    "...yrrrry...",
    "....yrry....",
    ".....yy.....",
];
pub const RING: &[&str] = &[
    ".....cc.....",
    "....cwbc....",
    "...yybbyy...",
    "..yy.yy.yy..",
    ".yy......yy.",
    ".y........y.",
    ".y........y.",
    ".yy......yy.",
    "..yy....yy..",
    "...yyyyyy...",
];
pub const RELIC: &[&str] = &[
    "....pppp....",
    "...pwpppp...",
    "..pwppppPp..",
    "..ppppppPp..",
    "..pppppPPp..",
    "...pPPPPp...",
    "....pppp....",
    "...yyyyyy...",
    "..yNNNNNNy..",
    "..yyyyyyyy..",
];
pub const GEM: &[&str] = &[
    "............",
    "...wwwwww...",
    "..wcccccbw..",
    ".wcwccccbbw.",
    ".bccccccbbb.",
    "..bccccbbb..",
    "...bccbbb...",
    "....bbbb....",
    ".....bb.....",
];
pub const SCROLL: &[&str] = &[
    "..nnnnnnnn..",
    ".nwwwwwwwwn.",
    "..wwkwwkww..",
    "..wwwkkwww..",
    "..wwwkkwww..",
    "..wwkwwkww..",
    "..wwwwwwww..",
    ".nwwwwwwwwn.",
    "..nnnnnnnn..",
];

pub const ROCK: &[&str] = &[
    "......GGG...",
    "....GGggGG..",
    "...GgggggGG.",
    "..GggWggggGG",
    ".GggggggggGG",
    ".GGGGGGGGGGk",
];
pub const TREE: &[&str] = &[
    "..N.....N...",
    "...N..N.N...",
    "N..NN.NN....",
    ".N..NNN...N.",
    "..NNNNN..N..",
    ".....NNNN...",
    ".....NN.....",
    ".....NN.....",
    "....NNN.....",
    "...NNNNNN...",
];
pub const BONES: &[&str] = &[
    "....www.....",
    "...wkwkw....",
    "...wwwww....",
    ".w..wkw...w.",
    "..wwwwwwww..",
    ".w........w.",
];
pub const TUFT: &[&str] = &[
    "............",
    "..E..e...E..",
    "..eE.eE.eE..",
    "...eEeEEe...",
    "....EEEE....",
];
pub const WATCHTOWER: &[&str] = &[
    "k.kk.kk.k",
    "kwkwkwkwk",
    "kwwwwwwwk",
    ".kgggggk.",
    ".kgkkkgk.",
    ".kgkkkgk.",
    ".kgggggk.",
    "kGGGGGGGk",
    "kkkkkkkkk",
];
pub const SHRINE: &[&str] = &[
    "....k....",
    "...kyk...",
    "..kyyyk..",
    "kkyywyykk",
    "kyywwwyyk",
    "kkyywyykk",
    "..kyyyk..",
    "...kyk...",
    "....k....",
];
pub const CRYPT: &[&str] = &[
    "..kkkkk..",
    ".kpppppk.",
    "kpppppppk",
    "kpkkpkkpk",
    "kpkkpkkpk",
    "kpppkpppk",
    ".kpppppk.",
    ".kpkpkpk.",
    "..kkkkk..",
];
pub const PAD: &[&str] = &[
    "....gggggggg....",
    "..ggGGGGGGGGgg..",
    ".gGGGGGGGGGGGGg.",
    "gGGGGkGGGGkGGGGg",
    "gGGGGGGGGGGGGGGg",
    "gGGGGGGGGGGGGGGg",
    ".gGGGGGGGGGGGGg.",
    "..ggGGGGGGGGgg..",
    "....kkkkkkkk....",
];
pub const GATE: &[&str] = &[
    "...gggggg...",
    "..ggGGGGgg..",
    ".ggGppppGgg.",
    ".gGpPppPpGg.",
    ".gGppwwppGg.",
    ".gGppwwppGg.",
    ".gGpPppPpGg.",
    ".gGppppppGg.",
    ".gGppppppGg.",
    "gggg....gggg",
];
pub const KEEP: &[&str] = &[
    "g.g.g..g.g.g",
    "gggggggggggg",
    ".gWWWWWWWWg.",
    ".gWkWWWWkWg.",
    ".gWWWWWWWWg.",
    ".gWWNNNNWWg.",
    ".gWNnnnnNWg.",
    ".gWNnnynNWg.",
    ".gWNnnnnNWg.",
    "gggggggggggg",
];

/// What a dead monster leaves on the ground.
pub const SPLAT: &[&str] = &[
    "......R.....",
    "..R..RRR....",
    ".....RRRR.R.",
    "...RRRRRRR..",
    ".RRRRRRRR...",
    "...RRRRRRR..",
    "R...RRRR....",
    ".....R....R.",
];

fn image(size: UVec2, pixels: Vec<u8>) -> Image {
    Image::new(
        Extent3d { width: size.x, height: size.y, depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// Draws the letters with a dark outline, so figures stand out on any ground.
fn draw(rows: &[&str]) -> Image {
    let w = rows.iter().map(|r| r.len()).max().unwrap() + 2;
    let h = rows.len() + 2;
    let at = |x: isize, y: isize| {
        (x > 0 && y > 0)
            .then(|| rows.get(y as usize - 1).and_then(|r| r.chars().nth(x as usize - 1)))
            .flatten()
            .and_then(palette)
    };
    let mut pixels = Vec::with_capacity(w * h * 4);
    for y in 0..h as isize {
        for x in 0..w as isize {
            let rgba = match at(x, y) {
                Some([r, g, b]) => [r, g, b, 255],
                None if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| at(x + dx, y + dy).is_some()) => [12, 10, 16, 220],
                None => [0; 4],
            };
            pixels.extend(rgba);
        }
    }
    image(UVec2::new(w as u32, h as u32), pixels)
}

/// A soft round dot, tinted for glows, shots and sparks.
fn glow() -> Image {
    const N: u32 = 32;
    let mut pixels = Vec::new();
    for y in 0..N {
        for x in 0..N {
            let d = Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(Vec2::splat(N as f32 / 2.)) / (N as f32 / 2.);
            let a = (1. - d).max(0.).powf(0.8);
            pixels.extend([255, 255, 255, (a * 255.) as u8]);
        }
    }
    image(UVec2::splat(N), pixels)
}

/// The terrain covers the map and well past it, so wide screens see no bare border. In meters.
pub(crate) const FIELD_MIN: Vec2 = Vec2::new(-8., -4.);
pub(crate) const FIELD_SIZE: Vec2 = Vec2::new(32., 20.);
/// Terrain pixels per meter, close to the density of the sprites.
const PPM: f32 = 16.;

/// Light left at a point: full over the map, fading into the dark beyond it.
pub(crate) fn daylight(p: Vec2) -> f32 {
    let outside = p.distance(p.clamp(Vec2::ZERO, Vec2::new(crate::sim::WIDTH, crate::sim::HEIGHT)));
    1. - 0.5 * ((outside + 0.5) / 3.5).min(1.)
}

pub(crate) fn road_distance(layout: usize, p: Vec2) -> f32 {
    LAYOUTS[layout].path.windows(2).map(|s| {
        let (a, b) = (Vec2::from(s[0]), Vec2::from(s[1]));
        let t = ((p - a).dot(b - a) / (b - a).length_squared()).clamp(0., 1.);
        p.distance(a + (b - a) * t)
    }).fold(f32::MAX, f32::min)
}

fn hash(x: i32, y: i32) -> f32 {
    let h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263);
    ((h ^ (h >> 13)).wrapping_mul(1_274_126_177) >> 16) as f32 / 65535.
}

/// Smooth value noise in 0..1.
fn noise(p: Vec2) -> f32 {
    let (cell, f) = (p.floor().as_ivec2(), p - p.floor());
    let f = f * f * (Vec2::splat(3.) - 2. * f);
    let row = |y| hash(cell.x, y).lerp(hash(cell.x + 1, y), f.x);
    row(cell.y).lerp(row(cell.y + 1), f.y)
}

/// Cobbles: each pixel belongs to the nearest jittered stone, with mortar between two of them.
fn cobble(x: i32, y: i32) -> [u8; 3] {
    const CELL: i32 = 5;
    let (mut near, mut next, mut stone) = (f32::MAX, f32::MAX, 0.);
    for cy in y / CELL - 1..=y / CELL + 1 {
        for cx in x / CELL - 1..=x / CELL + 1 {
            let centre = (Vec2::new(cx as f32, cy as f32) + Vec2::new(hash(cx, cy), hash(cy, cx))) * CELL as f32;
            let d = centre.distance(Vec2::new(x as f32, y as f32));
            if d < near {
                (near, next, stone) = (d, near, hash(cx + 91, cy + 17));
            } else {
                next = next.min(d);
            }
        }
    }
    if next - near < 1. {
        [62, 50, 43]
    } else {
        // Low contrast, so the crowd stays readable on top.
        [[88, 72, 59], [95, 78, 63], [82, 68, 57]][(stone * 2.99) as usize]
    }
}

/// Bare earth, dead moss and pebbles, with a worn cobbled road along the path.
fn field(layout: usize) -> Image {
    let size = (FIELD_SIZE * PPM).as_uvec2();
    let mut pixels = Vec::with_capacity((size.x * size.y * 4) as usize);
    for y in 0..size.y as i32 {
        for x in 0..size.x as i32 {
            let p = FIELD_MIN + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) / PPM;
            // Ragged edges.
            let road = road_distance(layout, p) + (noise(p * 3.) - 0.5) * 0.22;
            let rgb = if road < 0.52 {
                cobble(x, y)
            } else if road < 0.66 {
                [27, 23, 24]
            } else {
                let patch = noise(p * 0.6) * 0.7 + noise(p * 2.1) * 0.3;
                let base: [u8; 3] = if patch > 0.6 { [32, 39, 35] } else if patch < 0.4 { [39, 34, 35] } else { [34, 36, 40] };
                let shade: i16 = match hash(x, y) { h if h > 0.993 => 24, h if h > 0.9 => 5, h if h < 0.1 => -5, _ => 0 };
                base.map(|c| (c as i16 + shade).clamp(0, 255) as u8)
            };
            let light = daylight(p);
            pixels.extend(rgb.map(|c| (c as f32 * light) as u8));
            pixels.push(255);
        }
    }
    image(size, pixels)
}

#[derive(Resource)]
pub(crate) struct Art {
    wardens: [Handle<Image>; 4],
    /// Ghoul, imp, beetle.
    pub foes: [Handle<Image>; 3],
    pub runner: Handle<Image>,
    pub splitter: Handle<Image>,
    pub brute: Handle<Image>,
    pub boss: Handle<Image>,
    pub skeleton: Handle<Image>,
    /// Weapon, armour, amulet, ring, relic: the order of `Slot::ALL`.
    pub slots: [Handle<Image>; 5],
    pub gem: Handle<Image>,
    pub scroll: Handle<Image>,
    pub decor: [Handle<Image>; 4],
    pub pad: Handle<Image>,
    /// In the order of `Terrain::ALL`.
    pub terrains: [Handle<Image>; 3],
    pub gate: Handle<Image>,
    pub keep: Handle<Image>,
    pub glow: Handle<Image>,
    pub splat: Handle<Image>,
    /// Ground and road of each layout.
    pub fields: [Handle<Image>; LAYOUTS.len()],
}

impl Art {
    pub fn warden(&self, class: Class) -> Handle<Image> {
        self.wardens[class as usize].clone()
    }
}

pub(crate) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |i: Image| images.add(i);
    commands.insert_resource(Art {
        wardens: [RANGER, MAGE, WARRIOR, TEMPLAR].map(|r| add(draw(r))),
        foes: [GHOUL, IMP, BEETLE].map(|r| add(draw(r))),
        brute: add(draw(BRUTE)),
        runner: add(draw(RUNNER)),
        splitter: add(draw(SPLITTER)),
        boss: add(draw(BOSS)),
        skeleton: add(draw(SKELETON)),
        slots: [WEAPON, ARMOUR, AMULET, RING, RELIC].map(|r| add(draw(r))),
        gem: add(draw(GEM)),
        scroll: add(draw(SCROLL)),
        decor: [ROCK, TREE, BONES, TUFT].map(|r| add(draw(r))),
        pad: add(draw(PAD)),
        terrains: [WATCHTOWER, SHRINE, CRYPT].map(|r| add(draw(r))),
        gate: add(draw(GATE)),
        keep: add(draw(KEEP)),
        glow: add(glow()),
        splat: add(draw(SPLAT)),
        fields: std::array::from_fn(|layout| add(field(layout))),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn road_stands_out_from_the_ground_on_every_layout() {
        for (layout, l) in LAYOUTS.iter().enumerate() {
            let image = field(layout);
            let brightness = |at: (f32, f32)| {
                let px = ((Vec2::from(at) - FIELD_MIN) * PPM).as_uvec2();
                let c = image.get_color_at(px.x, px.y).unwrap().to_srgba();
                c.red + c.green + c.blue
            };
            // Averaged, as single pixels are mortar or pebbles.
            let mean = |points: Vec<(f32, f32)>| points.iter().map(|&p| brightness(p)).sum::<f32>() / points.len() as f32;
            let road = mean((0..100).map(|i| crate::sim::point_at(layout, i as f32 * crate::sim::path_length(layout) / 100.)).collect());
            let ground = mean(l.spots.to_vec());
            assert!(road > ground * 1.4, "{}: road {road}, ground {ground}", l.name);
        }
    }
}
