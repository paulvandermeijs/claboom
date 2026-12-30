//! # Lens
//!
//! A full screen pass that makes the set look like a tabletop miniature.

use bevy::{
    asset::embedded_asset,
    core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin},
    prelude::*,
    render::{RenderApp, extract_component::ExtractComponent, render_resource::ShaderType},
    shader::ShaderRef,
};

use crate::stop_motion::FrameTick;

pub struct LensPlugin;

impl Plugin for LensPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "lens.wesl");
        app.add_plugins(FullscreenMaterialPlugin::<Lens>::default())
            .add_systems(Update, change_grain);
    }
}

/// Settings of the macro lens. Mirrors the `Lens` struct in `lens.wesl`.
#[derive(Clone, Component, Copy, ExtractComponent, ShaderType)]
#[extract_app(RenderApp)]
pub struct Lens {
    /// Height on screen of the sharp band, from 0.0 at the top to 1.0.
    focus: f32,
    /// Half the height of the sharp band.
    band: f32,
    /// Widest blur, in pixels on a 720 pixel high screen.
    blur: f32,
    vignette: f32,
    grain: f32,
    seed: f32,
    // WebGL2 needs uniforms in multiples of 16 bytes.
    padding: Vec2,
}

impl Default for Lens {
    fn default() -> Self {
        Self {
            focus: 0.55,
            band: 0.26,
            blur: 5.0,
            vignette: 0.32,
            grain: 0.05,
            seed: 0.0,
            padding: Vec2::ZERO,
        }
    }
}

impl FullscreenMaterial for Lens {
    fn fragment_shader() -> ShaderRef {
        "embedded://claboom/lens.wesl".into()
    }
}

// Helper functions

fn change_grain(mut ticks: MessageReader<FrameTick>, mut lenses: Query<&mut Lens>) {
    let Some(tick) = ticks.read().last() else {
        return;
    };
    for mut lens in &mut lenses {
        lens.seed = (tick.0 % 101) as f32 * 0.731;
    }
}
