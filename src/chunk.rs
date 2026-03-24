use crate::{
    chunk,
    settings::{CHUNK_SIZE, Face},
};
use wgpu::{self, util::DeviceExt};

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    compressed_data: u32,
}

impl Vertex {
    pub fn desc() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[wgpu::VertexAttribute {
                offset: 0,
                shader_location: 0,
                format: wgpu::VertexFormat::Uint32,
            }],
        }
    }
}

struct ChunkMesh {
    vertices: Vec<Vertex>,
    vertex_buffer: Option<wgpu::Buffer>,
    vertex_count: u32,
    is_buffer_updated: bool,
}

impl ChunkMesh {
    pub fn new(
        blocks: [[[bool; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE],
    ) -> Self {
        let mut chunk_mesh = Self {
            vertices: vec![],
            vertex_buffer: None,
            vertex_count: 0,
            is_buffer_updated: false,
        };

        chunk_mesh.build(blocks);
        chunk_mesh
    }

    fn build(&mut self, blocks: [[[bool; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE]) {
        self.vertices.clear();
        self.is_buffer_updated = false;

        for x in 0..CHUNK_SIZE {
            for y in 0..CHUNK_SIZE {
                for z in 0..CHUNK_SIZE {
                    if !blocks[x][y][z] { continue; }
                    let (x, y, z) = (x as u32, y as u32, z as u32);

                    if y < CHUNK_SIZE as u32 - 1 && !blocks[x as usize][y as usize + 1][z as usize] {
                        self.add_face( x, y, z, Face::Up);
                    }
                    if y != 0 && !blocks[x as usize][y as usize - 1][z as usize] {
                        self.add_face( x, y, z, Face::Down);
                    }
                    if x != CHUNK_SIZE as u32 - 1 && !blocks[x as usize + 1][y as usize][z as usize] {
                        self.add_face(x, y, z, Face::Right);
                    }
                    if x != 0 && !blocks[x as usize - 1][y as usize][z as usize] {
                        self.add_face(x, y, z, Face::Left);
                    }
                    if z != CHUNK_SIZE as u32 - 1 && !blocks[x as usize][y as usize][z as usize + 1] {
                        self.add_face(x, y, z, Face::Front);
                    }
                    if z != 0 && !blocks[x as usize][y as usize][z as usize - 1] {
                        self.add_face(x, y, z, Face::Back);
                    }
                }
            }
        }

        self.vertex_count = self.vertices.len() as u32;
    }

    fn add_face(&mut self, x: u32, y: u32, z: u32, face: Face) {
        match face {
            Face::Up => {
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z, face, 0) });
            }

            Face::Down => {
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z + 1, face, 0) });
            }

            Face::Right => {
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z + 1, face, 0) });
            }

            Face::Left => {
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z, face, 0) });
            }

            Face::Front => {
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z + 1, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z + 1, face, 0) });
            }

            Face::Back => {
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x, y + 1, z, face, 0) });
                self.vertices.push(Vertex { compressed_data: Self::compressed_vertex_data(x + 1, y + 1, z, face, 0) });
            }
        }
        self.is_buffer_updated = false
    }

    fn compressed_vertex_data(x: u32, y: u32, z: u32, face: Face, texture_layer: u32) -> u32 {
        let mut compressed_data = 0;
        compressed_data |= x & 63;
        compressed_data |= (y & 63) << 6;
        compressed_data |= (z & 63) << 12;
        compressed_data |= (face as u32 & 7) << 18;
        compressed_data |= (texture_layer & 2047) << 21;
        compressed_data
    }

    fn update_buffer(&mut self, device: &wgpu::Device) {
        self.vertex_buffer = Some(
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Chunk Vertex Buffer"),
                contents: bytemuck::cast_slice(&self.vertices),
                usage: wgpu::BufferUsages::VERTEX,
            })
        );

        self.vertex_count = self.vertices.len() as u32;
        self.is_buffer_updated = true;

        println!("Vertex count: {}", self.vertex_count);
    }
}

pub struct Chunk {
    #[allow(dead_code)]
    pub blocks: [[[bool; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE],
    chunk_mesh: chunk::ChunkMesh,
}

impl Chunk {
    pub fn new(blocks: [[[bool; CHUNK_SIZE]; CHUNK_SIZE]; CHUNK_SIZE]) -> Self {
        let chunk_mesh = chunk::ChunkMesh::new(blocks);
        Self { blocks, chunk_mesh }
    }

    pub fn draw(
        &mut self, 
        device: &wgpu::Device,
        render_pass: &mut wgpu::RenderPass,
        camera_bind_group: &wgpu::BindGroup,
        diffuse_bind_group: &wgpu::BindGroup
    ) {
        if self.chunk_mesh.vertex_count == 0 {return;}
        if !self.chunk_mesh.is_buffer_updated {
            self.chunk_mesh.update_buffer(device);
        }

        if let Some(ref buffer) = self.chunk_mesh.vertex_buffer  {
            render_pass.set_vertex_buffer(0, buffer.slice(..));
            render_pass.set_bind_group(0, diffuse_bind_group, &[]);
            render_pass.set_bind_group(1, camera_bind_group, &[]);
            render_pass.draw(0..self.chunk_mesh.vertex_count, 0..1);
        }
    }

    pub fn add_face(&mut self, x: u32, y: u32, z: u32, face: Face) {
        self.chunk_mesh.add_face(x, y, z, face);
    }
}
