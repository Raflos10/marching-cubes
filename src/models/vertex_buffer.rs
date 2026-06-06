#[cfg(not(feature = "bevy_math"))]
pub use glam::Vec3;

#[cfg(feature = "bevy_math")]
pub use bevy_math::Vec3;

pub struct VertexBuffer {
    pub vertices: Vec<Vec3>,
    pub indices: Vec<u32>,
}

impl VertexBuffer {
    pub(crate) fn new(vertices: &[Vec3], indices: &[i8]) -> Self {
        let indices = indices
            .into_iter()
            .filter_map(|&v| (v >= 0).then(|| v as u32))
            .collect();

        Self {
            vertices: vertices.to_vec(),
            indices: indices,
        }
    }

    pub fn clean(self) -> Self {
        let mut old_to_new = vec![u32::MAX; self.vertices.len()];
        let mut new_count = 0;
        let new_vertices = self
            .vertices
            .iter()
            .enumerate()
            .flat_map(|(i, &v)| {
                if !v.is_nan() {
                    old_to_new[i] = new_count;
                    new_count += 1;
                    Some(v)
                } else {
                    None
                }
            })
            .collect::<Vec<Vec3>>();

        let new_indices = self
            .indices
            .iter()
            .map(|&i| old_to_new[i as usize])
            .collect::<Vec<u32>>();

        Self {
            vertices: new_vertices,
            indices: new_indices,
        }
    }

    pub fn reduce(collection: Vec<VertexBuffer>) -> Option<Self> {
        collection.into_iter().reduce(|mut acc, item| {
            acc.indices.extend(
                item.indices
                    .iter()
                    .map(|&v| v + acc.vertices.len() as u32)
                    .collect::<Vec<u32>>(),
            );
            acc.vertices.extend(item.vertices);

            acc
        })
    }
}
