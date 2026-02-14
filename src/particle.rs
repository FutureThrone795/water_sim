use crate::vertex_def::Vertex;

pub struct Particle {
    pub pos: [f32; 2],
    pub velocity: [f32; 2],
    pub color: [f32; 3]
}

impl Particle {
    pub fn to_vertex(&self) -> Vertex {
        return Vertex { position: self.pos, color: self.color }
    }
}