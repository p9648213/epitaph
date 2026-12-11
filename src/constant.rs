use crate::vertex::Vertex;

pub const GRASS_VERTEX: &[Vertex] = &[
    Vertex {
        position: [-1.0, 1.0, 0.0],
        uv: [0.0, 8.0],
    },
    Vertex {
        position: [-1.0, -1.0, 0.0],
        uv: [0.0, 0.0],
    },
    Vertex {
        position: [1.0, 1.0, 0.0],
        uv: [8.0, 8.0],
    },
    Vertex {
        position: [1.0, -1.0, 0.0],
        uv: [8.0, 0.0],
    },
];

pub const GRASS_INDICES: &[u16] = &[0, 1, 2, 2, 1, 3];
