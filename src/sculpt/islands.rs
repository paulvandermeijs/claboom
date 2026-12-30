//! # Islands
//!
//! Finds clay that has lost its connection to the ground and lifts it out of
//! the field, so that it can fall as a piece of its own.

use bevy::math::{IVec3, Vec3};

use super::{Field, Paint};

/// Clay with fewer samples than this crumbles instead of falling as a piece.
const MIN_SAMPLES: usize = 60;
const NEIGHBOURS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];

/// Removes every loose piece from `field` and returns the larger ones.
///
/// Each returned field is centred on its own origin; the position says where
/// that origin was. Clay is anchored when it touches anything below `floor`.
pub fn take_loose_pieces(field: &mut Field, floor: f32) -> Vec<(Vec3, Field)> {
    let anchored_below = field.coord_at(Vec3::Y * floor).y;
    let mut seen = vec![false; field.distances().len()];
    for index in 0..seen.len() {
        let is_anchor = field.coord(index).y <= anchored_below && field.distances()[index] < 0.0;
        if is_anchor && !seen[index] {
            flood(field, index, &mut seen);
        }
    }

    let mut pieces = Vec::new();
    for index in 0..seen.len() {
        if seen[index] || field.distances()[index] >= 0.0 {
            continue;
        }
        let members = flood(field, index, &mut seen);
        let piece = (members.len() >= MIN_SAMPLES).then(|| copy_piece(field, &members));
        for member in members {
            let coord = field.coord(member);
            let paint = field.paint_at(coord);
            field.set(coord, field.cell * 0.5, paint);
        }
        pieces.extend(piece);
    }

    pieces
}

// Helper functions

fn flood(field: &Field, start: usize, seen: &mut [bool]) -> Vec<usize> {
    let mut members = vec![start];
    seen[start] = true;
    let mut next = 0;
    while next < members.len() {
        let coord = field.coord(members[next]);
        next += 1;
        for offset in NEIGHBOURS {
            let Some(index) = field.index(coord + offset) else {
                continue;
            };
            if seen[index] || field.distances()[index] >= 0.0 {
                continue;
            }
            seen[index] = true;
            members.push(index);
        }
    }

    members
}

fn copy_piece(field: &Field, members: &[usize]) -> (Vec3, Field) {
    let coords = || members.iter().map(|member| field.coord(*member));
    let low = coords().fold(IVec3::MAX, IVec3::min) - IVec3::splat(2);
    let high = coords().fold(IVec3::MIN, IVec3::max) + IVec3::splat(2);
    let dims = high - low + IVec3::ONE;
    let sum: Vec3 = coords().map(|coord| field.position(coord)).sum();
    let center = sum / members.len() as f32;
    let mut piece = Field::empty(field.position(low) - center, field.cell, dims);
    copy_air(field, &mut piece, low);
    for coord in coords() {
        piece.set(coord - low, field.at(coord), field.paint_at(coord));
    }

    (center, piece)
}

/// Copies the air around the piece, whose distances place the surface.
fn copy_air(field: &Field, piece: &mut Field, low: IVec3) {
    let dims = piece.dims();
    for z in 0..dims.z {
        for y in 0..dims.y {
            for x in 0..dims.x {
                let coord = IVec3::new(x, y, z);
                let distance = field.at(coord + low);
                let distance = if distance > 0.0 { distance } else { field.cell };
                let paint: Paint = field.paint_at(coord + low);
                piece.set(coord, distance, paint);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sculpt::shapes;

    fn ground_and_ball(ball: Vec3) -> Field {
        Field::sculpt(Vec3::new(-3.0, -1.0, -3.0), Vec3::splat(4.0), 0.2, |p| {
            let ground = p.y.max(p.abs().max_element() - 2.5);
            (ground.min(shapes::sphere(p, ball, 0.8)), Paint::Ochre)
        })
    }

    #[test]
    fn floating_clay_is_taken_out_of_the_field() {
        let ball = Vec3::new(0.0, 2.0, 0.0);
        let mut field = ground_and_ball(ball);

        let pieces = take_loose_pieces(&mut field, -0.5);

        assert_eq!(pieces.len(), 1);
        assert!(pieces[0].0.distance(ball) < 0.1);
        assert!(pieces[0].1.sample(Vec3::ZERO) < 0.0);
        assert!(field.sample(ball) > 0.0);
    }

    #[test]
    fn clay_that_touches_the_ground_stays() {
        let mut field = ground_and_ball(Vec3::new(0.0, 0.5, 0.0));

        assert!(take_loose_pieces(&mut field, -0.5).is_empty());
        assert!(field.sample(Vec3::new(0.0, 1.0, 0.0)) < 0.0);
    }
}
