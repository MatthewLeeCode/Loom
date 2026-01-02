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
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) width: f64,
    pub(crate) height: f64,
}

impl BoundingBox {
    pub fn get_center(&self) -> Point {
        Point::new(self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    pub fn x(&self) -> f64 {
        self.x
    }

    pub fn y(&self) -> f64 {
        self.y
    }

    pub fn width(&self) -> f64 {
        self.width
    }

    pub fn height(&self) -> f64 {
        self.height
    }
}

pub trait Render {
    fn render(&self, scene: &mut Scene);
}

pub trait Element: Render + Bounds {
    fn get_properties(&self) -> &ElementProperties;
}

pub trait Bounds {
    fn get_bounds(&self) -> BoundingBox;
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
}

impl Bounds for Rectangle {
    fn get_bounds(&self) -> BoundingBox {
        let properties = self.get_properties();
        BoundingBox {
            x: properties.x,
            y: properties.y,
            width: properties.width,
            height: properties.height,
        }
    }
}

impl Render for Rectangle {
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
