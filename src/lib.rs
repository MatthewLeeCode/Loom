pub mod math;
pub mod canvas;
pub mod document;

mod render;
mod interaction;
mod app;

pub use canvas::Canvas;
pub use math::{Color, Point, Size, Rect};
pub use document::id::ElementId;

/// Create a canvas, configure it, then call this to run the application.
pub fn run(canvas: Canvas) {
    app::run(canvas);
}
