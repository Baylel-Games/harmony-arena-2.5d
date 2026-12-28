//! Blend the projected attack mesh into Susuki's picture before the HUD.
//! Read the same depth as the model slices, leaving it intact for other effects.
use susuki::render::{Views, COLOUR, DEPTH};

/// Clip-space XYZ, spare, then premultiplied RGBA. Zero alpha allows pure emission.
pub(super) type Vertex = [f32; 8];

#[derive(Default)]
pub(super) struct Pass {
    pipeline: Option<wgpu::RenderPipeline>,
    buffer: Option<wgpu::Buffer>,
}

const SHADER: &str = r#"
struct Varyings {
    @builtin(position) pos: vec4<f32>,
    @location(0) colour: vec4<f32>,
}

@vertex
fn vs(@location(0) point: vec4<f32>, @location(1) colour: vec4<f32>) -> Varyings {
    return Varyings(vec4<f32>(point.xyz, 1.), colour);
}

@fragment
fn fs(in: Varyings) -> @location(0) vec4<f32> {
    return in.colour;
}
"#;

const LABEL: Option<&str> = Some("Boran attack mesh");

fn pipeline(device: &wgpu::Device) -> wgpu::RenderPipeline {
    let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: LABEL,
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: LABEL,
        layout: None,
        vertex: wgpu::VertexState {
            module: &shader,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[Some(wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: wgpu::VertexStepMode::Vertex,
                attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4],
            })],
        },
        primitive: wgpu::PrimitiveState::default(),
        depth_stencil: Some(wgpu::DepthStencilState {
            format: DEPTH,
            depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
            depth_write_enabled: Some(false),
            stencil: Default::default(),
            bias: Default::default(),
        }),
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format: COLOUR,
                blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    })
}

impl Pass {
    pub(super) fn draw(
        &mut self,
        vertices: &[Vertex],
        encoder: &mut wgpu::CommandEncoder,
        views: &Views<'_>,
    ) {
        if vertices.is_empty() {
            return;
        }
        debug_assert_eq!(vertices.len() % 3, 0);
        let pipeline = self.pipeline.get_or_insert_with(|| pipeline(views.device));
        let bytes = bytemuck::cast_slice(vertices);
        let size = bytes.len() as u64;
        let buffer = match &self.buffer {
            Some(buffer) if buffer.size() >= size => buffer,
            _ => self
                .buffer
                .insert(views.device.create_buffer(&wgpu::BufferDescriptor {
                    label: LABEL,
                    size: size.next_power_of_two(),
                    usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })),
        };
        views.queue.write_buffer(buffer, 0, bytes);
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: LABEL,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: views.picture,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: views.depth,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(pipeline);
        pass.set_vertex_buffer(0, buffer.slice(..size));
        pass.draw(0..vertices.len() as u32, 0..1);
    }
}
