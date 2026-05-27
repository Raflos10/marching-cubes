#[cfg(not(feature = "bevy_math"))]
pub use glam::Vec3;

#[cfg(feature = "bevy_math")]
pub use bevy_math::Vec3;

pub(crate) fn interpolate(v1: f32, v2: f32, target: f32) -> f32 {
    let delta = v2 - v1;
    if delta == 0.0 {
        return 0.5;
    }
    (target - v1) / delta
}

pub(crate) fn interpolate_vec(a: Vec3, b: Vec3, v1: f32, v2: f32) -> Vec3 {
    let v_interpolated = interpolate(v1, v2, 0.0);
    a.lerp(b, v_interpolated)
}
