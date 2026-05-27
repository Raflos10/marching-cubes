#[cfg(not(feature = "bevy_math"))]
pub use glam::Vec3;

#[cfg(feature = "bevy_math")]
pub use bevy_math::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scalar {
    pub coordinate: Vec3,
    pub value: f32,
}
