#[cfg(not(feature = "bevy_math"))]
pub use glam::Vec3;

#[cfg(feature = "bevy_math")]
pub use bevy_math::Vec3;

use crate::{
    constants::{EDGE_CONNECTION, EDGE_TABLE, TRIANGLE_TABLE},
    math::interpolate_vec,
    models::{scalar::Scalar, triangle3d::Triangle3d, vertex_buffer::VertexBuffer},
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

    (0..14)
        .step_by(3)
        .take_while(|&i| triangle_entry[i] >= 0)
        .map(|i| {
            Triangle3d::new(
                vertices[triangle_entry[i] as usize],
                vertices[triangle_entry[i + 1] as usize],
                vertices[triangle_entry[i + 2] as usize],
            )
        })
        .collect()
}

pub fn get_vertex_buffer(corners: [Scalar; 8]) -> Option<VertexBuffer> {
    let mut cube_flag_index: u8 = 0;

    for (i, corner) in corners.iter().enumerate() {
        if corner.value >= 0.0 {
            cube_flag_index |= 1 << i;
        }
    }

    let edge_flags = EDGE_TABLE[cube_flag_index as usize];

    if edge_flags == 0 {
        return None;
    }

    Some(VertexBuffer::new(
        &get_vertices(edge_flags, corners),
        &TRIANGLE_TABLE[cube_flag_index as usize],
    ))
}

fn get_vertices(edge_flags: u16, corners: [Scalar; 8]) -> [Vec3; 12] {
    std::array::from_fn(|i| {
        if edge_flags & (1 << i) != 0 {
            let (a, b) = EDGE_CONNECTION[i];

            interpolate_vec(
                corners[a].coordinate,
                corners[b].coordinate,
                corners[a].value,
                corners[b].value,
            )
        } else {
            Vec3::NAN
        }
    })
}

pub fn get_normals(vertices: &[Vec3], sample: impl Fn(Vec3) -> f32) -> Vec<Vec3> {
    let epsilon = 0.01;
    let x_vec = Vec3::new(epsilon, 0.0, 0.0);
    let y_vec = Vec3::new(0.0, epsilon, 0.0);
    let z_vec = Vec3::new(0.0, 0.0, epsilon);

    vertices
        .iter()
        .map(|v| {
            let x = sample(v - x_vec) - sample(v + x_vec);
            let y = sample(v - y_vec) - sample(v + y_vec);
            let z = sample(v - z_vec) - sample(v + z_vec);

            let gradient = Vec3::new(x, y, z);
            gradient.try_normalize().unwrap_or(gradient)
        })
        .collect()
}
