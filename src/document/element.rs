use crate::document::id::ElementId;
use crate::interaction::handles::Handle;
use crate::math::{Color, Point, Rect, Size, Transform};

#[derive(Clone, Debug)]
pub enum Shape {
    Rectangle,
    Ellipse,
    Triangle,
    RoundedRectangle { radius: f64 },
    Line,
    Star { points: usize },
    Polygon { sides: usize },
}

#[derive(Clone, Debug)]
pub struct Element {
    pub(crate) id: ElementId,
    pub shape: Shape,
    pub transform: Transform,
    pub fill: Color,
    pub stroke: Option<(Color, f64)>,
    pub size: Size,
    /// Extra padding around bounds for hit testing (useful for thin shapes like lines).
    pub hit_margin: f64,
    /// The handles shown when this element is selected.
    pub handles: Vec<Handle>,
}

impl Element {
    pub fn id(&self) -> ElementId {
        self.id
    }

    /// Axis-aligned bounds, normalized so width/height are always positive.
    /// Use for hit testing and element picking.
    pub fn bounds(&self) -> Rect {
        let w = self.size.width * self.transform.scale.width;
        let h = self.size.height * self.transform.scale.height;
        let x = self.transform.position.x;
        let y = self.transform.position.y;
        Rect::new(
            if w < 0.0 { x + w } else { x },
            if h < 0.0 { y + h } else { y },
            w.abs(),
            h.abs(),
        )
    }

    /// Raw bounds with signed dimensions (negative when flipped).
    /// Use for handle positioning and interaction math — preserves flip direction.
    pub fn raw_bounds(&self) -> Rect {
        Rect::new(
            self.transform.position.x,
            self.transform.position.y,
            self.size.width * self.transform.scale.width,
            self.size.height * self.transform.scale.height,
        )
    }

    /// Center of the element (same for raw and normalized bounds).
    pub fn center(&self) -> Point {
        let rb = self.raw_bounds();
        Point::new(
            rb.origin.x + rb.size.width / 2.0,
            rb.origin.y + rb.size.height / 2.0,
        )
    }

    pub fn hit_test(&self, point: Point) -> bool {
        let bounds = self.bounds();
        let m = self.hit_margin;
        point.x >= bounds.origin.x - m
            && point.x < bounds.origin.x + bounds.size.width + m
            && point.y >= bounds.origin.y - m
            && point.y < bounds.origin.y + bounds.size.height + m
    }

    pub fn translate(&mut self, dx: f64, dy: f64) {
        self.transform.position.x += dx;
        self.transform.position.y += dy;
    }
}
