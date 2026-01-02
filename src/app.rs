use std::sync::Arc;

use vello::{
    Renderer, RendererOptions, Scene,
    kurbo::{Affine, Circle, Point},
    peniko::Color,
    util::{RenderContext, RenderSurface},
    wgpu,
};

use winit::window::CursorIcon;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

use crate::{
    element::Element,
    handles::{Handle, create_default_handles},
};

enum InteractionState {
    None,
    Translate,
    Rotate,
    Scale(Point),
}

enum SelectionState {
    None,
    Selected(Box<dyn Element>, InteractionState),
}

pub struct World {
    // Cursor position
    cursor_position: Option<Point>,
    // RenderContext manages the wgpu Instance, Adapter, and Device selection.
    context: RenderContext,
    // We keep one Renderer per GPU device (usually just one).
    renderers: Vec<Option<Renderer>>,
    // RenderSurface contains the window swapchain and the intermediate RGBA texture.
    surface: Option<RenderSurface<'static>>,
    // Arc is required because wgpu needs a thread-safe handle to the window.
    window: Option<Arc<Window>>,
    // Elements to render
    elements: Vec<Box<dyn Element>>,
    // Handles to render
    handles: Vec<Box<dyn Handle>>,
    // Interaction state
    selection: SelectionState,
}

impl World {
    pub fn add<T: Element + 'static>(&mut self, element: T) {
        self.elements.push(Box::new(element));
    }
}

impl ApplicationHandler for World {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let attr = Window::default_attributes().with_title("Woven");
        let window = Arc::new(event_loop.create_window(attr).unwrap());

        let size = window.inner_size();

        // create_surface is a helper that sets up the wgpu Surface AND
        // a 'target_view' (the RGBA texture Vello writes to).
        let surface_future = self.context.create_surface(
            window.clone(),
            size.width,
            size.height,
            vello::wgpu::PresentMode::AutoNoVsync,
        );

        // Block on the future for simplicity in this example.
        let surface = pollster::block_on(surface_future).expect("Error creating surface");

        // Ensure our renderers list is big enough to hold a renderer for each device.
        self.renderers
            .resize_with(self.context.devices.len(), || None);
        self.surface = Some(surface);
        self.window = Some(window);
    }

    fn window_event(
        &mut self,
        event_loop: &winit::event_loop::ActiveEventLoop,
        _id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                // Update the stored position
                let cursor_position = Some(position);
                match cursor_position {
                    Some(physical_position) => {
                        let point = Point::new(physical_position.x, physical_position.y);
                        self.cursor_position = Some(point);
                    }
                    None => println!("Nothing"),
                }
                println!("Mouse moved to: {:?}", position);
            }
            WindowEvent::Resized(size) => {
                if let Some(surface) = &mut self.surface {
                    // Reconfigures the surface and the intermediate textures for the new size.
                    self.context
                        .resize_surface(surface, size.width, size.height);
                }
            }

            WindowEvent::RedrawRequested => {
                let (Some(surface), Some(window)) = (&mut self.surface, &mut self.window) else {
                    return;
                };
                let mut cursor_changed = false;
                let device_handle = &self.context.devices[surface.dev_id];

                // 1. Initialize the Vello renderer for this specific GPU device if not already done.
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

                // 2. Get the next available frame (texture) from the OS window swapchain.
                let surface_texture = surface
                    .surface
                    .get_current_texture()
                    .expect("Failed to get surface texture");

                // 3. Create a view of that window texture. Note: This is usually in BGRA format on Windows.
                let window_view = surface_texture
                    .texture
                    .create_view(&vello::wgpu::TextureViewDescriptor::default());

                // 4. Build the Scene (Vector commands).
                let mut scene = Scene::new();
                // let rect = Rect::new(100.0, 100.0, 300.0, 300.0);
                // scene.fill(
                //     vello::peniko::Fill::NonZero,
                //     Affine::IDENTITY,
                //     Color::from_rgb8(0, 255, 128), // Mint Green
                //     None,
                //     &rect,
                // );
                //

                // Renders all elements in world
                for element in &self.elements {
                    element.render(&mut scene);

                    // Check if the element was 'hit'
                    // Is left mouse click pressed?

                    if let Some(cursor_position) = self.cursor_position {
                        // Mouse click check
                        let hit = element.hit_test(cursor_position);
                        if hit {}
                    }
                }

                // Render a small point where the cursor is
                if let Some(cursor_position) = self.cursor_position {
                    let circle = Circle::new(cursor_position, 5.0);
                    scene.fill(
                        vello::peniko::Fill::NonZero,
                        Affine::IDENTITY,
                        Color::from_rgb8(0, 0, 255), // blue
                        None,
                        &circle,
                    );
                }

                // 5. Render to Vello's internal RGBA texture (surface.target_view).
                // Vello requires an RGBA storage texture for its compute shaders.
                let width = surface.config.width;
                let height = surface.config.height;
                let render_params = vello::RenderParams {
                    base_color: Color::BLACK,
                    width,
                    height,
                    antialiasing_method: vello::AaConfig::Area,
                };

                renderer
                    .render_to_texture(
                        &device_handle.device,
                        &device_handle.queue,
                        &scene,
                        &surface.target_view,
                        &render_params,
                    )
                    .expect("Failed to render");

                // 6. Use the Blitter to copy the RGBA 'target_view' to the BGRA 'window_view'.
                // This step handles the format conversion that would otherwise cause a panic.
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

                // 7. Submit the blit command and present the frame to the screen.
                device_handle.queue.submit([encoder.finish()]);
                surface_texture.present();

                if !cursor_changed {
                    window.set_cursor(CursorIcon::Default);
                }

                // Keep the loop going.
                window.request_redraw();
            }

            _ => {}
        }
    }
}

pub fn start() -> World {
    let world = World {
        cursor_position: None,
        context: RenderContext::new(),
        renderers: vec![],
        surface: None,
        window: None,
        elements: vec![],
        handles: create_default_handles(),
    };
    world
}

pub fn run(world: &mut World) {
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(world).expect("Failed to run app");
}
