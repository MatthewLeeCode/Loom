use vello::peniko::Color;

mod app;
mod element;
mod handles;

fn main() {
    let mut world = app::start();

    // Create a few rectangles
    let rect1 = element::Rectangle::new(
        10.0,
        10.0,
        100.0,
        100.0,
        0.0,
        Color::from_rgba8(0, 255, 128, 255),
    ); // Mint Green

    let rect2 = element::Rectangle::new(
        150.0,
        150.0,
        150.0,
        150.0,
        0.0,
        Color::from_rgba8(255, 0, 0, 255),
    ); // Red

    // Add the rectangles to the world
    world.add(rect1);
    world.add(rect2);

    app::run(&mut world);
}
