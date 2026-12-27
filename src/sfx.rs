//! Sound effects synthesised at startup, so the game ships no audio files.
use crate::Session;
use bevy::audio::Volume;
use bevy::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Sfx {
    Shot,
    Kill,
    Blast,
    Drop,
    Rare,
    Unique,
    Wave,
    Boss,
    Leak,
    Won,
    Lost,
}

const ALL: usize = 11;
const RATE: u32 = 22_050;
/// (loudness, shortest gap in seconds) so a packed wave stays a texture, not a wall of noise.
const MIX: [(f32, f32); ALL] = [
    (0.12, 0.09), (0.22, 0.05), (0.3, 0.08), (0.35, 0.12), (0.5, 0.1), (0.6, 0.1),
    (0.4, 0.5), (0.6, 0.5), (0.5, 0.25), (0.5, 1.), (0.5, 1.),
];

#[derive(Resource)]
pub(crate) struct Sounds {
    clips: [Handle<AudioSource>; ALL],
    ready_at: [f32; ALL],
}

/// A mono 16-bit WAV of `seconds`, from a function of time returning -1..1.
fn wav(seconds: f32, mut sample: impl FnMut(f32) -> f32) -> AudioSource {
    let count = (seconds * RATE as f32) as u32;
    let mut bytes = Vec::with_capacity(44 + count as usize * 2);
    bytes.extend(b"RIFF");
    bytes.extend((36 + count * 2).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes()); // PCM
    bytes.extend(1u16.to_le_bytes()); // mono
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 2).to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend((count * 2).to_le_bytes());
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        // Short ramps at both ends stop clicks.
        let edge = (t * 400.).min((seconds - t) * 100.).clamp(0., 1.);
        bytes.extend(((sample(t).clamp(-1., 1.) * edge * 30_000.) as i16).to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

fn tone(freq: f32, t: f32) -> f32 {
    (t * freq * std::f32::consts::TAU).sin()
}

/// Notes played one after another, each ringing on.
fn chime(notes: &'static [f32], step: f32) -> AudioSource {
    wav(step * notes.len() as f32 + 0.35, move |t| {
        notes.iter().enumerate().map(|(i, &f)| {
            let since = t - i as f32 * step;
            if since < 0. { 0. } else { (tone(f, since) + 0.3 * tone(f * 2., since)) * (-since * 7.).exp() * 0.5 }
        }).sum()
    })
}

fn noise() -> impl FnMut() -> f32 {
    let mut seed = 0x9E37_79B9u32;
    move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2. - 1.
    }
}

fn clips() -> [AudioSource; ALL] {
    let (mut hiss, mut rumble, mut thud) = (noise(), noise(), noise());
    let mut low = 0.;
    [
        wav(0.06, move |t| hiss() * (-t * 70.).exp()),
        wav(0.09, move |t| tone(220. - 900. * t, t) * (-t * 35.).exp()),
        wav(0.3, move |t| {
            low += (rumble() - low) * 0.12;
            (low * 3. + tone(70., t) * 0.5) * (-t * 12.).exp()
        }),
        chime(&[660.], 0.05),
        chime(&[660., 990.], 0.07),
        chime(&[523., 659., 784., 1047., 1319.], 0.09),
        wav(0.5, |t| (tone(196., t) + tone(294., t) * 0.6 + tone(98., t) * 0.5) * 0.4 * (t * 12.).min(1.) * (-t * 3.).exp()),
        wav(1.1, |t| (tone(55. + 4. * tone(6., t), t) + tone(82.4, t) * 0.7) * 0.6 * (-t * 1.5).exp()),
        wav(0.25, move |t| (thud() * 0.4 + tone(110. - 200. * t, t)) * (-t * 14.).exp()),
        chime(&[523., 659., 784., 1047.], 0.13),
        chime(&[392., 330., 262., 196.], 0.2),
    ]
}

pub(crate) fn load(mut commands: Commands, mut assets: ResMut<Assets<AudioSource>>) {
    let clips = clips().map(|c| assets.add(c));
    commands.insert_resource(Sounds { clips, ready_at: [0.; ALL] });
}

/// Plays what was queued this frame.
pub(crate) fn play(mut commands: Commands, time: Res<Time>, mut s: ResMut<Session>, mut sounds: ResMut<Sounds>) {
    if s.sounds.is_empty() {
        return;
    }
    let now = time.elapsed_secs();
    // The gap rule drops repeats, so a long queue costs almost nothing.
    for sfx in std::mem::take(&mut s.sounds) {
        let i = sfx as usize;
        if s.profile.muted || now < sounds.ready_at[i] {
            continue;
        }
        sounds.ready_at[i] = now + MIX[i].1;
        commands.spawn((AudioPlayer::new(sounds.clips[i].clone()), PlaybackSettings::DESPAWN.with_volume(Volume::Linear(MIX[i].0))));
    }
}
