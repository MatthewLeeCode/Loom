use woven::{Canvas, Color};

fn main() {
    let mut canvas = Canvas::new();

    // Row 1
    canvas.add_rectangle(30.0, 30.0, 120.0, 100.0, Color::rgba(0, 255, 128, 255));
    canvas.add_ellipse(180.0, 30.0, 120.0, 100.0, Color::rgba(255, 100, 50, 255));
    canvas.add_triangle(330.0, 30.0, 120.0, 100.0, Color::rgba(50, 130, 255, 255));

    // Row 2
    canvas.add_rounded_rectangle(30.0, 160.0, 120.0, 100.0, 16.0, Color::rgba(180, 50, 220, 255));
    canvas.add_star(180.0, 160.0, 120.0, 120.0, 5, Color::rgba(255, 200, 0, 255));
    canvas.add_polygon(330.0, 160.0, 120.0, 120.0, 6, Color::rgba(0, 200, 180, 255));

    // A line across the bottom
    canvas.add_line(30.0, 320.0, 450.0, 320.0, Color::rgba(100, 100, 100, 255), 3.0);

    woven::run(canvas);
}
