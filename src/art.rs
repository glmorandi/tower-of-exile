//! Pixel art drawn from text at startup, so the game ships no image files.
use crate::data::Class;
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

const ARCHER: &[&str] = &[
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
const PYRO: &[&str] = &[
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
const IRON: &[&str] = &[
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
const GRAVE: &[&str] = &[
    "......PP....ww..",
    ".....PppP..wkwk.",
    "....PpkkpP.wwww.",
    "....PkwwkP..ww..",
    "....PkckcP..n...",
    ".....PkkP...n...",
    "....PpPPpP..n...",
    "...PpPwwPpPsn...",
    "...sPPwwPP..n...",
    "...wPPwwPP..n...",
    "....PpPPpP..n...",
    "...PpPPPPpP.n...",
    "...PPPPPPPP.n...",
    "....kk..kk......",
];
const TRAPPER: &[&str] = &[
    "................",
    ".....NNNN.......",
    "....NnnnnN......",
    "...NNNNNNNN.....",
    ".....sksk.......",
    ".....ssss..WWW..",
    "....ennnne.W.W..",
    "...enNnnNneW....",
    "...snnyynns.....",
    "..WW.NNNN.......",
    ".W..WnnNn.......",
    ".WWWWNN.NN......",
    ".....nn.nn......",
    "....kkk.kkk.....",
];
const STORM: &[&str] = &[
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

/// Speckled ground: `base` with a few lighter and darker pixels.
fn speckle(base: [u8; 3], seed: u32) -> Image {
    const N: u32 = 32;
    let mut pixels = Vec::new();
    for i in 0..N * N {
        let h = (i ^ seed).wrapping_mul(2_654_435_761) >> 24;
        let shade: i16 = match h { 0..=12 => 14, 13..=40 => -9, 41..=90 => 4, _ => 0 };
        let [r, g, b] = base.map(|c| (c as i16 + shade).clamp(0, 255) as u8);
        pixels.extend([r, g, b, 255]);
    }
    image(UVec2::splat(N), pixels)
}

#[derive(Resource)]
pub(crate) struct Art {
    wardens: [Handle<Image>; 6],
    /// Ghoul, imp, beetle.
    pub foes: [Handle<Image>; 3],
    pub brute: Handle<Image>,
    pub boss: Handle<Image>,
    pub skeleton: Handle<Image>,
    /// Weapon, armour, amulet, ring, relic: the order of `Slot::ALL`.
    pub slots: [Handle<Image>; 5],
    pub gem: Handle<Image>,
    pub scroll: Handle<Image>,
    pub decor: [Handle<Image>; 4],
    pub pad: Handle<Image>,
    pub gate: Handle<Image>,
    pub keep: Handle<Image>,
    pub glow: Handle<Image>,
    pub ground: Handle<Image>,
    pub road: Handle<Image>,
}

impl Art {
    pub fn warden(&self, class: Class) -> Handle<Image> {
        self.wardens[class as usize].clone()
    }
}

pub(crate) fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut add = |i: Image| images.add(i);
    commands.insert_resource(Art {
        wardens: [ARCHER, PYRO, IRON, GRAVE, TRAPPER, STORM].map(|r| add(draw(r))),
        foes: [GHOUL, IMP, BEETLE].map(|r| add(draw(r))),
        brute: add(draw(BRUTE)),
        boss: add(draw(BOSS)),
        skeleton: add(draw(SKELETON)),
        slots: [WEAPON, ARMOUR, AMULET, RING, RELIC].map(|r| add(draw(r))),
        gem: add(draw(GEM)),
        scroll: add(draw(SCROLL)),
        decor: [ROCK, TREE, BONES, TUFT].map(|r| add(draw(r))),
        pad: add(draw(PAD)),
        gate: add(draw(GATE)),
        keep: add(draw(KEEP)),
        glow: add(glow()),
        ground: add(speckle([34, 36, 40], 11)),
        road: add(speckle([92, 74, 58], 97)),
    });
}
