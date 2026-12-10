use std::path::Path;

use glam::{Vec2, Vec3};

use crate::shader::{Interpolate, Vertex};

#[derive(Clone, Copy)]
pub struct MeshVarying {
    pub uv: Vec2,
    pub normal: Vec3,
}

impl Interpolate for MeshVarying {
    fn lerp(a: &Self, b: &Self, t: f32) -> Self {
        Self {
            uv: Interpolate::lerp(&a.uv, &b.uv, t),
            normal: Interpolate::lerp(&a.normal, &b.normal, t),
        }
    }

    fn bary(a: &Self, b: &Self, c: &Self, w: [f32; 3]) -> Self {
        Self {
            uv: Interpolate::bary(&a.uv, &b.uv, &c.uv, w),
            normal: Interpolate::bary(&a.normal, &b.normal, &c.normal, w),
        }
    }
}

pub struct Mesh {
    vertices: Vec<Vertex<MeshVarying>>,
    indices: Vec<usize>,
}

impl Mesh {
    pub fn from_obj(path: impl AsRef<Path> + std::fmt::Debug) -> Self {
        let (models, _materials) =
            tobj::load_obj(path, &tobj::GPU_LOAD_OPTIONS).expect("Failed to load OBJ");

        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        for model in models {
            let mesh = model.mesh;
            let vertex_offset = vertices.len();

            for i in 0..mesh.positions.len() / 3 {
                let pos = Vec3::new(
                    mesh.positions[i * 3],
                    mesh.positions[i * 3 + 1],
                    -mesh.positions[i * 3 + 2],
                );
                let uv = if i * 2 + 1 < mesh.texcoords.len() {
                    Vec2::new(mesh.texcoords[i * 2], mesh.texcoords[i * 2 + 1])
                } else {
                    Vec2::ZERO
                };
                let normal = if i * 3 + 2 < mesh.normals.len() {
                    Vec3::new(
                        mesh.normals[i * 3],
                        mesh.normals[i * 3 + 1],
                        -mesh.normals[i * 3 + 2],
                    )
                    .normalize_or_zero()
                } else {
                    Vec3::ZERO
                };
                vertices.push(Vertex {
                    pos,
                    varying: MeshVarying { uv, normal },
                });
            }

            indices.extend(mesh.indices.into_iter().map(|i| vertex_offset + i as usize));
        }

        Self { vertices, indices }
    }
    pub fn cube() -> Self {
        Self {
            vertices: vec![
                // Front face (z = -0.5)
                Vertex {
                    pos: Vec3::new(-0.5, 0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 1.0),
                        normal: Vec3::new(0.0, 0.0, -1.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, -0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 0.0),
                        normal: Vec3::new(0.0, 0.0, -1.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, -0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 0.0),
                        normal: Vec3::new(0.0, 0.0, -1.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, 0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 1.0),
                        normal: Vec3::new(0.0, 0.0, -1.0),
                    },
                },
                // Back face (z = 0.5)
                Vertex {
                    pos: Vec3::new(0.5, 0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 1.0),
                        normal: Vec3::new(0.0, 0.0, 1.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, -0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 0.0),
                        normal: Vec3::new(0.0, 0.0, 1.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, -0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 0.0),
                        normal: Vec3::new(0.0, 0.0, 1.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, 0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 1.0),
                        normal: Vec3::new(0.0, 0.0, 1.0),
                    },
                },
                // Left face (x = -0.5)
                Vertex {
                    pos: Vec3::new(-0.5, 0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 1.0),
                        normal: Vec3::new(-1.0, 0.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, -0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 0.0),
                        normal: Vec3::new(-1.0, 0.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, -0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 0.0),
                        normal: Vec3::new(-1.0, 0.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, 0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 1.0),
                        normal: Vec3::new(-1.0, 0.0, 0.0),
                    },
                },
                // Right face (x = 0.5)
                Vertex {
                    pos: Vec3::new(0.5, 0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 1.0),
                        normal: Vec3::new(1.0, 0.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, -0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 0.0),
                        normal: Vec3::new(1.0, 0.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, -0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 0.0),
                        normal: Vec3::new(1.0, 0.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, 0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 1.0),
                        normal: Vec3::new(1.0, 0.0, 0.0),
                    },
                },
                // Top face (y = 0.5)
                Vertex {
                    pos: Vec3::new(-0.5, 0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 1.0),
                        normal: Vec3::new(0.0, 1.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, 0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 0.0),
                        normal: Vec3::new(0.0, 1.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, 0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 0.0),
                        normal: Vec3::new(0.0, 1.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, 0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 1.0),
                        normal: Vec3::new(0.0, 1.0, 0.0),
                    },
                },
                // Bottom face (y = -0.5)
                Vertex {
                    pos: Vec3::new(-0.5, -0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 1.0),
                        normal: Vec3::new(0.0, -1.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(-0.5, -0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(0.0, 0.0),
                        normal: Vec3::new(0.0, -1.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, -0.5, 0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 0.0),
                        normal: Vec3::new(0.0, -1.0, 0.0),
                    },
                },
                Vertex {
                    pos: Vec3::new(0.5, -0.5, -0.5),
                    varying: MeshVarying {
                        uv: Vec2::new(1.0, 1.0),
                        normal: Vec3::new(0.0, -1.0, 0.0),
                    },
                },
            ],
            indices: vec![
                0, 1, 2, 2, 3, 0, // Front
                4, 5, 6, 6, 7, 4, // Back
                8, 9, 10, 10, 11, 8, // Left
                12, 13, 14, 14, 15, 12, // Right
                16, 17, 18, 18, 19, 16, // Top
                20, 21, 22, 22, 23, 20, // Bottom
            ],
        }
    }

    pub fn vertices(&self) -> &[Vertex<MeshVarying>] {
        &self.vertices
    }
    pub fn indices(&self) -> &[usize] {
        &self.indices
    }
}
