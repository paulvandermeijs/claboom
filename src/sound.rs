//! # Sound
//!
//! Thuds, pops and squelches, computed when the game starts.

use std::f32::consts::TAU;

use bevy::{audio::Volume, prelude::*};

use crate::{AppState, blast::Blast, shell::Fired, turn::Round};

const SAMPLE_RATE: u32 = 22_050;

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, synthesise)
            .add_systems(Update, play.run_if(resource_exists::<Sounds>))
            .add_systems(OnEnter(AppState::Scores), cheer);
    }
}

#[derive(Resource)]
struct Sounds {
    fire: Handle<AudioSource>,
    burst: Handle<AudioSource>,
    boom: Handle<AudioSource>,
    splat: Handle<AudioSource>,
    win: Handle<AudioSource>,
}

// Helper functions

fn synthesise(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    let mut add = |seconds: f32, wave: &dyn Fn(f32) -> f32| {
        let bytes = wav(seconds, wave).into();
        sources.add(AudioSource { bytes })
    };
    // A cork: a short tone that drops.
    let fire = add(0.22, &|t| {
        let tone = (TAU * (90.0 * t + 14.0 * (1.0 - (-t * 30.0).exp()))).sin();
        tone * (-t * 16.0).exp() * 0.9
    });
    let burst = add(0.7, &|t| thud(t, 62.0, 7.0));
    let boom = add(1.5, &|t| thud(t, 38.0, 3.2));
    let splat = add(0.45, &|t| {
        let wet = noise(t * 900.0) * (TAU * 21.0 * t).sin().abs();
        wet * (-t * 9.0).exp() * 0.7
    });
    let win = add(1.1, &|t| {
        let notes = [392.0, 523.0, 659.0, 784.0];
        let index = ((t / 0.14) as usize).min(notes.len() - 1);
        let since = t - index as f32 * 0.14;
        // A marimba has a strong fourth partial.
        let phase = TAU * notes[index] * t;
        (phase.sin() + 0.3 * (phase * 4.0).sin()) * (-since * 5.0).exp() * 0.35
    });

    commands.insert_resource(Sounds {
        fire,
        burst,
        boom,
        splat,
        win,
    });
}

fn play(
    mut commands: Commands,
    sounds: Res<Sounds>,
    mut shots: MessageReader<Fired>,
    mut blasts: MessageReader<Blast>,
) {
    for _ in shots.read() {
        commands.spawn(once(&sounds.fire, 0.6));
    }
    for blast in blasts.read() {
        let sound = match blast.radius {
            _ if blast.is_heap => &sounds.splat,
            radius if radius > 3.0 => &sounds.boom,
            _ => &sounds.burst,
        };
        commands.spawn(once(sound, 0.8));
    }
}

fn cheer(mut commands: Commands, sounds: Option<Res<Sounds>>, round: Res<Round>) {
    let Some(sounds) = sounds.filter(|_| round.winner.is_some()) else {
        return;
    };
    commands.spawn(once(&sounds.win, 0.6));
}

fn once(sound: &Handle<AudioSource>, volume: f32) -> impl Bundle {
    (
        AudioPlayer(sound.clone()),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
    )
}

/// A dull explosion: a falling bass note under muffled noise.
fn thud(t: f32, pitch: f32, decay: f32) -> f32 {
    let bass = (TAU * (pitch * t + 5.0 * (1.0 - (-t * 18.0).exp()))).sin();
    let rumble = noise(t * 700.0) * 0.6 + noise(t * 2600.0) * 0.35 * (-t * 14.0).exp();

    ((bass + rumble) * (-t * decay).exp() * 1.3).tanh() * 0.9
}

/// Noise that changes smoothly between whole values of `t`.
fn noise(t: f32) -> f32 {
    crate::noise::value_noise(Vec3::new(t, 0.5, 0.5), 77)
}

/// A mono 16-bit WAV file.
fn wav(seconds: f32, wave: &dyn Fn(f32) -> f32) -> Vec<u8> {
    let count = (seconds * SAMPLE_RATE as f32) as u32;
    let size = count * 2;
    let mut bytes = Vec::with_capacity(size as usize + 44);
    bytes.extend(b"RIFF");
    bytes.extend((size + 36).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(SAMPLE_RATE.to_le_bytes());
    bytes.extend((SAMPLE_RATE * 2).to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(16_u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(size.to_le_bytes());
    for i in 0..count {
        let sample = wave(i as f32 / SAMPLE_RATE as f32).clamp(-1.0, 1.0);
        let sample = (sample * f32::from(i16::MAX)) as i16;
        bytes.extend(sample.to_le_bytes());
    }

    bytes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_matches_the_samples() {
        let bytes = wav(0.5, &|t| t);

        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[36..40], b"data");
        let size = u32::from_le_bytes([bytes[40], bytes[41], bytes[42], bytes[43]]);
        assert_eq!(size as usize, bytes.len() - 44);
        assert_eq!(size, SAMPLE_RATE);
    }
}
