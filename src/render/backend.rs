use std::sync::Arc;

use vello::{
    Renderer, RendererOptions, Scene,
    util::{RenderContext, RenderSurface},
    wgpu,
};
use winit::window::Window;

use crate::math::Color;

/// Encapsulates all Vello + wgpu rendering plumbing.
/// Nothing from this struct is exposed in the public API.
pub(crate) struct VelloBackend {
    context: RenderContext,
    renderers: Vec<Option<Renderer>>,
    surface: Option<RenderSurface<'static>>,
}

impl VelloBackend {
    pub fn new() -> Self {
        Self {
            context: RenderContext::new(),
            renderers: vec![],
            surface: None,
        }
    }

    pub fn create_surface(&mut self, window: Arc<Window>, width: u32, height: u32) {
        let surface_future = self.context.create_surface(
            window,
            width,
            height,
            wgpu::PresentMode::AutoNoVsync,
        );
        let surface = pollster::block_on(surface_future).expect("Failed to create surface");

        self.renderers
            .resize_with(self.context.devices.len(), || None);
        self.surface = Some(surface);
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if let Some(surface) = &mut self.surface {
            self.context.resize_surface(surface, width, height);
        }
    }

    pub fn render_frame(&mut self, scene: &Scene, base_color: Color) {
        let surface = self.surface.as_mut().expect("Surface not initialized");
        let device_handle = &self.context.devices[surface.dev_id];

        // Lazy-init renderer for this device
        let renderer = self.renderers[surface.dev_id].get_or_insert_with(|| {
            Renderer::new(
                &device_handle.device,
                RendererOptions {
                    use_cpu: false,
                    antialiasing_support: vello::AaSupport::all(),
                    num_init_threads: None,
                    pipeline_cache: None,
                },
            )
            .unwrap()
        });

        // Get next swapchain texture
        let surface_texture = surface
            .surface
            .get_current_texture()
            .expect("Failed to get surface texture");

        let window_view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Render scene to Vello's internal RGBA texture
        let render_params = vello::RenderParams {
            base_color: base_color.to_vello(),
            width: surface.config.width,
            height: surface.config.height,
            antialiasing_method: vello::AaConfig::Area,
        };

        renderer
            .render_to_texture(
                &device_handle.device,
                &device_handle.queue,
                scene,
                &surface.target_view,
                &render_params,
            )
            .expect("Failed to render");

        // Blit RGBA target to BGRA window texture
        let mut encoder =
            device_handle
                .device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                    label: Some("Blit Encoder"),
                });

        surface.blitter.copy(
            &device_handle.device,
            &mut encoder,
            &surface.target_view,
            &window_view,
        );

        device_handle.queue.submit([encoder.finish()]);
        surface_texture.present();
    }
}
