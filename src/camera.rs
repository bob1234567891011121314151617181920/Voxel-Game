use cgmath::*;
use std::f32::EPSILON;
use std::f32::consts::FRAC_PI_2;
use std::time::Duration;
use winit::keyboard::KeyCode;

use crate::settings;


const SAFE_FRAC_PI_2: f32 = FRAC_PI_2 - EPSILON;

#[rustfmt::skip]
pub const OPENGL_TO_WGPU_MATRIX: cgmath::Matrix4<f32> = cgmath::Matrix4::from_cols(
    cgmath::Vector4::new(1.0, 0.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 1.0, 0.0, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 0.0),
    cgmath::Vector4::new(0.0, 0.0, 0.5, 1.0),
);

#[derive(Debug)]
pub struct Camera {
    pub position: Point3<f32>,
    pub yaw: Rad<f32>,
    pub pitch: Rad<f32>,
}

impl Camera {
    pub fn new<V: Into<Point3<f32>>, Y: Into<Rad<f32>>, P: Into<Rad<f32>>>(
        position: V,
        yaw: Y,
        pitch: P,
    ) -> Self {
        Self {
            position: position.into(),
            yaw: yaw.into(),
            pitch: pitch.into(),
        }
    }

    pub fn calculate_matrix(&self) -> Matrix4<f32> {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        Matrix4::look_to_rh(
            self.position,
            Vector3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw).normalize(),
            Vector3::unit_y(),
        )
    }

    pub fn view_directions(&self) -> (Vector3<f32>, Vector3<f32>, Vector3<f32>) {
        let (sin_pitch, cos_pitch) = self.pitch.0.sin_cos();
        let (sin_yaw, cos_yaw) = self.yaw.0.sin_cos();

        let forward = Vector3::new(cos_pitch * cos_yaw, sin_pitch, cos_pitch * sin_yaw).normalize();
        let world_up = Vector3::unit_y();
        let right = forward.cross(world_up).normalize();
        let up = right.cross(forward).normalize();

        const EPSILON: f32 = 1.0e-6 ;
        if right.magnitude2() < EPSILON {
            let horizontal_forward = Vector3::new(cos_yaw, 0.0, sin_yaw).normalize();
            horizontal_forward.cross(world_up);
        }

        (forward, right, up)
    }
}

pub struct Projection {
    aspect: f32,
    fovy: Rad<f32>,
    znear: f32,
    zfar: f32,
}

impl Projection {
    pub fn new<F: Into<Rad<f32>>>(width: u32, height: u32, fovy: F, znear: f32, zfar: f32) -> Self {
        Self {
            aspect: width as f32 / height as f32,
            fovy: fovy.into(),
            znear,
            zfar,
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        self.aspect = width as f32 / height as f32;
    }

    pub fn calculate_matrix(&self) -> Matrix4<f32> {
        OPENGL_TO_WGPU_MATRIX * perspective(self.fovy, self.aspect, self.znear, self.zfar)
    }
}

#[derive(Debug)]
pub struct CameraController {
    amount_left: f32,
    amount_right: f32,
    amount_forward: f32,
    amount_backward: f32,
    amount_up: f32,
    amount_down: f32,
    rotate_horizontal: f32,
    rotate_vertical: f32,
    pub speed: f32,
    pub sensitivity: f32,
}

impl CameraController {
    pub fn new(speed: f32, sensitivity: f32) -> Self {
        Self {
            amount_left: 0.0,
            amount_right: 0.0,
            amount_forward: 0.0,
            amount_backward: 0.0,
            amount_up: 0.0,
            amount_down: 0.0,
            rotate_horizontal: 0.0,
            rotate_vertical: 0.0,
            speed,
            sensitivity,
        }
    }

    pub fn update_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    pub fn update_sensitivity(&mut self, sensitivity: f32) {
        self.sensitivity = sensitivity;
    }

    pub fn reset_camera(&mut self) {
        self.sensitivity = settings::START_CAMERA_SENSITIVITY;
        self.speed = settings::START_CAMERA_SPEED;
    }

    pub fn handle_key(&mut self, key: KeyCode, pressed: bool) -> bool {
        let amount = if pressed { 1.0 } else { 0.0 };
        match key {
            KeyCode::KeyW | KeyCode::ArrowUp => {
                self.amount_forward = amount;
                true
            }
            KeyCode::KeyS | KeyCode::ArrowDown => {
                self.amount_backward = amount;
                true
            }
            KeyCode::KeyA | KeyCode::ArrowLeft => {
                self.amount_left = amount;
                true
            }
            KeyCode::KeyD | KeyCode::ArrowRight => {
                self.amount_right = amount;
                true
            }
            KeyCode::KeyQ => {
                self.amount_up = amount;
                true
            }
            KeyCode::KeyE => {
                self.amount_down = amount;
                true
            }
            _ => false,
        }
    }

    pub fn handle_mouse(&mut self, mouse_dx: f64, mouse_dy: f64) {
        self.rotate_horizontal = mouse_dx as f32;
        self.rotate_vertical = mouse_dy as f32;
    }

    pub fn update_camera(&mut self, camera: &mut Camera, dt: Duration) {
        let dt = dt.as_secs_f32();

        let (yaw_sin, yaw_cos) =  camera.yaw.0.sin_cos();
        let forward = Vector3::new(yaw_cos, 0.0, yaw_sin).normalize();
        let right = Vector3::new(-yaw_sin, 0.0, yaw_cos).normalize();

        camera.position += forward * (self.amount_forward - self.amount_backward) * self.speed * dt;
        camera.position += right * (self.amount_right - self.amount_left) * self.speed * dt;

        camera.position.y += (self.amount_up - self.amount_down) * self.speed * dt;

        camera.yaw += Rad(self.rotate_horizontal) * self.sensitivity * dt;
        camera.pitch += Rad(-self.rotate_vertical) * self.sensitivity * dt;

        self.rotate_horizontal = 0.0;
        self.rotate_vertical = 0.0;

        if camera.pitch < -Rad(SAFE_FRAC_PI_2) {
            camera.pitch = -Rad(SAFE_FRAC_PI_2);
        } else if camera.pitch > Rad(SAFE_FRAC_PI_2) {
            camera.pitch = Rad(SAFE_FRAC_PI_2)
        }
    }
}

struct Plane {
    normal: Vector3<f32>,
    distance: f32,
}

impl Plane {
    fn new(normal: Vector3<f32>, point: Point3<f32>) -> Self {
        let distance = normal.dot(point.to_vec());
        Self { normal, distance }
    }

    fn distence_aabb(&self, center: Point3<f32>, half_size: Vector3<f32>) -> f32 {
        let contribution = 
            half_size.x * self.normal.x.abs() +
            half_size.y * self.normal.y.abs() +
            half_size.z * self.normal.z.abs();
        self.normal.dot(center.to_vec()) - self.distance + contribution
    }
}

pub struct Frustum {
    top_plane: Plane,
    bottom_plane: Plane,
    right_plane: Plane,
    left_plane: Plane,
    far_plane: Plane,
    near_plane: Plane,
}

impl Frustum {
    pub fn new<F: Into<Rad<f32>>>(
        camera: &Camera,
        aspect_ratio: f32,
        field_of_view_y: F,
        near_distance: f32,
        far_distance: f32,
    ) -> Self {
        let field_of_view_y = field_of_view_y.into();

        let (forward, right, up) = camera.view_directions();

        let half_vertical_side = far_distance * (field_of_view_y.0 * 0.5).tan();
        let half_horizontal_side = half_vertical_side * aspect_ratio;

        let forward_far = forward * far_distance;

        let near_plane = Plane::new(
            forward,
            camera.position + forward * near_distance,
        );

        let far_plane = Plane::new(
            -forward,
            camera.position + forward_far,
        );

        let right_plane = Plane::new(
            (forward_far - right * half_horizontal_side).cross(up).normalize(),
            camera.position,
        );

        let left_plane = Plane::new(
            up.cross(forward_far + right * half_horizontal_side).normalize(),
            camera.position,
        );

        let top_plane = Plane::new(
            right.cross(forward_far - up * half_vertical_side).normalize(),
            camera.position,
        );

        let bottom_plane = Plane::new(
            (forward_far + up * half_vertical_side).cross(right).normalize(),
            camera.position,
        );

        Self {
            top_plane,
            bottom_plane,
            right_plane,
            left_plane,
            far_plane,
            near_plane,
        }
    }

    pub fn update<F: Into<Rad<f32>>>(
        &mut self,
        camera: &Camera,
        aspect_ratio: f32,
        field_of_view_y: F,
        near_distance: f32,
        far_distance: f32,
    ) {
        let field_of_view_y = field_of_view_y.into();

        let (forward, right, up) = camera.view_directions();

        let half_vertical_side = far_distance * (field_of_view_y.0 * 0.5).tan();
        let half_horizontal_side = half_vertical_side * aspect_ratio;

        let forward_far = forward * far_distance;

        self.near_plane = Plane::new(
            forward,
            camera.position + forward * near_distance,
        );

        self.far_plane = Plane::new(
            -forward,
            camera.position + forward_far,
        );

        self.right_plane = Plane::new(
            (forward_far - right * half_horizontal_side).cross(up).normalize(),
            camera.position,
        );

        self.left_plane = Plane::new(
            up.cross(forward_far + right * half_horizontal_side).normalize(),
            camera.position,
        );

        self.top_plane = Plane::new(
            right.cross(forward_far - up * half_vertical_side).normalize(),
            camera.position,
        );

        self.bottom_plane = Plane::new(
            (forward_far + up * half_vertical_side).cross(right).normalize(),
            camera.position,
        );
    }

    pub fn is_inside_frustum(&self ,center: Point3<f32>, half_size:Vector3<f32>) -> bool {
        let b = 0.0;
        if 
            self.bottom_plane.distence_aabb(center, half_size) > b && 
            self.top_plane.distence_aabb(center, half_size) > b &&
            self.near_plane.distence_aabb(center, half_size) > b &&
            self.far_plane.distence_aabb(center, half_size) > b &&
            self.right_plane.distence_aabb(center, half_size) > b &&
            self.left_plane.distence_aabb(center, half_size) > b
        {
            return true;
        }
        return false;
    }
}

