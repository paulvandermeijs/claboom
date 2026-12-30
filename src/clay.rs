//! # Clay material
//!
//! Bevy's standard material with a shader extension that adds everything a
//! hand leaves behind on clay.

use bevy::{
    asset::embedded_asset,
    color::{ColorToComponents, ColorToPacked},
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::render_resource::{AsBindGroup, ShaderType},
    shader::ShaderRef,
};

use crate::stop_motion::FrameTick;

/// The material of everything on the table.
pub type ClayMaterial = ExtendedMaterial<StandardMaterial, ClayExtension>;

pub struct ClayPlugin;

impl Plugin for ClayPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "clay.wesl");
        app.add_plugins(MaterialPlugin::<ClayMaterial>::default())
            .add_systems(PreStartup, create_materials)
            .add_systems(Update, boil);
    }
}

/// The materials pieces are made with. Their colours come from the mesh.
#[derive(Resource)]
pub struct ClayMaterials {
    /// The landscape: broad marks.
    pub ground: Handle<ClayMaterial>,
    /// Tanks and other small pieces: fine marks.
    pub piece: Handle<ClayMaterial>,
    /// The paper sweep behind the set.
    pub backdrop: Handle<ClayMaterial>,
    /// Glossy beads for eyes.
    pub bead: Handle<StandardMaterial>,
}

#[derive(Asset, AsBindGroup, Clone, Debug, Reflect)]
pub struct ClayExtension {
    #[uniform(100)]
    params: ClayParams,
}

impl MaterialExtension for ClayExtension {
    fn fragment_shader() -> ShaderRef {
        "embedded://claboom/clay.wesl".into()
    }
}

/// Mirrors the `Clay` struct in `clay.wesl`.
#[derive(Clone, Copy, Debug, Reflect, ShaderType)]
struct ClayParams {
    marks: Vec4,
    finish: Vec4,
    sky: Vec4,
    ground: Vec4,
}

// Helper functions

fn create_materials(
    mut commands: Commands,
    mut clays: ResMut<Assets<ClayMaterial>>,
    mut standards: ResMut<Assets<StandardMaterial>>,
) {
    let ground = clays.add(clay(Vec4::new(0.13, 0.86, 0.75, 1.2), 0.34, 0.16));
    let piece = clays.add(clay(Vec4::new(0.035, 0.75, 2.6, 1.0), 0.25, 0.22));
    let backdrop = clays.add(clay(Vec4::new(0.025, 0.0, 0.35, 0.3), 0.0, 0.0));
    let bead = standards.add(StandardMaterial {
        base_color: Color::srgb(0.03, 0.025, 0.02),
        perceptual_roughness: 0.12,
        clearcoat: 1.0,
        ..default()
    });

    commands.insert_resource(ClayMaterials {
        ground,
        piece,
        backdrop,
        bead,
    });
}

fn clay(marks: Vec4, grime: f32, boil: f32) -> ClayMaterial {
    let base = StandardMaterial {
        perceptual_roughness: 0.68,
        reflectance: 0.42,
        clearcoat: 0.06,
        clearcoat_perceptual_roughness: 0.6,
        ..default()
    };
    let light = |hex: u32, strength: f32| {
        let [_, red, green, blue] = hex.to_be_bytes();
        let color: LinearRgba = Srgba::from_u8_array_no_alpha([red, green, blue]).into();
        (color.to_vec3() * strength).extend(1.0)
    };
    let params = ClayParams {
        marks,
        finish: Vec4::new(0.6, grime, 0.0, boil),
        sky: light(0x00f4_f2ff, 0.62),
        ground: light(0x00e0_c0a8, 0.46),
    };

    ClayMaterial {
        base,
        extension: ClayExtension { params },
    }
}

/// Clay is touched between two frames, so its surface never quite repeats.
fn boil(
    mut ticks: MessageReader<FrameTick>,
    materials: Res<ClayMaterials>,
    mut assets: ResMut<Assets<ClayMaterial>>,
) {
    let Some(tick) = ticks.read().last() else {
        return;
    };
    // Every other frame: a surface that crawls at full speed distracts.
    let seed = (tick.0 / 2 % 97) as f32;
    for handle in [&materials.ground, &materials.piece] {
        let Some(mut material) = assets.get_mut(handle) else {
            continue;
        };
        material.extension.params.finish.z = seed;
    }
}
