use crate::models::vec3::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scalar {
    pub coordinate: Vec3,
    pub value: f32,
}
