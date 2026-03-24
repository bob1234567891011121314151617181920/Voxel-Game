use crate::chunk::Vertex;
use anyhow::*;
use std::num::NonZeroU32;

pub(crate) struct RenderPipelineBuilder<'a> {
    label: Option<&'a str>,
    pipeline_layout: Option<&'a wgpu::PipelineLayout>,
    vertex_shader_module: Option<&'a wgpu::ShaderModule>,
    fragment_shader_module: Option<&'a wgpu::ShaderModule>,
    front_face: wgpu::FrontFace,
    cull_mode: Option<wgpu::Face>,
    depth_bias: i32,
    depth_bias_slope_scale: f32,
    depth_bias_clamp: f32,
    primitive_topology: wgpu::PrimitiveTopology,
    polygon_mode: wgpu::PolygonMode,
    color_target_states: Vec<Option<wgpu::ColorTargetState>>,
    depth_stencil_state: Option<wgpu::DepthStencilState>,
    index_format: wgpu::IndexFormat,
    vertex_buffer_layouts: Vec<wgpu::VertexBufferLayout<'a>>,
    multisample_count: u32,
    multisample_mask: u64,
    alpha_to_coverage_enabled: bool,
    multiview_mask: Option<NonZeroU32>,
    fragment_entry_point: Option<&'a str>,
    vertex_entry_point: Option<&'a str>,
}

impl<'a> RenderPipelineBuilder<'a> {
    pub fn new() -> Self {
        Self {
            label: None,
            pipeline_layout: None,
            vertex_shader_module: None,
            fragment_shader_module: None,
            front_face: wgpu::FrontFace::Ccw,
            cull_mode: None,
            depth_bias: 0,
            depth_bias_slope_scale: 0.0,
            depth_bias_clamp: 0.0,
            primitive_topology: wgpu::PrimitiveTopology::TriangleList,
            polygon_mode: wgpu::PolygonMode::Fill,
            color_target_states: Vec::new(),
            depth_stencil_state: None,
            index_format: wgpu::IndexFormat::Uint32,
            vertex_buffer_layouts: Vec::new(),
            multisample_count: 1,
            multisample_mask: !0,
            alpha_to_coverage_enabled: false,
            multiview_mask: None,
            vertex_entry_point: None,
            fragment_entry_point: None,
        }
    }

    #[allow(dead_code)]
    pub fn label(&mut self, label: &'a str) -> &mut Self {
        self.label = Some(label);
        self
    }

    #[allow(dead_code)]
    pub fn layout(&mut self, layout: &'a wgpu::PipelineLayout) -> &mut Self {
        self.pipeline_layout = Some(layout);
        self
    }

    #[allow(dead_code)]
    pub fn vertex_shader(&mut self, module: &'a wgpu::ShaderModule) -> &mut Self {
        self.vertex_shader_module = Some(module);
        self
    }

    #[allow(dead_code)]
    pub fn vertex_entry_point(&mut self, entry_point: &'a str) -> &mut Self {
        self.vertex_entry_point = Some(entry_point);
        self
    }

    #[allow(dead_code)]
    pub fn fragment_shader(&mut self, module: &'a wgpu::ShaderModule) -> &mut Self {
        self.fragment_shader_module = Some(module);
        self
    }

    #[allow(dead_code)]
    pub fn fragment_entry_point(&mut self, entry_point: &'a str) -> &mut Self {
        self.fragment_entry_point = Some(entry_point);
        self
    }

    #[allow(dead_code)]
    pub fn front_face(&mut self, front_face: wgpu::FrontFace) -> &mut Self {
        self.front_face = front_face;
        self
    }

    #[allow(dead_code)]
    pub fn cull_mode(&mut self, cull_mode: Option<wgpu::Face>) -> &mut Self {
        self.cull_mode = cull_mode;
        self
    }

    #[allow(dead_code)]
    pub fn depth_bias(&mut self, depth_bias: i32) -> &mut Self {
        self.depth_bias = depth_bias;
        self
    }

    #[allow(dead_code)]
    pub fn depth_bias_slope_scale(&mut self, depth_bias_slope_scale: f32) -> &mut Self {
        self.depth_bias_slope_scale = depth_bias_slope_scale;
        self
    }

    #[allow(dead_code)]
    pub fn depth_bias_clamp(&mut self, depth_bias_clamp: f32) -> &mut Self {
        self.depth_bias_clamp = depth_bias_clamp;
        self
    }

    #[allow(dead_code)]
    pub fn primitive_topology(&mut self, primitive_topology: wgpu::PrimitiveTopology) -> &mut Self {
        self.primitive_topology = primitive_topology;
        self
    }

    #[allow(dead_code)]
    pub fn polygon_mode(&mut self, polygon_mode: wgpu::PolygonMode) -> &mut Self {
        self.polygon_mode = polygon_mode;
        self
    }

    #[allow(dead_code)]
    pub fn color_state(&mut self, color_target_state: wgpu::ColorTargetState) -> &mut Self {
        self.color_target_states.push(Some(color_target_state));
        self
    }

    #[allow(dead_code)]
    pub fn depth_stencil(&mut self, depth_stencil_state: wgpu::DepthStencilState) -> &mut Self {
        self.depth_stencil_state = Some(depth_stencil_state);
        self
    }

    #[allow(dead_code)]
    pub fn index_format(&mut self, index_format: wgpu::IndexFormat) -> &mut Self {
        self.index_format = index_format;
        self
    }

    #[allow(dead_code)]
    pub fn vertex_buffer(&mut self) -> &mut Self {
        self.vertex_buffer_layouts.push(Vertex::desc());
        self
    }

    #[allow(dead_code)]
    pub fn vertex_buffer_desc(&mut self, vertex_buffer_layout: wgpu::VertexBufferLayout<'a>) -> &mut Self {
        self.vertex_buffer_layouts.push(vertex_buffer_layout);
        self
    }

    #[allow(dead_code)]
    pub fn sample_count(&mut self, sample_count: u32) -> &mut Self {
        self.multisample_count = sample_count;
        self
    }

    #[allow(dead_code)]
    pub fn sample_mask(&mut self, sample_mask: u64) -> &mut Self {
        self.multisample_mask = sample_mask;
        self
    }

    pub fn build(&self, device: &wgpu::Device) -> Result<wgpu::RenderPipeline> {
        let vertex_shader_module = match self.vertex_shader_module {
            Some(module) => module,
            None => bail!("No vertex shader supplied!"),
        };

        let fragment_state = self.fragment_shader_module.map(|module| wgpu::FragmentState {
            module,
            entry_point: self.fragment_entry_point,
            compilation_options: Default::default(),
            targets: &self.color_target_states,
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: self.label,
            layout: self.pipeline_layout.clone(),
            vertex: wgpu::VertexState {
                module: vertex_shader_module,
                entry_point: self.vertex_entry_point,
                compilation_options: Default::default(),
                buffers: &self.vertex_buffer_layouts,
            },
            fragment: fragment_state,
            primitive: wgpu::PrimitiveState {
                topology: self.primitive_topology,
                front_face: self.front_face,
                cull_mode: self.cull_mode,
                strip_index_format: None,
                polygon_mode: self.polygon_mode,
                ..Default::default()
            },
            depth_stencil: self.depth_stencil_state.clone(),
            multisample: wgpu::MultisampleState {
                count: self.multisample_count,
                mask: self.multisample_mask,
                alpha_to_coverage_enabled: self.alpha_to_coverage_enabled,
            },
            multiview_mask: self.multiview_mask,
            cache: None,
        });
        Ok(render_pipeline)
    }
}