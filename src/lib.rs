mod egui_handler;
mod texture;
mod camera;
mod settings;
mod chunk;
mod pipe_line;
mod chunks_manager;

use std::{iter, sync::Arc};

use cgmath::*;
use wgpu::util::DeviceExt;
use egui_wgpu::{RendererOptions, ScreenDescriptor};

use winit::{
    application::ApplicationHandler,
    event::*,
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowId},
};

use crate::pipe_line::RenderPipelineBuilder;
use crate::egui_handler::EguiHandler;

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct CameraUniform {
    view_position: [f32; 4],
    view_projection: [[f32; 4]; 4]
}

impl CameraUniform {
    fn new() -> Self{
        Self { 
            view_position: [0.0; 4], 
            view_projection: cgmath::Matrix4::identity().into() 
        }
    }

    fn update_view_projection(&mut self, camera: &camera::Camera, projection: &camera::Projection) {
        self.view_position = camera.position.to_homogeneous().into();
        self.view_projection = (projection.calculate_matrix() * camera.calculate_matrix()).into()
    }
}

struct State {
    device: wgpu::Device,
    queue: wgpu::Queue,

    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    is_surface_configured: bool,
    aspect_ratio: f32,

    camera: camera::Camera,
    projection: camera::Projection,
    camera_controller: camera::CameraController,
    camera_uniform: CameraUniform,
    camera_buffer: wgpu::Buffer,
    camera_bind_group: wgpu::BindGroup,
    camera_frustum: camera::Frustum,

    render_pipelines: [wgpu::RenderPipeline; 2],
    
    chunks_manager: chunks_manager::ChunksManager,

    #[allow(dead_code)]
    diffuse_texture_array: texture::TextureArray,
    diffuse_bind_group: wgpu::BindGroup,

    depth_texture: texture::Texture,

    egui_handler: EguiHandler,

    window: Arc<Window>,

    fps: f32,
    mouse_pressed: bool,
    is_fill_mode: bool,
}

impl State {
    async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());

        let size = window.inner_size();

        let surface = instance.create_surface(window.clone())?;

        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
            })
            .await
            .unwrap();

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::POLYGON_MODE_LINE | wgpu::Features::IMMEDIATES,
                required_limits: wgpu::Limits {
                    max_immediate_size: 16,
                    ..Default::default()
                },
                memory_hints: Default::default(),
                trace: wgpu::Trace::Off,
                ..Default::default()
            })
            .await?;

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            width: size.width,
            height: size.height,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        let texture_array_bind_group_layout= device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { 
            label: Some("Texture Array Bind Group Layout"), 
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    count: None,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { 
                        sample_type: wgpu::TextureSampleType::Float { filterable: true }, 
                        view_dimension: wgpu::TextureViewDimension::D2Array, 
                        multisampled: false, 
                    }
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    count: None,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering)
                }
            ] 
        });

        let diffuse_bytes_array: &[&[u8]] = &[
            include_bytes!("grass_texture.png"),
        ];
        
        let diffuse_texture_array = texture::TextureArray::from_bytes(&device, &queue, diffuse_bytes_array, "Texture Array").unwrap();

        let diffuse_bind_group = {device.create_bind_group(&wgpu::BindGroupDescriptor { 
            label: Some("Diffuse Bind Group"), 
            layout: &texture_array_bind_group_layout, 
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&diffuse_texture_array.view)
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&diffuse_texture_array.sampler)
                }

            ] 
        })};

        let camera = camera::Camera::new(
            settings::START_CAMERA_POSITION,
            cgmath::Deg(settings::START_CAMERA_YAW_DEG),
            cgmath::Deg(settings::START_CAMERA_PITCH_DEG),
        );
        let projection = camera::Projection::new(
            config.width,
            config.height,
            cgmath::Deg(settings::CAMERA_FOVY_DEG),
            settings::CAMERA_NEAR_DISTANCE,
            settings::CAMERA_FAR_DISTANCE,
        );
        let camera_controller = camera::CameraController::new(
            settings::START_CAMERA_SPEED,
            settings::START_CAMERA_SENSITIVITY,
        );

        let aspect_ratio = size.width as f32 / size.height as f32;

        let camera_frustum = camera::Frustum::new(
            &camera,
            aspect_ratio,
            cgmath::Deg(settings::CAMERA_FOVY_DEG),
            settings::CAMERA_NEAR_DISTANCE,
            settings::CAMERA_FAR_DISTANCE,
        );
        

        let mut camera_uniform = CameraUniform::new();
        camera_uniform.update_view_projection(&camera, &projection);

        let camera_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::cast_slice(&[camera_uniform]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST
        });

        let camera_bind_group_layout = {device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { 
            label: Some("Camera_Bind_Group_Layout"), 
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    count: None,
                    visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer { 
                        ty: wgpu::BufferBindingType::Uniform, 
                        has_dynamic_offset: false, 
                        min_binding_size: None 
                    }
                }
            ]
        })};

        let camera_bind_group = {device.create_bind_group(&wgpu::BindGroupDescriptor { 
            label: Some("Camera_Bind_Group"), 
            layout: &camera_bind_group_layout, 
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: camera_buffer.as_entire_binding(),
                }
            ] 
        })};

        let chunks_manager = chunks_manager::ChunksManager::new();

        let depth_texture = texture::Texture::create_depth_texture(&device, &config, "Depth Texture");

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("shader.wgsl").into()),
        });

        let render_pipeline_layout =
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Render Pipeline Layout"),
                bind_group_layouts: &[
                    Some(&texture_array_bind_group_layout),
                    Some(&camera_bind_group_layout),
                ],

                immediate_size: 16,
            });

        let mut render_pipeline_blueprint = RenderPipelineBuilder::new();

        render_pipeline_blueprint
            .label("Render Pipeline")
            .layout(&render_pipeline_layout)

            .vertex_shader(&shader)
            .vertex_entry_point("vs_main")

            .fragment_shader(&shader)
            .fragment_entry_point("fs_main")

            .vertex_buffer()

            .color_state(wgpu::ColorTargetState {
                format: config.format,
                blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })

            .primitive_topology(wgpu::PrimitiveTopology::TriangleList)
            .front_face(wgpu::FrontFace::Ccw)
            .cull_mode(Some(wgpu::Face::Back))

            .depth_stencil(wgpu::DepthStencilState {
                format: texture::Texture::DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            })

            .sample_count(1)
            .sample_mask(!0);

        let fill_mode_render_pipeline = render_pipeline_blueprint.build(&device)?;
        let line_mode_render_pipeline = render_pipeline_blueprint.polygon_mode(wgpu::PolygonMode::Line).build(&device)?;

        let render_pipelines = [fill_mode_render_pipeline ,line_mode_render_pipeline];

        let egui_handler = EguiHandler::new(
            &device,
            config.format,
            RendererOptions::default(),
            &window,
        );

        Ok(Self {
            device,
            queue,

            surface,
            config,
            is_surface_configured: false,
            aspect_ratio,

            camera,
            projection,
            camera_controller,
            camera_uniform,
            camera_buffer,
            camera_bind_group,
            camera_frustum,

            render_pipelines,
            chunks_manager,

            diffuse_texture_array,
            diffuse_bind_group,

            depth_texture,

            egui_handler,


            window,

            fps: 0.0,
            mouse_pressed: false,
            is_fill_mode: true,
        })
    }

    fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.projection.resize(width, height);
            self.config.width = width;
            self.config.height = height;
            self.aspect_ratio = width as f32 / height as f32;
            self.surface.configure(&self.device, &self.config);
            self.depth_texture = texture::Texture::create_depth_texture(&self.device, &self.config, "Depth Texture");
            self.is_surface_configured = true;
        }
    }

    fn update(&mut self, dt: std::time::Duration) {
        // Exponential Moving Average algorithm  
        const EMA_FRAMES: f32 = 0.5;
        let current = 1.0 / dt.as_secs_f32();
        let factor = 1.0 - (-dt.as_secs_f32() / EMA_FRAMES).exp();
        self.fps = self.fps + (current - self.fps) * factor;


        self.camera_controller.update_camera(&mut self.camera, dt);
        self.camera_frustum.update(
            &self.camera,
            self.aspect_ratio,
            cgmath::Deg(settings::CAMERA_FOVY_DEG),
            settings::CAMERA_NEAR_DISTANCE,
            settings::CAMERA_FAR_DISTANCE,
        );
        self.camera_uniform.update_view_projection(&self.camera, &self.projection);


        self.chunks_manager.update(
            &self.device,
            &self.camera,
            &self.camera_frustum,
        );

        self.queue.write_buffer(
            &self.camera_buffer, 
            0, 
            bytemuck::cast_slice(&[self.camera_uniform])
        );
    }

    fn handle_key(&mut self, event_loop: &ActiveEventLoop, key: KeyCode, pressed: bool) {
        if !self.camera_controller.handle_key(key, pressed) {
            match (key ,pressed) {
                (KeyCode::Escape, true) => event_loop.exit(),
                _ => {}
            }
        }
    }

    fn handle_mouse_button(&mut self, button: MouseButton ,pressed: bool) {
        match button {
            MouseButton::Left => self.mouse_pressed = pressed,
            _=> {}
        }
    }

    fn render(&mut self) -> Result<(), wgpu::CurrentSurfaceTexture> {
        self.window.request_redraw();
        if !self.is_surface_configured {
            return Ok(());
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) => texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            other => return Err(other)
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Encoder"),
        });

        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Scene Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { 
                    view: &self.depth_texture.view, 
                    depth_ops: Some(wgpu::Operations { 
                        load: wgpu::LoadOp::Clear(1.0), 
                        store: wgpu::StoreOp::Store 
                    }), 
                    stencil_ops: None 
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            if self.is_fill_mode {
                render_pass.set_pipeline(&self.render_pipelines[0]);
            } else {
                render_pass.set_pipeline(&self.render_pipelines[1]);
            }

            self.chunks_manager.render(
                &mut render_pass, 
                &self.camera_bind_group, 
                &self.diffuse_bind_group, 
            );
        }

        self.egui_ui(&mut encoder, &view);

        self.queue.submit(iter::once(encoder.finish()));
        output.present();

        Ok(())
    }

    fn egui_ui(&mut self, encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView) {
        self.egui_handler.begin_frame(&self.window);
        let fps_text = format!("fps: {}" ,self.fps as u16);

        let p = self.camera.position;
        let camera_position_text = format!("camera position: X: {:.2}, Y: {:.2}, Z: {:.2}", p.x, p.y, p.z);

        let cp = self.chunks_manager.current_chunk;
        let camera_chunk_position_text = format!("camera position: X: {:}, Y: {:}, Z: {:}", cp.x, cp.y, cp.z);

        let cr = self.chunks_manager.get_chunks_rendered();
        let chunks_rendered_text = format!("chunks rendered: {:}", cr);

        egui::Window::new("🛠 Debug Info")
        .resizable(false)
        .collapsible(true)
        .default_open(true)
        .show(&self.egui_handler.state.egui_ctx(), |ui| {
            
            // Performance & Stats
            ui.label(egui::RichText::new("Performance").strong().underline());
            
            egui::Grid::new("debug_stats_grid")
                .num_columns(4)
                .spacing([5.0, 4.0])
                .show(ui, |ui| {
                    ui.label("FPS:");
                    ui.monospace(fps_text);
                    ui.end_row();

                    ui.label("Pos:");
                    ui.monospace(camera_position_text);
                    ui.end_row();

                    ui.label("Chunk pos:");
                    ui.monospace(camera_chunk_position_text);
                    ui.end_row();

                    ui.label("Chunks rendered");
                    ui.monospace(chunks_rendered_text);
                    ui.end_row();
                });

            ui.separator();

            // Controls
            ui.label(egui::RichText::new("Camera Settings").strong());
            ui.add_space(4.0);

            ui.checkbox(&mut self.is_fill_mode, "🔲 Fill Mode");

            let mut speed = self.camera_controller.speed;
            if ui
                .add(
                    egui::Slider::new(&mut speed, settings::CAMERA_SPEED_RANGE)
                        .text("Speed")
                        .suffix(" m/s"),
                )
                .changed()
            {
                self.camera_controller.update_speed(speed);
            }

            let mut sensitivity = self.camera_controller.sensitivity;
            if ui
                .add(
                    egui::Slider::new(&mut sensitivity, settings::CAMERA_SENSITIVITY_RANGE)
                        .text("Sensitivity"),
                )
                .changed()
            {
                self.camera_controller.update_sensitivity(sensitivity);
            }

            // Actions
            ui.separator();
            if ui.button("Reset Camera").clicked() {
                self.camera_controller.reset_camera(); 
            }
        });

        let size = self.window.inner_size();
        let screen_descriptor = ScreenDescriptor {
            size_in_pixels: [size.width, size.height],
            pixels_per_point: self.window.scale_factor() as f32,
        };

        self.egui_handler.end_frame_and_draw(
            &self.device,
            &self.queue,
            encoder,
            &self.window,
            view,
            screen_descriptor,
        );
    }
}

struct App {
    state: Option<State>,
    last_time: instant::Instant,
}

impl App {
    fn new() -> Self {
        Self { 
            state: None,
            last_time: instant::Instant::now()
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {

        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_title("App"))
                .unwrap(),
        );

        self.state = Some(pollster::block_on(State::new(window)).unwrap());
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let state = match &mut self.state {
            Some(canvas) => canvas,
            None => return,
        };

        if state.egui_handler.handle_input(&state.window, &event) {return};

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => state.resize(size.width, size.height),

            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(key),
                    state: key_state,
                    ..
                },
                ..
            } => state.handle_key(event_loop, key, key_state.is_pressed()),

            WindowEvent::MouseInput {
                state: btn_state,
                button,
                ..
            } => state.handle_mouse_button(button, btn_state.is_pressed()),

            WindowEvent::RedrawRequested => {
                let dt = self.last_time.elapsed();
                self.last_time = instant::Instant::now();
                state.update(dt);
                match state.render() {
                    Ok(_) => {}
                    Err(wgpu::CurrentSurfaceTexture::Suboptimal(_) | wgpu::CurrentSurfaceTexture::Outdated) => {
                        let size = state.window.inner_size();
                        state.resize(size.width, size.height);
                    }
                    Err(e) => {
                        log::error!("Unable to render {:?}", e);
                    }
                }
            }
            _ => {}
        }
    }

    fn device_event(
            &mut self,
            _event_loop: &ActiveEventLoop,
            _device_id: DeviceId,
            event: DeviceEvent,
        ) {
        let state = if let Some(state) = &mut self.state {
            state
        } else {
            return;
        };

        match event {
            DeviceEvent::MouseMotion { delta: (dx,dy) } =>  {
                if state.mouse_pressed {
                    state.camera_controller.handle_mouse(dx, dy);
                }  
            }
            _ => {}
        }
    }
}

pub fn run() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;
    let mut app = App::new();
    event_loop.run_app(&mut app)?;

    Ok(())
}