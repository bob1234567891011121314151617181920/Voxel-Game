const CHUNK_SIZE: f32 = 32; //keep in sync with settings

struct Camera {
    view_position: vec4<f32>,
    view_projection: mat4x4<f32>,
}

@group(1) @binding(0)
var<uniform> camera: Camera;

struct VertexInput {
    @location(0) compressed_data: u32,
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) texture_coordinates: vec2<f32>,
    @location(1) @interpolate(flat) texture_index: u32,
}

var<immediate> chunk_position: vec4<i32>;

@vertex
fn vs_main(voxel_vertex: VertexInput) -> VertexOutput {
    let position_x = voxel_vertex.compressed_data & 63;
    let position_y = (voxel_vertex.compressed_data >> 6) & 63;
    let position_z = (voxel_vertex.compressed_data >> 12) & 63;
    let face       = (voxel_vertex.compressed_data >> 18) & 7;
    let texture_coordinates  = (voxel_vertex.compressed_data >> 21) & 2047;
    

    let world_offset = vec3<f32>(
        f32(chunk_position.x) * CHUNK_SIZE,
        f32(chunk_position.y) * CHUNK_SIZE,
        f32(chunk_position.z) * CHUNK_SIZE,
    );
    let local_position = vec3<f32>(f32(position_x), f32(position_y), f32(position_z));
    let world_position = local_position + world_offset;

    var u: f32;
    var v: f32;
    switch(face) {
        case 0, 1: { // +Y / -Y
            u = world_position.x;
            v = world_position.z;
        }
        case 2, 3: { // +X / -X
            u = world_position.z;
            v = world_position.y;
        }
        default: { // +Z / -Z
            u = world_position.x;
            v = world_position.y;
        }
    }

    var out: VertexOutput;
    out.clip_position       = camera.view_projection * vec4<f32>(world_position, 1.0);
    out.texture_coordinates = vec2<f32>(u, v);
    out.texture_index       = texture_coordinates;
    return out;
}

@group(0) @binding(0)
var texture_diffuse: texture_2d_array<f32>;

@group(0) @binding(1)
var sampler_diffuse: sampler;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(texture_diffuse, sampler_diffuse, in.texture_coordinates, in.texture_index);
}