#[cfg(not(feature = "bevy"))]
pub use glam::Vec3;

#[cfg(feature = "bevy")]
pub use bevy_math::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scalar {
    pub coordinate: Vec3,
    pub value: f32,
}
