// All constants in the code come from this settings file.

use std::ops::RangeInclusive;

//camera settings
pub const START_CAMERA_POSITION: (f32, f32, f32) = (-10.0, 40.0, -10.0);
pub const START_CAMERA_YAW_DEG: f32 = 45.0;
pub const START_CAMERA_PITCH_DEG: f32 = -30.0;

pub const CAMERA_FOVY_DEG: f32 = 45.0;
pub const CAMERA_NEAR_DISTANCE: f32 = 0.1;
pub const CAMERA_FAR_DISTANCE: f32 = 100.0;

pub const START_CAMERA_SPEED: f32 = 4.0;
pub const CAMERA_SPEED_RANGE: RangeInclusive<f32> = 1.0..=50.0;

pub const START_CAMERA_SENSITIVITY: f32 = 0.25;
pub const CAMERA_SENSITIVITY_RANGE: RangeInclusive<f32> = 0.01..=3.125;

//chunk settings
pub const CHUNK_SIZE: usize = 32; // keep in sync with shader
pub const RENDER_DISTANCE: usize = 8; //must be evem

#[repr(u32)]
#[derive(Clone, Copy)]
pub enum Face {
    Up = 0,    // +Y
    Down = 1,  // -Y
    Right = 2, // +X
    Left = 3,  // -X
    Front = 4, // +Z
    Back = 5,  // -Z
}
