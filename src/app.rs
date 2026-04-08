use std::sync::Arc;

use vello::Scene;
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

use crate::canvas::Canvas;
use crate::math::{Color, Point};
use crate::render::backend::VelloBackend;
use crate::render::painter::Painter;

pub(crate) struct App {
    canvas: Canvas,
    backend: VelloBackend,
    window: Option<Arc<Window>>,
    cursor_position: Option<Point>,
}

impl App {
    pub fn new(canvas: Canvas) -> Self {
        Self {
            canvas,
            backend: VelloBackend::new(),
            window: None,
            cursor_position: None,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &winit::event_loop::ActiveEventLoop) {
        let attr = Window::default_attributes().with_title("Woven");
        let window = Arc::new(event_loop.create_window(attr).unwrap());
        let size = window.inner_size();

        self.backend
            .create_surface(window.clone(), size.width, size.height);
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
                let new_pos = Point::new(position.x, position.y);
                let old_pos = self.cursor_position;
                self.cursor_position = Some(new_pos);

                self.canvas.on_pointer_move(new_pos, old_pos);

                if let Some(window) = &self.window {
                    window.set_cursor(self.canvas.cursor_icon(new_pos));
                }
            }

            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(pos) = self.cursor_position {
                    self.canvas.on_pointer_down(pos);
                }
            }

            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                if let Some(pos) = self.cursor_position {
                    self.canvas.on_pointer_up(pos);
                }
            }

            WindowEvent::Resized(size) => {
                self.backend.resize(size.width, size.height);
            }

            WindowEvent::RedrawRequested => {
                let mut scene = Scene::new();
                let mut painter = Painter::new(&mut scene);
                self.canvas.paint(&mut painter);

                self.backend.render_frame(&scene, Color::WHITE);

                if let Some(window) = &self.window {
                    window.request_redraw();
                }
            }

            _ => {}
        }
    }
}

pub fn run(canvas: Canvas) {
    let mut app = App::new(canvas);
    let event_loop = EventLoop::new().expect("Failed to create event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    event_loop.run_app(&mut app).expect("Failed to run app");
}
