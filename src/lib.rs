use std::collections::HashMap;

use crate::{
    constants::{EDGE_TABLE, TRIANGLE_TABLE},
    math::interpolate_vec,
    models::{scalar::Scalar, triangle3d::Triangle3d, vec3::Vec3},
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

    if edge_flags & 1 != 0 {
        result.insert(
            0,
            interpolate_vec(
                corners[0].coordinate,
                corners[1].coordinate,
                corners[0].value,
                corners[1].value,
            ),
        );
    }
    if edge_flags & 2 != 0 {
        result.insert(
            1,
            interpolate_vec(
                corners[1].coordinate,
                corners[2].coordinate,
                corners[1].value,
                corners[2].value,
            ),
        );
    }
    if edge_flags & 4 != 0 {
        result.insert(
            2,
            interpolate_vec(
                corners[2].coordinate,
                corners[3].coordinate,
                corners[2].value,
                corners[3].value,
            ),
        );
    }
    if edge_flags & 8 != 0 {
        result.insert(
            3,
            interpolate_vec(
                corners[3].coordinate,
                corners[0].coordinate,
                corners[3].value,
                corners[0].value,
            ),
        );
    }
    if edge_flags & 16 != 0 {
        result.insert(
            4,
            interpolate_vec(
                corners[4].coordinate,
                corners[5].coordinate,
                corners[4].value,
                corners[5].value,
            ),
        );
    }
    if edge_flags & 32 != 0 {
        result.insert(
            5,
            interpolate_vec(
                corners[5].coordinate,
                corners[6].coordinate,
                corners[5].value,
                corners[6].value,
            ),
        );
    }
    if edge_flags & 64 != 0 {
        result.insert(
            6,
            interpolate_vec(
                corners[6].coordinate,
                corners[7].coordinate,
                corners[6].value,
                corners[7].value,
            ),
        );
    }
    if edge_flags & 128 != 0 {
        result.insert(
            7,
            interpolate_vec(
                corners[7].coordinate,
                corners[4].coordinate,
                corners[7].value,
                corners[4].value,
            ),
        );
    }
    if edge_flags & 256 != 0 {
        result.insert(
            8,
            interpolate_vec(
                corners[0].coordinate,
                corners[4].coordinate,
                corners[0].value,
                corners[4].value,
            ),
        );
    }
    if edge_flags & 512 != 0 {
        result.insert(
            9,
            interpolate_vec(
                corners[1].coordinate,
                corners[5].coordinate,
                corners[1].value,
                corners[5].value,
            ),
        );
    }
    if edge_flags & 1024 != 0 {
        result.insert(
            10,
            interpolate_vec(
                corners[2].coordinate,
                corners[6].coordinate,
                corners[2].value,
                corners[6].value,
            ),
        );
    }
    if edge_flags & 2048 != 0 {
        result.insert(
            11,
            interpolate_vec(
                corners[3].coordinate,
                corners[7].coordinate,
                corners[3].value,
                corners[7].value,
            ),
        );
    }

    result
}
