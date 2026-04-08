use vello::kurbo;
use vello::peniko;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub(crate) fn to_kurbo(self) -> kurbo::Point {
        kurbo::Point::new(self.x, self.y)
    }

    pub(crate) fn from_kurbo(p: kurbo::Point) -> Self {
        Self { x: p.x, y: p.y }
    }

    /// Rotate this point around a center by the given angle (radians).
    pub fn rotated_around(self, center: Point, angle: f64) -> Self {
        let cos = angle.cos();
        let sin = angle.sin();
        let dx = self.x - center.x;
        let dy = self.y - center.y;
        Point::new(
            center.x + dx * cos - dy * sin,
            center.y + dx * sin + dy * cos,
        )
    }

    /// Inverse-rotate this point around a center (transform world coords to local).
    pub fn unrotated_around(self, center: Point, angle: f64) -> Self {
        self.rotated_around(center, -angle)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            origin: Point::new(x, y),
            size: Size::new(width, height),
        }
    }

    pub fn contains(&self, point: Point) -> bool {
        point.x >= self.origin.x
            && point.x < self.origin.x + self.size.width
            && point.y >= self.origin.y
            && point.y < self.origin.y + self.size.height
    }

    pub fn center(&self) -> Point {
        Point::new(
            self.origin.x + self.size.width / 2.0,
            self.origin.y + self.size.height / 2.0,
        )
    }

    pub(crate) fn to_kurbo(&self) -> kurbo::Rect {
        kurbo::Rect::new(
            self.origin.x,
            self.origin.y,
            self.origin.x + self.size.width,
            self.origin.y + self.size.height,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const WHITE: Self = Self::rgba(255, 255, 255, 255);
    pub const BLACK: Self = Self::rgba(0, 0, 0, 255);
    pub const CYAN: Self = Self::rgba(0, 255, 255, 255);

    pub(crate) fn to_vello(self) -> peniko::Color {
        peniko::Color::from_rgba8(self.r, self.g, self.b, self.a)
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::BLACK
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Skew {
    pub x: f64,
    pub y: f64,
}

impl Skew {
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Transform {
    pub position: Point,
    pub scale: Size,
    pub rotation: f64,
    pub skew: Skew,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Point::default(),
            scale: Size::new(1.0, 1.0),
            rotation: 0.0,
            skew: Skew::default(),
        }
    }
}

impl Transform {
    pub fn from_position(x: f64, y: f64) -> Self {
        Self {
            position: Point::new(x, y),
            ..Default::default()
        }
    }

    pub(crate) fn to_kurbo_affine(&self) -> kurbo::Affine {
        let t = kurbo::Affine::translate((self.position.x, self.position.y));
        let r = kurbo::Affine::rotate(self.rotation);
        let s = kurbo::Affine::scale_non_uniform(self.scale.width, self.scale.height);
        // Skew matrix: [1, tan(sy), tan(sx), 1, 0, 0]
        let sk = kurbo::Affine::new([
            1.0,
            self.skew.y.tan(),
            self.skew.x.tan(),
            1.0,
            0.0,
            0.0,
        ]);
        t * r * sk * s
    }
}
