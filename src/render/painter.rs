use vello::{Scene, kurbo::Affine, peniko::Fill};

use crate::math::{Color, Point, Rect, Transform};

/// Renderer-agnostic drawing API. Wraps vello::Scene internally
/// so no Vello types appear in public signatures.
pub struct Painter<'a> {
    pub(crate) scene: &'a mut Scene,
    transform: Affine,
}

impl<'a> Painter<'a> {
    pub fn new(scene: &'a mut Scene) -> Self {
        Self {
            scene,
            transform: Affine::IDENTITY,
        }
    }

    /// Set the current transform. All subsequent draw calls use this.
    pub fn set_transform(&mut self, transform: Transform) {
        self.transform = transform.to_kurbo_affine();
    }

    /// Set a raw affine transform (for selection chrome rotation etc.).
    pub fn set_raw_affine(&mut self, coeffs: [f64; 6]) {
        self.transform = Affine::new(coeffs);
    }

    /// Reset transform to identity.
    pub fn reset_transform(&mut self) {
        self.transform = Affine::IDENTITY;
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color) {
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            color.to_vello(),
            None,
            &rect.to_kurbo(),
        );
    }

    pub fn stroke_rect(&mut self, rect: Rect, color: Color, width: f64) {
        let stroke = vello::kurbo::Stroke::new(width);
        self.scene.stroke(
            &stroke,
            self.transform,
            color.to_vello(),
            None,
            &rect.to_kurbo(),
        );
    }

    pub fn fill_circle(&mut self, center: Point, radius: f64, color: Color) {
        let circle = vello::kurbo::Circle::new(center.to_kurbo(), radius);
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            color.to_vello(),
            None,
            &circle,
        );
    }

    pub fn stroke_circle(&mut self, center: Point, radius: f64, color: Color, width: f64) {
        let circle = vello::kurbo::Circle::new(center.to_kurbo(), radius);
        let stroke = vello::kurbo::Stroke::new(width);
        self.scene.stroke(
            &stroke,
            self.transform,
            color.to_vello(),
            None,
            &circle,
        );
    }

    pub fn stroke_line(&mut self, from: Point, to: Point, color: Color, width: f64) {
        let line = vello::kurbo::Line::new(from.to_kurbo(), to.to_kurbo());
        let stroke = vello::kurbo::Stroke::new(width);
        self.scene.stroke(
            &stroke,
            self.transform,
            color.to_vello(),
            None,
            &line,
        );
    }

    pub fn fill_ellipse(&mut self, center: Point, radius_x: f64, radius_y: f64, color: Color) {
        let ellipse = vello::kurbo::Ellipse::new(center.to_kurbo(), (radius_x, radius_y), 0.0);
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            color.to_vello(),
            None,
            &ellipse,
        );
    }

    pub fn fill_rounded_rect(&mut self, rect: Rect, radius: f64, color: Color) {
        let rrect = vello::kurbo::RoundedRect::from_rect(rect.to_kurbo(), radius);
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            color.to_vello(),
            None,
            &rrect,
        );
    }

    pub fn fill_path(&mut self, path: &vello::kurbo::BezPath, color: Color) {
        self.scene.fill(
            Fill::NonZero,
            self.transform,
            color.to_vello(),
            None,
            path,
        );
    }

    pub fn stroke_path(&mut self, path: &vello::kurbo::BezPath, color: Color, width: f64) {
        let stroke = vello::kurbo::Stroke::new(width);
        self.scene.stroke(
            &stroke,
            self.transform,
            color.to_vello(),
            None,
            path,
        );
    }
}
