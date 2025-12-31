use vello::{
    Scene,
    kurbo::{Affine, Point, Rect},
    peniko::Color,
};

pub struct ElementProperties {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    rotation: f64,
    color: Color,
}

pub struct BoundingBox {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub trait Element {
    fn get_properties(&self) -> &ElementProperties;
    fn render(&self, scene: &mut Scene);

    fn get_bounds(&self) -> BoundingBox {
        let properties = self.get_properties();
        BoundingBox {
            x: properties.x,
            y: properties.y,
            width: properties.width,
            height: properties.height,
        }
    }

    fn hit_test(&self, point: Point) -> bool {
        let bounds = self.get_bounds();
        point.x >= bounds.x
            && point.x < bounds.x + bounds.width
            && point.y >= bounds.y
            && point.y < bounds.y + bounds.height
    }
}

pub struct Rectangle {
    properties: ElementProperties,
}

impl Rectangle {
    pub fn new(x: f64, y: f64, width: f64, height: f64, rotation: f64, color: Color) -> Self {
        Rectangle {
            properties: ElementProperties {
                x,
                y,
                width,
                height,
                rotation,
                color,
            },
        }
    }
}

impl Element for Rectangle {
    fn get_properties(&self) -> &ElementProperties {
        &self.properties
    }

    fn render(&self, scene: &mut Scene) {
        let properties = self.get_properties();
        let x0 = properties.x;
        let y0 = properties.y;
        let x1 = properties.x + properties.width;
        let y1 = properties.y + properties.height;

        let rect = Rect::new(x0, y0, x1, y1);
        scene.fill(
            vello::peniko::Fill::NonZero,
            Affine::IDENTITY,
            properties.color,
            None,
            &rect,
        );
    }
}
