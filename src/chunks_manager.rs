use cgmath::*;
use std::collections::HashMap;

use crate::chunk;
use crate::camera;

use crate::settings::CHUNK_SIZE;
use crate::settings::RENDER_DISTANCE;

const HALF_RENDER_DISTANCE: i32 = RENDER_DISTANCE as i32 / 2;

pub struct ChunksManager  {
    pub current_chunk: Vector3<i32>,
    chunks: HashMap<(i32, i32, i32), chunk::Chunk>,
    render_list: Vec<(i32, i32, i32)>,
}

impl ChunksManager {
    pub fn new() -> Self {
        Self {
            current_chunk: Vector3::new(0, 0, 0),
            chunks: HashMap::new(),
            render_list: Vec::new(),
        }
    }

    fn unload_chunks(&mut self) {
        self.chunks.retain(|&(x, y, z), _| {
            (x - self.current_chunk.x).abs() <= HALF_RENDER_DISTANCE &&
            (y - self.current_chunk.y).abs() <= HALF_RENDER_DISTANCE &&
            (z - self.current_chunk.z).abs() <= HALF_RENDER_DISTANCE
        });
    }

    fn create_render_list(&mut self ,frustum: &camera::Frustum) {
        self.render_list.clear();

        let half = CHUNK_SIZE as f32 * 0.5;
        let half_size = Vector3::new(half, half, half);

        for &(x, y, z) in self.chunks.keys() {
            let world_position = Vector3::new(
                x as f32 * CHUNK_SIZE as f32,
                y as f32 * CHUNK_SIZE as f32,
                z as f32 * CHUNK_SIZE as f32,
            );

            let center = Point3::new(
                world_position.x + half,
                world_position.y + half,
                world_position.z + half,
            );

            if frustum.is_inside_frustum(center, half_size) {
                self.render_list.push((x, y, z));
            }
        }
    }

    fn load_chunks_around_current(&mut self, device: &wgpu::Device) {
        for x in (self.current_chunk.x - HALF_RENDER_DISTANCE)..=(self.current_chunk.x + HALF_RENDER_DISTANCE) {
            for y in (self.current_chunk.y - HALF_RENDER_DISTANCE)..=(self.current_chunk.y + HALF_RENDER_DISTANCE) {
                for z in (self.current_chunk.z - HALF_RENDER_DISTANCE)..=(self.current_chunk.z + HALF_RENDER_DISTANCE) {
                    let key = (x, y, z);
                    if self.chunks.contains_key(&key) {
                        continue;
                    }


                    let mut blocks = [[[false; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE];
                    if y == 0 {
                        let amplitude = 8.0;
                        let frequency = 0.3;
                        for block_x in 0..CHUNK_SIZE {
                            for block_z in 0..CHUNK_SIZE {
                                let world_x = (x * CHUNK_SIZE as i32 + block_x as i32) as f32;
                                let world_z = (z * CHUNK_SIZE as i32 + block_z as i32) as f32;

                                let sine_height = (world_x * frequency).sin() * (world_z * frequency).sin();
                                let terrain_y = (sine_height * amplitude) + 16.0;

                                for block_y in 0..CHUNK_SIZE { 

                                    let world_y = y * CHUNK_SIZE as i32 + block_y as i32;

                                    if world_y <= terrain_y as i32{
                                    blocks[block_x][block_y][block_z] = true;
                                    }
                                }
                            }
                        }
                    }

                    let chunk = chunk::Chunk::new(device, blocks);
                    if !chunk.is_empty() {
                        self.chunks.insert(key, chunk);
                    }
                }
            }
        }
    }

    pub fn update(
        &mut self,
        device: &wgpu::Device,
        camera: &camera::Camera,
        frustum: &camera::Frustum,
    ) {
        let new_chunk = Vector3::new(
            (camera.position.x / CHUNK_SIZE as f32).floor() as i32,
            (camera.position.y / CHUNK_SIZE as f32).floor() as i32,
            (camera.position.z / CHUNK_SIZE as f32).floor() as i32,
        );

        if new_chunk != self.current_chunk  {
            self.current_chunk = new_chunk;
            self.unload_chunks();
            self.load_chunks_around_current(device);
        }

        self.create_render_list(frustum);
    }

    pub fn get_chunks_rendered(&self) -> usize {
        self.render_list.len()
    }

    pub fn render
    (
        &mut self,
        render_pass: &mut wgpu::RenderPass,
        camera_bind_group: &wgpu::BindGroup,
        diffuse_bind_group: &wgpu::BindGroup,
    ) {
        for &(cx, cy, cz) in &self.render_list {
            if let Some(chunk) = self.chunks.get(&(cx, cy, cz)) {
                render_pass.set_immediates(
                    0,
                    bytemuck::cast_slice(&[cx, cy, cz, 0]),
                );
                chunk.draw(render_pass, camera_bind_group, diffuse_bind_group);
            }
        }
    }
}