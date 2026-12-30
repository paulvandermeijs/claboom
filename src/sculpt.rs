//! # Sculpting
//!
//! Everything made of clay in the game is a signed distance field on a grid:
//! negative inside the clay, positive in the air. Fields can be scooped out,
//! added to and broken into pieces, and are turned into a mesh to be drawn.

pub mod field;
pub mod islands;
pub mod mesher;
pub mod paint;
pub mod shapes;

pub use field::Field;
pub use mesher::ClayMesh;
pub use paint::Paint;
