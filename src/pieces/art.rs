//! # Art
//!
//! The baked pictures of cardboard and clay. Some sheets hold a row of
//! replacement parts, as a stop-motion animator would make them.

use bevy::{
    asset::RenderAssetUsages,
    image::{
        CompressedImageFormats, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType,
    },
    prelude::*,
};

/// Pictures are baked at twice the size they were drawn at.
const DENSITY: f32 = 2.0;
/// Halvings of a picture, for windows smaller than it was baked for.
const MIP_LEVELS: u32 = 4;

/// The words on their sheet, in order.
const WORDS: [&str; 13] = [
    "You", "Bluebell", "Mustard", "Grape", "Minty", "Player", "Pellet", "Big lump", "Splitter",
    "Roller", "Digger", "Mud pie", "Claboom",
];

/// The winners on the sheet with headlines, after the one for nobody.
const WINNERS: [&str; 10] = [
    "You", "Bluebell", "Mustard", "Grape", "Minty", "Player 1", "Player 2", "Player 3", "Player 4",
    "Player 5",
];

/// The frames of a plate: bare, and a coat of paint to lay over it.
pub const BARE: usize = 0;
pub const PAINT: usize = 1;

/// One picture file.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Sheet {
    Arrow,
    Back,
    Badges,
    Ball,
    Banner,
    Console,
    Digits,
    Disc,
    Faces,
    Fire,
    Headlines,
    Heads,
    Health,
    Info,
    Menu,
    Needle,
    Next,
    Pin,
    Plate,
    Play,
    Ring,
    Score,
    Shells,
    Steps,
    Words,
}

impl Sheet {
    const ALL: [(Self, &'static [u8]); 25] = [
        (Self::Arrow, include_bytes!("../../assets/ui/arrow.png")),
        (Self::Back, include_bytes!("../../assets/ui/back.png")),
        (Self::Badges, include_bytes!("../../assets/ui/badges.png")),
        (Self::Ball, include_bytes!("../../assets/ui/ball.png")),
        (Self::Banner, include_bytes!("../../assets/ui/banner.png")),
        (Self::Console, include_bytes!("../../assets/ui/console.png")),
        (Self::Digits, include_bytes!("../../assets/ui/digits.png")),
        (Self::Disc, include_bytes!("../../assets/ui/disc.png")),
        (Self::Faces, include_bytes!("../../assets/ui/faces.png")),
        (Self::Fire, include_bytes!("../../assets/ui/fire.png")),
        (
            Self::Headlines,
            include_bytes!("../../assets/ui/headlines.png"),
        ),
        (Self::Heads, include_bytes!("../../assets/ui/heads.png")),
        (Self::Health, include_bytes!("../../assets/ui/health.png")),
        (Self::Info, include_bytes!("../../assets/ui/info.png")),
        (Self::Menu, include_bytes!("../../assets/ui/menu.png")),
        (Self::Needle, include_bytes!("../../assets/ui/needle.png")),
        (Self::Next, include_bytes!("../../assets/ui/next.png")),
        (Self::Pin, include_bytes!("../../assets/ui/pin.png")),
        (Self::Plate, include_bytes!("../../assets/ui/plate.png")),
        (Self::Play, include_bytes!("../../assets/ui/play.png")),
        (Self::Ring, include_bytes!("../../assets/ui/ring.png")),
        (Self::Score, include_bytes!("../../assets/ui/score.png")),
        (Self::Shells, include_bytes!("../../assets/ui/shells.png")),
        (Self::Steps, include_bytes!("../../assets/ui/steps.png")),
        (Self::Words, include_bytes!("../../assets/ui/words.png")),
    ];

    /// Size of one frame, as drawn.
    pub const fn size(self) -> Vec2 {
        match self {
            Self::Back => Vec2::new(250.0, 150.0),
            Self::Banner => Vec2::new(800.0, 144.0),
            Self::Headlines => Vec2::new(640.0, 72.0),
            Self::Menu => Vec2::new(1080.0, 240.0),
            Self::Next => Vec2::new(360.0, 150.0),
            Self::Play => Vec2::new(230.0, 190.0),
            Self::Score => Vec2::new(470.0, 128.0),
            Self::Steps => Vec2::splat(64.0),
            Self::Arrow => Vec2::new(100.0, 76.0),
            Self::Badges => Vec2::splat(32.0),
            Self::Ball => Vec2::splat(30.0),
            Self::Console => Vec2::new(1360.0, 240.0),
            Self::Digits => Vec2::new(36.0, 44.0),
            Self::Disc => Vec2::splat(100.0),
            Self::Faces | Self::Heads => Vec2::new(100.0, 120.0),
            Self::Fire => Vec2::new(220.0, 180.0),
            Self::Health => Vec2::new(150.0, 30.0),
            Self::Info => Vec2::new(310.0, 136.0),
            Self::Needle => Vec2::new(180.0, 110.0),
            Self::Pin => Vec2::splat(24.0),
            Self::Plate => Vec2::new(290.0, 136.0),
            Self::Ring => Vec2::splat(90.0),
            Self::Shells => Vec2::new(72.0, 80.0),
            Self::Words => Vec2::new(150.0, 44.0),
        }
    }

    /// The part of the picture that holds a frame, counted row by row.
    pub fn frame(self, index: usize) -> Rect {
        let columns = match self {
            Self::Badges => 3,
            Self::Digits => 12,
            Self::Needle => 6,
            Self::Steps => 2,
            Self::Shells => 7,
            _ => 1,
        };
        let size = self.size() * DENSITY;
        let place = Vec2::new((index % columns) as f32, (index / columns) as f32);

        Rect::from_corners(place * size, (place + Vec2::ONE) * size)
    }
}

/// The loaded pictures, in the order of [`Sheet`].
#[derive(Resource)]
pub struct Art(Vec<Handle<Image>>);

impl Art {
    pub fn image(&self, sheet: Sheet) -> Handle<Image> {
        self.0[sheet as usize].clone()
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, load);
}

/// The frame that announces the winner of a round, if there is one.
pub fn headline_frame(winner: Option<&str>) -> usize {
    let place = winner.and_then(|name| WINNERS.iter().position(|known| *known == name));

    place.map_or(0, |place| place + 1)
}

/// The frame of a word on its sheet.
pub fn word_frame(word: &str) -> Option<usize> {
    WORDS.iter().position(|known| *known == word)
}

// Helper functions

fn load(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let art = Sheet::ALL
        .iter()
        .map(|(sheet, png)| match decode(png) {
            Ok(image) => images.add(image),
            Err(err) => {
                warn!("the picture {sheet:?} could not be loaded: {err}");
                Handle::default()
            }
        })
        .collect();
    commands.insert_resource(Art(art));
}

fn decode(png: &[u8]) -> Result<Image, bevy::image::TextureError> {
    let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mipmap_filter: ImageFilterMode::Linear,
        ..ImageSamplerDescriptor::linear()
    });
    let mut image = Image::from_buffer(
        png,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        sampler,
        RenderAssetUsages::RENDER_WORLD,
    )?;
    add_mipmaps(&mut image);

    Ok(image)
}

fn add_mipmaps(image: &mut Image) {
    let size = image.size();
    let Some(data) = &mut image.data else {
        return;
    };
    let mut size = (size.x as usize, size.y as usize);
    let mut level = data.clone();
    for _ in 1..MIP_LEVELS {
        level = halve(&level, size);
        size = (size.0 / 2, size.1 / 2);
        data.extend_from_slice(&level);
    }
    image.texture_descriptor.mip_level_count = MIP_LEVELS;
}

/// Averages blocks of two by two pixels. Pixels count by how opaque they are,
/// or the edges would take on the colour of the air around them.
fn halve(pixels: &[u8], (width, height): (usize, usize)) -> Vec<u8> {
    let mut half = Vec::with_capacity(pixels.len() / 4);
    for y in 0..height / 2 {
        for x in 0..width / 2 {
            let block = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                let start = ((y * 2 + dy) * width + x * 2 + dx) * 4;
                &pixels[start..start + 4]
            });
            let alpha: u32 = block.iter().map(|pixel| u32::from(pixel[3])).sum();
            for channel in 0..3 {
                let sum: u32 = block
                    .iter()
                    .map(|pixel| u32::from(pixel[channel]) * u32::from(pixel[3]))
                    .sum();
                half.push((sum / alpha.max(1)) as u8);
            }
            half.push((alpha / 4) as u8);
        }
    }

    half
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{players::Players, weapons::Weapon};

    #[test]
    fn sheets_are_listed_in_order_and_hold_whole_frames() {
        for (index, (sheet, png)) in Sheet::ALL.iter().enumerate() {
            assert_eq!(*sheet as usize, index);
            let image = decode(png).expect("the picture is a valid PNG");
            let frame = sheet.frame(0).size();
            let size = image.size_f32();
            assert!((size % frame).max_element() < 0.5, "{sheet:?}");
        }
    }

    #[test]
    fn every_weapon_has_its_word() {
        assert!(
            Weapon::ALL
                .iter()
                .all(|weapon| word_frame(weapon.name()).is_some())
        );
    }

    #[test]
    fn every_winner_has_a_headline() {
        let one_human = Players::new(1, 4);
        let five_humans = Players::new(5, 0);
        for player in one_human.0.iter().chain(&five_humans.0) {
            assert!(headline_frame(Some(&player.name)) > 0, "{}", player.name);
        }
        assert_eq!(headline_frame(None), 0);
    }

    #[test]
    fn halving_ignores_the_colour_of_air() {
        let clay = [200, 100, 50, 255];
        let air = [0, 0, 0, 0];
        let pixels = [clay, air, air, clay].concat();

        assert_eq!(halve(&pixels, (2, 2)), vec![200, 100, 50, 127]);
    }
}
