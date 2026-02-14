use glium::{IndexBuffer, VertexBuffer};
use glium::{backend::glutin::Display, glutin::surface::WindowSurface};

use crate::stage::{ParticleGrid, Stage};
use crate::vertex_def::Vertex;

pub fn generate_indices(vertices: &Vec<Vertex>, particle_grid: &ParticleGrid) -> Vec<u32> {
    
}

pub fn make_buffers(display: &Display<WindowSurface>, stage: &Stage, particle_grid: &ParticleGrid) -> (VertexBuffer<Vertex>, IndexBuffer<u32>) {
    let vertices = stage.particles.iter().map(|x| x.to_vertex()).collect();
    let indices = generate_indices(&vertices, particle_grid);
    
    let vertex_buffer = VertexBuffer::new(display, &vertices).unwrap();
    let index_buffer = IndexBuffer::new(display, glium::index::PrimitiveType::TrianglesList, &indices).unwrap();

    return (vertex_buffer, index_buffer);
}