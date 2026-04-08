use winit::window::CursorIcon;

use crate::math::{Point, Rect, Size};

/// What happens when this handle is dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HandleBehavior {
    /// Scale the element. Anchor offset is the opposite point that stays fixed.
    Scale {
        anchor_offset: Point,
        scales_x: bool,
        scales_y: bool,
    },
    /// Rotate the element around its center.
    Rotate,
    /// Skew the element along an axis.
    Skew { axis: SkewAxis },
    /// Move a control point by index (e.g. line endpoints).
    MovePoint(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SkewAxis {
    X,
    Y,
}

/// How the handle looks when rendered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleVisual {
    Square,
    Circle,
    Diamond,
}

#[derive(Clone, Debug)]
pub struct Handle {
    pub behavior: HandleBehavior,
    /// Position offset relative to bounds center (-1..1).
    pub offset: Point,
    pub size: Size,
    pub cursor: CursorIcon,
    pub visual: HandleVisual,
    /// If set, the handle is placed this many pixels beyond the edge
    /// position (along the offset direction from center), instead of
    /// scaling proportionally with bounds.
    pub fixed_distance_from_edge: Option<f64>,
}

impl Handle {
    /// Compute world-space position given the element's bounds.
    pub fn world_position(&self, bounds: &Rect) -> Point {
        let center = bounds.center();
        let half_w = bounds.size.width / 2.0;
        let half_h = bounds.size.height / 2.0;

        if let Some(px) = self.fixed_distance_from_edge {
            // Place at the edge first, then extend px pixels outward
            let edge = Point::new(
                center.x + self.offset.x * half_w,
                center.y - self.offset.y * half_h,
            );
            // Direction: only extend along axes where offset is non-zero
            // (signum(0.0) returns 1.0 in Rust, so we must check explicitly)
            let dir_x = if self.offset.x != 0.0 { self.offset.x.signum() } else { 0.0 };
            let dir_y = if self.offset.y != 0.0 { -self.offset.y.signum() } else { 0.0 };
            Point::new(edge.x + dir_x * px, edge.y + dir_y * px)
        } else {
            Point::new(
                center.x + self.offset.x * half_w,
                center.y - self.offset.y * half_h,
            )
        }
    }

    /// Hit padding beyond the visual size (pixels per side).
    pub const HIT_PADDING: f64 = 4.0;

    pub fn hit_test(&self, cursor: Point, bounds: &Rect) -> bool {
        let pos = self.world_position(bounds);
        let half_w = self.size.width / 2.0 + Self::HIT_PADDING;
        let half_h = self.size.height / 2.0 + Self::HIT_PADDING;
        cursor.x >= pos.x - half_w
            && cursor.x <= pos.x + half_w
            && cursor.y >= pos.y - half_h
            && cursor.y <= pos.y + half_h
    }

    /// Bounding rect for rendering.
    pub fn visual_rect(&self, bounds: &Rect) -> Rect {
        let pos = self.world_position(bounds);
        Rect::new(
            pos.x - self.size.width / 2.0,
            pos.y - self.size.height / 2.0,
            self.size.width,
            self.size.height,
        )
    }
}

// ---- Handle set builders ----

fn scale(
    offset: Point,
    anchor_offset: Point,
    scales_x: bool,
    scales_y: bool,
    cursor: CursorIcon,
) -> Handle {
    Handle {
        behavior: HandleBehavior::Scale {
            anchor_offset,
            scales_x,
            scales_y,
        },
        offset,
        size: Size::new(10.0, 10.0),
        cursor,
        visual: HandleVisual::Square,
        fixed_distance_from_edge: None,
    }
}

/// The standard handle set for shapes: 8 scale + 1 rotate.
pub fn default_handles() -> Vec<Handle> {
    vec![
        // Corner scale handles
        scale(Point::new(1.0, 1.0), Point::new(-1.0, -1.0), true, true, CursorIcon::NeResize),
        scale(Point::new(-1.0, 1.0), Point::new(1.0, -1.0), true, true, CursorIcon::NwResize),
        scale(Point::new(1.0, -1.0), Point::new(-1.0, 1.0), true, true, CursorIcon::SeResize),
        scale(Point::new(-1.0, -1.0), Point::new(1.0, 1.0), true, true, CursorIcon::SwResize),
        // Edge scale handles
        scale(Point::new(1.0, 0.0), Point::new(-1.0, 0.0), true, false, CursorIcon::EwResize),
        scale(Point::new(-1.0, 0.0), Point::new(1.0, 0.0), true, false, CursorIcon::EwResize),
        scale(Point::new(0.0, 1.0), Point::new(0.0, -1.0), false, true, CursorIcon::NsResize),
        scale(Point::new(0.0, -1.0), Point::new(0.0, 1.0), false, true, CursorIcon::NsResize),
        // Rotate handle — fixed 30px above top edge
        Handle {
            behavior: HandleBehavior::Rotate,
            offset: Point::new(0.0, 1.0),
            size: Size::new(10.0, 10.0),
            cursor: CursorIcon::Grab,
            visual: HandleVisual::Circle,
            fixed_distance_from_edge: Some(30.0),
        },
    ]
}

/// Handle set for lines: two endpoint handles.
pub fn line_handles() -> Vec<Handle> {
    vec![
        Handle {
            behavior: HandleBehavior::MovePoint(0),
            offset: Point::new(-1.0, 0.0),
            size: Size::new(10.0, 10.0),
            cursor: CursorIcon::Crosshair,
            visual: HandleVisual::Circle,
            fixed_distance_from_edge: None,
        },
        Handle {
            behavior: HandleBehavior::MovePoint(1),
            offset: Point::new(1.0, 0.0),
            size: Size::new(10.0, 10.0),
            cursor: CursorIcon::Crosshair,
            visual: HandleVisual::Circle,
            fixed_distance_from_edge: None,
        },
    ]
}

// ---- Edge-line skew detection ----

/// Which edge of the bounding box, for skew interaction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundingBoxEdge {
    Top,
    Bottom,
    Left,
    Right,
}

impl BoundingBoxEdge {
    pub fn skew_axis(&self) -> SkewAxis {
        match self {
            BoundingBoxEdge::Top | BoundingBoxEdge::Bottom => SkewAxis::X,
            BoundingBoxEdge::Left | BoundingBoxEdge::Right => SkewAxis::Y,
        }
    }

    pub fn cursor(&self) -> CursorIcon {
        match self {
            BoundingBoxEdge::Top | BoundingBoxEdge::Bottom => CursorIcon::EwResize,
            BoundingBoxEdge::Left | BoundingBoxEdge::Right => CursorIcon::NsResize,
        }
    }
}

const EDGE_HIT_TOLERANCE: f64 = 3.0;
const HANDLE_EXCLUSION_ZONE: f64 = 12.0;

/// Test if a point (in local/unrotated space) is near a bounding box edge,
/// excluding zones near scale handles. Returns the edge if hit.
pub fn edge_hit_test(cursor: Point, bounds: &Rect) -> Option<BoundingBoxEdge> {
    let left = bounds.origin.x;
    let right = bounds.origin.x + bounds.size.width;
    let top = bounds.origin.y;
    let bottom = bounds.origin.y + bounds.size.height;

    let in_x_inner = cursor.x > left + HANDLE_EXCLUSION_ZONE
        && cursor.x < right - HANDLE_EXCLUSION_ZONE;
    let in_y_inner = cursor.y > top + HANDLE_EXCLUSION_ZONE
        && cursor.y < bottom - HANDLE_EXCLUSION_ZONE;

    // Top edge
    if in_x_inner && (cursor.y - top).abs() < EDGE_HIT_TOLERANCE {
        return Some(BoundingBoxEdge::Top);
    }
    // Bottom edge
    if in_x_inner && (cursor.y - bottom).abs() < EDGE_HIT_TOLERANCE {
        return Some(BoundingBoxEdge::Bottom);
    }
    // Left edge
    if in_y_inner && (cursor.x - left).abs() < EDGE_HIT_TOLERANCE {
        return Some(BoundingBoxEdge::Left);
    }
    // Right edge
    if in_y_inner && (cursor.x - right).abs() < EDGE_HIT_TOLERANCE {
        return Some(BoundingBoxEdge::Right);
    }

    None
}
