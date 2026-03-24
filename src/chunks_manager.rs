const AMOUNT:usize = 2;
use std::collections::HashMap;

use crate::{chunk};

use crate::settings:: {
    CHUNK_SIZE,
    Face
};

pub struct ChunksManager {
    chunks: HashMap<cgmath::Vector3<i32>, chunk::Chunk>,
}

impl ChunksManager {
    pub fn new() -> Self {
        let mut chunks = HashMap::new();

        for x in 0..AMOUNT {
            for y in 0..AMOUNT {
                for z in 0..AMOUNT {
                    let pos = cgmath::Vector3::new(x as i32, y as i32, z as i32);
                    let mut blocks = [[[false; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE];

                    if y == 0 {
                        for cx in 0..CHUNK_SIZE {
                            for cy in 0..CHUNK_SIZE {
                                for cz in 0..CHUNK_SIZE {
                                    if cy == CHUNK_SIZE - 1 {
                                        blocks[cx][cy][cz] = true;
                                    }
                                }
                            }
                        }
                    }
                    chunks.insert(pos, chunk::Chunk::new(blocks));
                }
            }
        }

        let positions: Vec<_> = chunks.keys().cloned().collect();

        for position in positions {
            // Up: top border of current chunk vs bottom of chunk above
            let neighbor_pos = position + cgmath::Vector3::new(0, 1, 0);
            let faces_to_add = {
                let Some(chunk) = chunks.get(&position) else { continue };
                let neighbor = chunks.get(&neighbor_pos);
                let mut faces = Vec::new();
                for x in 0..CHUNK_SIZE {
                    for z in 0..CHUNK_SIZE {
                        if !chunk.blocks[x][CHUNK_SIZE - 1][z] { continue; }
                        if neighbor.map_or(true, |n| n.blocks[x][0][z]) { continue; }
                        faces.push((x as u32, CHUNK_SIZE as u32 - 1, z as u32));
                    }
                }
                faces
            };
            if let Some(chunk) = chunks.get_mut(&position) {
                for (x, y, z) in faces_to_add { chunk.add_face(x, y, z, Face::Up); }
            }

            // Down: bottom border of current chunk vs top of chunk below
            let neighbor_pos = position + cgmath::Vector3::new(0, -1, 0);
            let faces_to_add = {
                let Some(chunk) = chunks.get(&position) else { continue };
                let neighbor = chunks.get(&neighbor_pos);
                let mut faces = Vec::new();
                for x in 0..CHUNK_SIZE {
                    for z in 0..CHUNK_SIZE {
                        if !chunk.blocks[x][0][z] { continue; }
                        if neighbor.map_or(true, |n| n.blocks[x][CHUNK_SIZE - 1][z]) { continue; }
                        faces.push((x as u32, 0u32, z as u32));
                    }
                }
                faces
            };
            if let Some(chunk) = chunks.get_mut(&position) {
                for (x, y, z) in faces_to_add { chunk.add_face(x, y, z, Face::Down); }
            }

            // Right: right border of current chunk vs left of chunk to the right
            let neighbor_pos = position + cgmath::Vector3::new(1, 0, 0);
            let faces_to_add = {
                let Some(chunk) = chunks.get(&position) else { continue };
                let neighbor = chunks.get(&neighbor_pos);
                let mut faces = Vec::new();
                for y in 0..CHUNK_SIZE {
                    for z in 0..CHUNK_SIZE {
                        if !chunk.blocks[CHUNK_SIZE - 1][y][z] { continue; }
                        if neighbor.map_or(true, |n| n.blocks[0][y][z]) { continue; }
                        faces.push((CHUNK_SIZE as u32 - 1, y as u32, z as u32));
                    }
                }
                faces
            };
            if let Some(chunk) = chunks.get_mut(&position) {
                for (x, y, z) in faces_to_add { chunk.add_face(x, y, z, Face::Right); }
            }

            // Left: left border of current chunk vs right of chunk to the left
            let neighbor_pos = position + cgmath::Vector3::new(-1, 0, 0);
            let faces_to_add = {
                let Some(chunk) = chunks.get(&position) else { continue };
                let neighbor = chunks.get(&neighbor_pos);
                let mut faces = Vec::new();
                for y in 0..CHUNK_SIZE {
                    for z in 0..CHUNK_SIZE {
                        if !chunk.blocks[0][y][z] { continue; }
                        if neighbor.map_or(true, |n| n.blocks[CHUNK_SIZE - 1][y][z]) { continue; }
                        faces.push((0u32, y as u32, z as u32));
                    }
                }
                faces
            };
            if let Some(chunk) = chunks.get_mut(&position) {
                for (x, y, z) in faces_to_add { chunk.add_face(x, y, z, Face::Left); }
            }

            // Front: front border of current chunk vs back of chunk in front
            let neighbor_pos = position + cgmath::Vector3::new(0, 0, 1);
            let faces_to_add = {
                let Some(chunk) = chunks.get(&position) else { continue };
                let neighbor = chunks.get(&neighbor_pos);
                let mut faces = Vec::new();
                for x in 0..CHUNK_SIZE {
                    for y in 0..CHUNK_SIZE {
                        if !chunk.blocks[x][y][CHUNK_SIZE - 1] { continue; }
                        if neighbor.map_or(true, |n| n.blocks[x][y][0]) { continue; }
                        faces.push((x as u32, y as u32, CHUNK_SIZE as u32 - 1));
                    }
                }
                faces
            };
            if let Some(chunk) = chunks.get_mut(&position) {
                for (x, y, z) in faces_to_add { chunk.add_face(x, y, z, Face::Front); }
            }

            // Back: back border of current chunk vs front of chunk behind
            let neighbor_pos = position + cgmath::Vector3::new(0, 0, -1);
            let faces_to_add = {
                let Some(chunk) = chunks.get(&position) else { continue };
                let neighbor = chunks.get(&neighbor_pos);
                let mut faces = Vec::new();
                for x in 0..CHUNK_SIZE {
                    for y in 0..CHUNK_SIZE {
                        if !chunk.blocks[x][y][0] { continue; }
                        if neighbor.map_or(true, |n| n.blocks[x][y][CHUNK_SIZE - 1]) { continue; }
                        faces.push((x as u32, y as u32, 0u32));
                    }
                }
                faces
            };
            if let Some(chunk) = chunks.get_mut(&position) {
                for (x, y, z) in faces_to_add { chunk.add_face(x, y, z, Face::Back); }
            }
        }

        Self { chunks }
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        render_pass: &mut wgpu::RenderPass,
        camera_bind_group: &wgpu::BindGroup,
        diffuse_bind_group: &wgpu::BindGroup,
    ) {
        for (position, chunk) in self.chunks.iter_mut() {
            // Sending four i32s instead of three to meet 16-bit alignment requirements
            let data: [i32; 4] = [position.x, position.y, position.z, 0];
            render_pass.set_immediates(0, bytemuck::cast_slice(&data));
            chunk.draw(device, render_pass, camera_bind_group, diffuse_bind_group);
        }
    }
}