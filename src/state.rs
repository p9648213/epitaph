use std::sync::Arc;

use crate::{buffer, config, error::AppError, pipeline, shader};

pub struct State {
    window: Arc<winit::window::Window>,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    device: wgpu::Device,
    queue: wgpu::Queue,
    basic_pipeline: wgpu::RenderPipeline,
    grass_buffer: wgpu::Buffer,
    grass_index_buffer: wgpu::Buffer,
    is_surface_configured: bool,
}

impl State {
    pub async fn new(window: Arc<winit::window::Window>) -> Result<Self, AppError> {
        let (device, queue, surface, surface_config) = config::config(window.clone()).await?;

        let basic_shader = shader::create_basic_shader(&device);

        let basic_pipeline =
            pipeline::create_basic_pipeline(&device, &basic_shader, &surface_config);

        let grass_buffer = buffer::create_grass_buffer(&device);

        let grass_index_buffer = buffer::create_grass_index_buffer(&device);

        Ok(Self {
            window,
            surface,
            surface_config,
            device,
            queue,
            basic_pipeline,
            grass_buffer,
            grass_index_buffer,
            is_surface_configured: false,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width > 0 && height > 0 {
            self.surface_config.width = width;
            self.surface_config.height = height;
            self.surface.configure(&self.device, &self.surface_config);
            self.is_surface_configured = true;
        }
    }

    pub fn handle_key(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        code: winit::keyboard::KeyCode,
        is_pressed: bool,
    ) {
        if let (winit::keyboard::KeyCode::Escape, true) = (code, is_pressed) {
            event_loop.exit();
        }
    }

    pub fn update(&mut self) {}

    pub fn render(&mut self) -> Result<(), AppError> {
        self.window.request_redraw();

        if !self.is_surface_configured {
            return Ok(());
        }

        let output = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Suboptimal(surface_texture) => surface_texture,
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.surface_config);
                return Ok(());
            }
            wgpu::CurrentSurfaceTexture::Lost => return Err(AppError::LostDevice),
        };

        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("encoder"),
            });

        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("render_pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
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
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
            multiview_mask: None,
        });

        render_pass.set_pipeline(&self.basic_pipeline);
        render_pass.set_vertex_buffer(0, self.grass_buffer.slice(..));
        render_pass.set_index_buffer(self.grass_index_buffer.slice(..), wgpu::IndexFormat::Uint16);
        render_pass.draw(0..3, 0..1);

        drop(render_pass);

        self.queue.submit(std::iter::once(encoder.finish()));
        self.queue.present(output);

        Ok(())
    }
}
