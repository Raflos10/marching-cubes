use std::collections::HashMap;

#[cfg(not(feature = "bevy_math"))]
pub use glam::Vec3;

#[cfg(feature = "bevy_math")]
pub use bevy_math::Vec3;

use crate::{
    constants::{EDGE_CONNECTION, EDGE_TABLE, TRIANGLE_TABLE},
    math::interpolate_vec,
    models::{scalar::Scalar, triangle3d::Triangle3d},
};

pub(crate) mod constants;
pub(crate) mod math;
pub mod models;

pub fn get_triangles(corners: [Scalar; 8]) -> Vec<Triangle3d> {
    let mut cube_flag_index: u8 = 0;

    for (i, corner) in corners.iter().enumerate() {
        if corner.value >= 0.0 {
            cube_flag_index |= 1 << i;
        }
    }

    let edge_flags = EDGE_TABLE[cube_flag_index as usize];

    if edge_flags == 0 {
        return vec![];
    }

    let vertices = get_vertices(edge_flags, corners);

    let triangle_entry = TRIANGLE_TABLE[cube_flag_index as usize];

    let mut result = vec![];
    for i in (0..14).step_by(3) {
        if triangle_entry[i] < 0 {
            break;
        }

        result.push(Triangle3d::new(
            vertices[&(triangle_entry[i])],
            vertices[&(triangle_entry[i + 1])],
            vertices[&(triangle_entry[i + 2])],
        ));
    }

    result
}

fn get_vertices(edge_flags: u16, corners: [Scalar; 8]) -> HashMap<i8, Vec3> {
    let mut result = HashMap::new();

    for i in 0..12 {
        if edge_flags & (1 << i) != 0 {
            let (a, b) = EDGE_CONNECTION[i];
            result.insert(
                i as i8,
                interpolate_vec(
                    corners[a].coordinate,
                    corners[b].coordinate,
                    corners[a].value,
                    corners[b].value,
                ),
            );
        }
    }

    result
}

pub fn get_vertex_gradients(vertices: Vec<Vec3>, sample: impl Fn(Vec3) -> f32) -> Vec<Vec3> {
    vertices
        .iter()
        .map(|v| {
            let x_vec = Vec3::new(0.01, 0.0, 0.0);
            let y_vec = Vec3::new(0.0, 0.01, 0.0);
            let z_vec = Vec3::new(0.0, 0.0, 0.01);

            let x = sample(v - x_vec) - sample(v + x_vec);
            let y = sample(v - y_vec) - sample(v + y_vec);
            let z = sample(v - z_vec) - sample(v + z_vec);

            Vec3 { x, y, z }
        })
        .collect()
}

pub fn get_normals(gradients: Vec<Vec3>) -> Vec<Vec3> {
    gradients
        .into_iter()
        .map(|g| g.try_normalize().unwrap_or(g))
        .collect()
}
