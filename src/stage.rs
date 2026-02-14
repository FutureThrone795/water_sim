use std::rc::Rc;

use crate::particle::Particle;

pub const GRID_SIZE: [usize; 2] = [16, 9];

pub type ParticleGrid = [[Vec<Rc<Particle>>; GRID_SIZE[0]]; GRID_SIZE[1]]; 

pub struct Stage {
    pub bounds: [f32; 2],
    pub particles: Vec<Rc<Particle>>
}

impl Stage {
    pub fn generate_grid(&self) -> ParticleGrid {
        let mut particle_grid: ParticleGrid = std::array::from_fn(|_| std::array::from_fn(|_| vec![])); // Initialize a 2d array of empty vectors

        for particle in &self.particles {
            let x_index = ((particle.pos[0] * GRID_SIZE[0] as f32) / self.bounds[0]) as usize;
            let y_index = ((particle.pos[1] * GRID_SIZE[1] as f32) / self.bounds[1]) as usize;

            let e = &mut particle_grid[x_index][y_index];
            e.push(particle.clone());
        }

        return particle_grid;
    }
}