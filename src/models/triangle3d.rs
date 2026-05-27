#[cfg(not(feature = "bevy_math"))]
pub use glam::Vec3;

#[cfg(feature = "bevy_math")]
pub use bevy_math::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle3d {
    pub vertices: [Vec3; 3],
}

impl Triangle3d {
    pub const fn new(a: Vec3, b: Vec3, c: Vec3) -> Self {
        Self {
            vertices: [a, b, c],
        }
    }
}

#[cfg(feature = "bevy_math")]
impl From<Triangle3d> for bevy_math::primitives::Triangle3d {
    fn from(triangle: Triangle3d) -> Self {
        Self::new(
            triangle.vertices[0],
            triangle.vertices[1],
            triangle.vertices[2],
        )
    }
}

#[cfg(feature = "bevy_math")]
impl From<bevy_math::primitives::Triangle3d> for Triangle3d {
    fn from(triangle: bevy_math::primitives::Triangle3d) -> Self {
        Self::new(
            triangle.vertices[0],
            triangle.vertices[1],
            triangle.vertices[2],
        )
    }
}
