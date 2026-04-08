use winit::window::CursorIcon;

use crate::document::Document;
use crate::document::element::{Element, Shape};
use crate::document::id::ElementId;
use crate::interaction::handles::{Handle, HandleBehavior, HandleVisual, SkewAxis};
use crate::interaction::selection::Selection;
use crate::interaction::state::Interaction;
use crate::math::{Color, Point, Rect, Size, Skew};
use crate::render::painter::Painter;

// ---- Transform helpers ----

/// Transform a world-space point into element-local space (inverse of center-pivot R * SK).
fn world_to_local(pos: Point, center: Point, rotation: f64, skew: Skew) -> Point {
    let dx = pos.x - center.x;
    let dy = pos.y - center.y;
    // Inverse rotation
    let cos = rotation.cos();
    let sin = rotation.sin();
    let rx = dx * cos + dy * sin;
    let ry = -dx * sin + dy * cos;
    // Inverse skew
    let skx = skew.x.tan();
    let sky = skew.y.tan();
    let det = 1.0 - skx * sky;
    let (lx, ly) = if det.abs() > 1e-10 {
        ((rx - skx * ry) / det, (ry - sky * rx) / det)
    } else {
        (rx, ry)
    };
    Point::new(lx + center.x, ly + center.y)
}

/// Transform a local-space point to world-space (center-pivot R * SK).
fn local_to_world(pos: Point, center: Point, rotation: f64, skew: Skew) -> Point {
    let dx = pos.x - center.x;
    let dy = pos.y - center.y;
    // Skew
    let skx = skew.x.tan();
    let sky = skew.y.tan();
    let sx = dx + skx * dy;
    let sy = sky * dx + dy;
    // Rotate
    let cos = rotation.cos();
    let sin = rotation.sin();
    Point::new(
        center.x + cos * sx - sin * sy,
        center.y + sin * sx + cos * sy,
    )
}

/// Apply R * SK to a center-relative offset (no translation).
fn transform_offset(d: Point, rotation: f64, skew: Skew) -> Point {
    let skx = skew.x.tan();
    let sky = skew.y.tan();
    let sx = d.x + skx * d.y;
    let sy = sky * d.x + d.y;
    let cos = rotation.cos();
    let sin = rotation.sin();
    Point::new(cos * sx - sin * sy, sin * sx + cos * sy)
}

/// Compute the rotation handle's world position.
/// It sits 30px outward (perpendicular to rotation) from the R*SK-transformed top-center.
fn rotation_handle_world_pos(center: Point, half_h: f64, rotation: f64, skew: Skew) -> Point {
    const DISTANCE: f64 = 30.0;
    // Top-center in local space (uses signed half_h so flips correctly)
    let top_local = Point::new(center.x, center.y - half_h);
    // Where the top-center visually is (through R * SK)
    let top_world = local_to_world(top_local, center, rotation, skew);
    // Perpendicular direction: rotation-only "outward" from center through top
    let rot_top = top_local.rotated_around(center, rotation);
    let dx = rot_top.x - center.x;
    let dy = rot_top.y - center.y;
    let len = (dx * dx + dy * dy).sqrt();
    if len > 0.0 {
        Point::new(
            top_world.x + dx / len * DISTANCE,
            top_world.y + dy / len * DISTANCE,
        )
    } else {
        Point::new(top_world.x, top_world.y - DISTANCE)
    }
}

/// Compute the correct resize cursor icon for a scale handle after rotation.
fn scale_cursor_for_rotation(handle_offset: Point, rotation: f64) -> CursorIcon {
    // Handle drag direction in screen space (offset.y inverted from screen Y)
    let screen_angle = (-handle_offset.y).atan2(handle_offset.x) + rotation;
    // Normalize to [0, π) — cursors are bidirectional
    let normalized = screen_angle.rem_euclid(std::f64::consts::PI);
    // 4 sectors of π/4 each, offset by π/8 to center sectors on cardinal/diagonal
    let sector = ((normalized + std::f64::consts::FRAC_PI_8)
        / std::f64::consts::FRAC_PI_4) as usize
        % 4;
    match sector {
        0 => CursorIcon::EwResize,
        1 => CursorIcon::NwResize,
        2 => CursorIcon::NsResize,
        _ => CursorIcon::NeResize,
    }
}

const HANDLE_FILL: Color = Color::WHITE;
const HANDLE_STROKE: Color = Color::rgba(41, 98, 255, 255);
const SELECTION_STROKE: Color = Color::rgba(41, 98, 255, 255);
const ROTATION_LINE_COLOR: Color = Color::rgba(41, 98, 255, 255);

pub struct Canvas {
    pub(crate) document: Document,
    pub(crate) selection: Selection,
}

impl Canvas {
    pub fn new() -> Self {
        Self {
            document: Document::new(),
            selection: Selection::new(),
        }
    }

    // ---- Public API for element manipulation ----

    pub fn add_rectangle(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        color: Color,
    ) -> ElementId {
        self.document.add(
            Shape::Rectangle,
            Point::new(x, y),
            Size::new(width, height),
            color,
        )
    }

    pub fn add_ellipse(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        color: Color,
    ) -> ElementId {
        self.document.add(
            Shape::Ellipse,
            Point::new(x, y),
            Size::new(width, height),
            color,
        )
    }

    pub fn add_triangle(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        color: Color,
    ) -> ElementId {
        self.document.add(
            Shape::Triangle,
            Point::new(x, y),
            Size::new(width, height),
            color,
        )
    }

    pub fn add_rounded_rectangle(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        radius: f64,
        color: Color,
    ) -> ElementId {
        self.document.add(
            Shape::RoundedRectangle { radius },
            Point::new(x, y),
            Size::new(width, height),
            color,
        )
    }

    pub fn add_line(
        &mut self,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        color: Color,
        width: f64,
    ) -> ElementId {
        let id = self.document.add(
            Shape::Line,
            Point::new(x1, y1),
            Size::new(x2 - x1, y2 - y1),
            color,
        );
        if let Some(elem) = self.document.get_mut(id) {
            elem.stroke = Some((color, width));
            elem.hit_margin = 8.0;
        }
        id
    }

    pub fn add_star(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        points: usize,
        color: Color,
    ) -> ElementId {
        self.document.add(
            Shape::Star { points },
            Point::new(x, y),
            Size::new(width, height),
            color,
        )
    }

    pub fn add_polygon(
        &mut self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        sides: usize,
        color: Color,
    ) -> ElementId {
        self.document.add(
            Shape::Polygon { sides },
            Point::new(x, y),
            Size::new(width, height),
            color,
        )
    }

    pub fn element(&self, id: ElementId) -> Option<&Element> {
        self.document.get(id)
    }

    pub fn element_mut(&mut self, id: ElementId) -> Option<&mut Element> {
        self.document.get_mut(id)
    }

    // ---- Input handling (called by app.rs) ----

    pub fn on_pointer_down(&mut self, pos: Point) {
        // Check if clicking a handle on the selected element
        if let Some(sel_id) = self.selection.element {
            if let Some(elem) = self.document.get(sel_id) {
                let raw = elem.raw_bounds();
                let rotation = elem.transform.rotation;
                let skew = elem.transform.skew;
                let center = elem.center();
                let half_w = raw.size.width / 2.0;
                let half_h = raw.size.height / 2.0;
                // Cursor in local space (inverse R * SK)
                let local_pos = world_to_local(pos, center, rotation, skew);
                // For rotation handle: hit-test at its special world position
                let rot_handle_world = rotation_handle_world_pos(
                    center, half_h, rotation, skew,
                );

                for handle in &elem.handles {
                    let hit = if matches!(handle.behavior, HandleBehavior::Rotate) {
                        // Rotation handle: test against its world position directly
                        let hw = handle.size.width / 2.0 + Handle::HIT_PADDING;
                        (pos.x - rot_handle_world.x).abs() <= hw
                            && (pos.y - rot_handle_world.y).abs() <= hw
                    } else {
                        handle.hit_test(local_pos, &raw)
                    };
                    if hit {
                        match &handle.behavior {
                            HandleBehavior::Rotate => {
                                let start_angle =
                                    (pos.y - center.y).atan2(pos.x - center.x);
                                self.selection.interaction = Interaction::Rotating {
                                    center,
                                    start_angle,
                                };
                            }
                            HandleBehavior::Scale {
                                anchor_offset,
                                scales_x,
                                scales_y,
                            } => {
                                let anchor_local = Point::new(
                                    center.x + anchor_offset.x * half_w,
                                    center.y - anchor_offset.y * half_h,
                                );
                                let world_anchor =
                                    local_to_world(anchor_local, center, rotation, skew);
                                self.selection.interaction = Interaction::Scaling {
                                    anchor_local,
                                    anchor_offset: *anchor_offset,
                                    world_anchor,
                                    start: local_pos,
                                    scales_x: *scales_x,
                                    scales_y: *scales_y,
                                    original_scale: elem.transform.scale,
                                    original_center: center,
                                    original_rotation: rotation,
                                };
                            }
                            HandleBehavior::Skew { axis } => {
                                let original_skew = match axis {
                                    SkewAxis::X => elem.transform.skew.x,
                                    SkewAxis::Y => elem.transform.skew.y,
                                };
                                self.selection.interaction = Interaction::Skewing {
                                    axis: *axis,
                                    start: pos,
                                    original_skew,
                                };
                            }
                            HandleBehavior::MovePoint(index) => {
                                self.selection.interaction = Interaction::MovingPoint {
                                    index: *index,
                                    start: pos,
                                };
                            }
                        }
                        return;
                    }
                }

                // Check for edge-line skew initiation (use normalized bounds for edge detection)
                if let Some(edge) = crate::interaction::handles::edge_hit_test(local_pos, &elem.bounds()) {
                    let original_skew = match edge.skew_axis() {
                        SkewAxis::X => elem.transform.skew.x,
                        SkewAxis::Y => elem.transform.skew.y,
                    };
                    self.selection.interaction = Interaction::Skewing {
                        axis: edge.skew_axis(),
                        start: pos,
                        original_skew,
                    };
                    return;
                }
            }
        }

        // Hit test elements (topmost first)
        if let Some(id) = self.document.pick(pos) {
            self.selection.select(id);
            self.selection.interaction = Interaction::Translating { start: pos };
        } else {
            self.selection.deselect();
        }
    }

    pub fn on_pointer_move(&mut self, pos: Point, prev_pos: Option<Point>) {
        let Some(sel_id) = self.selection.element else {
            return;
        };

        match &self.selection.interaction {
            Interaction::Translating { .. } => {
                if let Some(prev) = prev_pos {
                    let dx = pos.x - prev.x;
                    let dy = pos.y - prev.y;
                    if let Some(elem) = self.document.get_mut(sel_id) {
                        elem.translate(dx, dy);
                    }
                }
            }
            Interaction::Scaling {
                anchor_local,
                anchor_offset,
                world_anchor,
                start,
                scales_x,
                scales_y,
                original_scale,
                original_center,
                original_rotation,
            } => {
                let anchor_local = *anchor_local;
                let anchor_off = *anchor_offset;
                let world_anchor = *world_anchor;
                let start = *start;
                let sx = *scales_x;
                let sy = *scales_y;
                let orig_scale = *original_scale;
                let orig_center = *original_center;
                let orig_rotation = *original_rotation;

                if let Some(elem) = self.document.get_mut(sel_id) {
                    // Transform cursor to local space (inverse R * SK)
                    let local_pos = world_to_local(
                        pos,
                        orig_center,
                        orig_rotation,
                        elem.transform.skew,
                    );

                    // Signed distances allow flipping when cursor crosses anchor
                    let mut new_scale = orig_scale;
                    if sx && elem.size.width > 0.0 {
                        let start_dist = start.x - anchor_local.x;
                        let cur_dist = local_pos.x - anchor_local.x;
                        if start_dist.abs() > 1.0 {
                            new_scale.width = orig_scale.width * (cur_dist / start_dist);
                        }
                    }
                    if sy && elem.size.height > 0.0 {
                        let start_dist = start.y - anchor_local.y;
                        let cur_dist = local_pos.y - anchor_local.y;
                        if start_dist.abs() > 1.0 {
                            new_scale.height = orig_scale.height * (cur_dist / start_dist);
                        }
                    }
                    elem.transform.scale = new_scale;

                    // Use raw (non-normalized) half-sizes so flipped scale works
                    let raw_half_w = elem.size.width * new_scale.width / 2.0;
                    let raw_half_h = elem.size.height * new_scale.height / 2.0;
                    let local_d = Point::new(
                        anchor_off.x * raw_half_w,
                        -anchor_off.y * raw_half_h,
                    );
                    let world_d = transform_offset(
                        local_d,
                        orig_rotation,
                        elem.transform.skew,
                    );
                    let new_center = Point::new(
                        world_anchor.x - world_d.x,
                        world_anchor.y - world_d.y,
                    );
                    elem.transform.position.x = new_center.x - raw_half_w;
                    elem.transform.position.y = new_center.y - raw_half_h;
                }
            }
            Interaction::Rotating {
                center,
                start_angle,
            } => {
                let center = *center;
                let start_angle = *start_angle;
                let current_angle = (pos.y - center.y).atan2(pos.x - center.x);
                let delta = current_angle - start_angle;

                if let Some(elem) = self.document.get_mut(sel_id) {
                    elem.transform.rotation += delta;
                }
                self.selection.interaction = Interaction::Rotating {
                    center,
                    start_angle: current_angle,
                };
            }
            Interaction::Skewing {
                axis,
                start,
                original_skew,
            } => {
                let axis = *axis;
                let start = *start;
                let original_skew = *original_skew;

                if let Some(elem) = self.document.get_mut(sel_id) {
                    let bounds = elem.bounds();
                    match axis {
                        SkewAxis::X => {
                            let dx = pos.x - start.x;
                            let skew_delta = dx / bounds.size.height.max(1.0);
                            elem.transform.skew.x = original_skew + skew_delta;
                        }
                        SkewAxis::Y => {
                            let dy = pos.y - start.y;
                            let skew_delta = dy / bounds.size.width.max(1.0);
                            elem.transform.skew.y = original_skew + skew_delta;
                        }
                    }
                }
            }
            Interaction::MovingPoint {
                index,
                ..
            } => {
                let index = *index;
                if let Some(prev) = prev_pos {
                    let dx = pos.x - prev.x;
                    let dy = pos.y - prev.y;
                    if let Some(elem) = self.document.get_mut(sel_id) {
                        match index {
                            0 => {
                                // Move start point: shift position, shrink size to keep end fixed
                                elem.transform.position.x += dx;
                                elem.transform.position.y += dy;
                                elem.size.width -= dx;
                                elem.size.height -= dy;
                            }
                            1 => {
                                // Move end point: adjust size
                                elem.size.width += dx;
                                elem.size.height += dy;
                            }
                            _ => {}
                        }
                    }
                }
            }
            Interaction::Idle => {}
        }
    }

    pub fn on_pointer_up(&mut self, _pos: Point) {
        self.selection.interaction = Interaction::Idle;
    }

    /// Determine what cursor icon to show based on current state and position.
    pub fn cursor_icon(&self, pos: Point) -> CursorIcon {
        match &self.selection.interaction {
            Interaction::Translating { .. } => return CursorIcon::Move,
            Interaction::Scaling { .. } => return CursorIcon::Crosshair,
            Interaction::Rotating { .. } => return CursorIcon::Grabbing,
            Interaction::Skewing { .. } => return CursorIcon::Crosshair,
            Interaction::MovingPoint { .. } => return CursorIcon::Crosshair,
            Interaction::Idle => {}
        }

        if let Some(sel_id) = self.selection.element {
            if let Some(elem) = self.document.get(sel_id) {
                let raw = elem.raw_bounds();
                let rotation = elem.transform.rotation;
                let skew = elem.transform.skew;
                let center = elem.center();
                let half_h = raw.size.height / 2.0;
                let local_pos = world_to_local(pos, center, rotation, skew);
                let rot_handle_world = rotation_handle_world_pos(
                    center, half_h, rotation, skew,
                );
                for handle in &elem.handles {
                    let hit = if matches!(handle.behavior, HandleBehavior::Rotate) {
                        let hw = handle.size.width / 2.0 + Handle::HIT_PADDING;
                        (pos.x - rot_handle_world.x).abs() <= hw
                            && (pos.y - rot_handle_world.y).abs() <= hw
                    } else {
                        handle.hit_test(local_pos, &raw)
                    };
                    if hit {
                        return match &handle.behavior {
                            HandleBehavior::Scale { .. } => {
                                scale_cursor_for_rotation(handle.offset, rotation)
                            }
                            _ => handle.cursor,
                        };
                    }
                }
                if let Some(edge) = crate::interaction::handles::edge_hit_test(local_pos, &elem.bounds()) {
                    return edge.cursor();
                }
                if elem.hit_test(pos) {
                    return CursorIcon::Move;
                }
            }
        }

        if self.document.pick(pos).is_some() {
            return CursorIcon::Pointer;
        }

        CursorIcon::Default
    }

    // ---- Rendering ----

    pub(crate) fn paint(&self, painter: &mut Painter) {
        let sel_id = self.selection.element;

        // Paint all elements (skip selected — it renders on top)
        for elem in self.document.iter() {
            if Some(elem.id()) != sel_id {
                paint_element(elem, painter);
            }
        }

        // Paint selected element above everything, then its chrome
        if let Some(id) = sel_id {
            if let Some(elem) = self.document.get(id) {
                paint_element(elem, painter);
                paint_selection(painter, elem);
            }
        }
    }
}

// ---- Element painting ----

fn paint_element(elem: &Element, painter: &mut Painter) {
    let bounds = elem.bounds();
    let has_transform = elem.transform.rotation != 0.0
        || elem.transform.skew.x != 0.0
        || elem.transform.skew.y != 0.0;

    if has_transform {
        let center = bounds.center();
        let mut t = crate::math::Transform::default();
        t.position = center;
        t.rotation = elem.transform.rotation;
        t.skew = elem.transform.skew;
        painter.set_transform(t);

        let offset_bounds = Rect::new(
            -bounds.size.width / 2.0,
            -bounds.size.height / 2.0,
            bounds.size.width,
            bounds.size.height,
        );
        paint_shape(&elem.shape, &offset_bounds, elem, painter);
        painter.reset_transform();
    } else {
        paint_shape(&elem.shape, &bounds, elem, painter);
    }
}

fn paint_shape(shape: &Shape, bounds: &Rect, elem: &Element, painter: &mut Painter) {
    match shape {
        Shape::Rectangle => painter.fill_rect(*bounds, elem.fill),
        Shape::Ellipse => {
            let center = bounds.center();
            painter.fill_ellipse(
                center,
                bounds.size.width / 2.0,
                bounds.size.height / 2.0,
                elem.fill,
            );
        }
        Shape::Triangle => {
            let mut path = vello::kurbo::BezPath::new();
            path.move_to((
                bounds.origin.x + bounds.size.width / 2.0,
                bounds.origin.y,
            ));
            path.line_to((
                bounds.origin.x + bounds.size.width,
                bounds.origin.y + bounds.size.height,
            ));
            path.line_to((bounds.origin.x, bounds.origin.y + bounds.size.height));
            path.close_path();
            painter.fill_path(&path, elem.fill);
        }
        Shape::RoundedRectangle { radius } => {
            painter.fill_rounded_rect(*bounds, *radius, elem.fill);
        }
        Shape::Line => {
            let from = Point::new(bounds.origin.x, bounds.origin.y);
            let to = Point::new(
                bounds.origin.x + bounds.size.width,
                bounds.origin.y + bounds.size.height,
            );
            let width = elem.stroke.map(|(_, w)| w).unwrap_or(2.0);
            let color = elem.stroke.map(|(c, _)| c).unwrap_or(elem.fill);
            painter.stroke_line(from, to, color, width);
        }
        Shape::Star { points } => {
            let path = star_path(bounds, *points);
            painter.fill_path(&path, elem.fill);
        }
        Shape::Polygon { sides } => {
            let path = polygon_path(bounds, *sides);
            painter.fill_path(&path, elem.fill);
        }
    }
}

// ---- Selection chrome painting ----

fn paint_selection(painter: &mut Painter, elem: &Element) {
    let raw = elem.raw_bounds();
    let rotation = elem.transform.rotation;
    let skew = elem.transform.skew;
    let center = elem.center();
    let half_h = raw.size.height / 2.0;
    let has_transform =
        rotation != 0.0 || skew.x != 0.0 || skew.y != 0.0;

    // Use normalized bounds for the bounding box rect (positive dimensions)
    let bounds = elem.bounds();

    // --- Phase 1: Draw bounding box with R * SK (parallelogram hugs the shape) ---
    if has_transform {
        let cos = rotation.cos();
        let sin = rotation.sin();
        let skx = skew.x.tan();
        let sky = skew.y.tan();
        let m00 = cos - sin * sky;
        let m01 = cos * skx - sin;
        let m10 = sin + cos * sky;
        let m11 = sin * skx + cos;
        let tx = center.x - m00 * center.x - m01 * center.y;
        let ty = center.y - m10 * center.x - m11 * center.y;
        painter.set_raw_affine([m00, m10, m01, m11, tx, ty]);
    }

    painter.stroke_rect(bounds, SELECTION_STROKE, 1.0);

    // --- Phase 2: Draw handles at world positions (undistorted) ---
    painter.reset_transform();

    // Rotation line + handle: perpendicular from skewed top-center
    let rot_world = rotation_handle_world_pos(center, half_h, rotation, skew);
    let top_local = Point::new(center.x, center.y - half_h);
    let top_world = local_to_world(top_local, center, rotation, skew);
    painter.stroke_line(top_world, rot_world, ROTATION_LINE_COLOR, 1.0);

    for handle in &elem.handles {
        let world_pos = if matches!(handle.behavior, HandleBehavior::Rotate) {
            rot_world
        } else {
            let local_pos = handle.world_position(&raw);
            if has_transform {
                local_to_world(local_pos, center, rotation, skew)
            } else {
                local_pos
            }
        };

        match handle.visual {
            HandleVisual::Square => {
                // Rotate square handles with the element
                if rotation != 0.0 {
                    let cos = rotation.cos();
                    let sin = rotation.sin();
                    let p = world_pos;
                    let tx = p.x - cos * p.x + sin * p.y;
                    let ty = p.y - sin * p.x - cos * p.y;
                    painter.set_raw_affine([cos, sin, -sin, cos, tx, ty]);
                }
                let hr = Rect::new(
                    world_pos.x - handle.size.width / 2.0,
                    world_pos.y - handle.size.height / 2.0,
                    handle.size.width,
                    handle.size.height,
                );
                painter.fill_rect(hr, HANDLE_FILL);
                painter.stroke_rect(hr, HANDLE_STROKE, 1.5);
                painter.reset_transform();
            }
            HandleVisual::Circle => {
                let radius = handle.size.width / 2.0;
                painter.fill_circle(world_pos, radius, HANDLE_FILL);
                painter.stroke_circle(world_pos, radius, HANDLE_STROKE, 1.5);
            }
            HandleVisual::Diamond => {
                // Rotate diamond handles with the element
                if rotation != 0.0 {
                    let cos = rotation.cos();
                    let sin = rotation.sin();
                    let p = world_pos;
                    let tx = p.x - cos * p.x + sin * p.y;
                    let ty = p.y - sin * p.x - cos * p.y;
                    painter.set_raw_affine([cos, sin, -sin, cos, tx, ty]);
                }
                let half = handle.size.width / 2.0;
                let mut path = vello::kurbo::BezPath::new();
                path.move_to((world_pos.x, world_pos.y - half));
                path.line_to((world_pos.x + half, world_pos.y));
                path.line_to((world_pos.x, world_pos.y + half));
                path.line_to((world_pos.x - half, world_pos.y));
                path.close_path();
                painter.fill_path(&path, HANDLE_FILL);
                painter.stroke_path(&path, HANDLE_STROKE, 1.5);
                painter.reset_transform();
            }
        }
    }
}

// ---- Path helpers ----

fn polygon_path(bounds: &Rect, sides: usize) -> vello::kurbo::BezPath {
    let cx = bounds.origin.x + bounds.size.width / 2.0;
    let cy = bounds.origin.y + bounds.size.height / 2.0;
    let rx = bounds.size.width / 2.0;
    let ry = bounds.size.height / 2.0;
    let sides = sides.max(3);

    let mut path = vello::kurbo::BezPath::new();
    for i in 0..sides {
        let angle = std::f64::consts::TAU * (i as f64) / (sides as f64)
            - std::f64::consts::FRAC_PI_2;
        let x = cx + rx * angle.cos();
        let y = cy + ry * angle.sin();
        if i == 0 {
            path.move_to((x, y));
        } else {
            path.line_to((x, y));
        }
    }
    path.close_path();
    path
}

fn star_path(bounds: &Rect, points: usize) -> vello::kurbo::BezPath {
    let cx = bounds.origin.x + bounds.size.width / 2.0;
    let cy = bounds.origin.y + bounds.size.height / 2.0;
    let outer_rx = bounds.size.width / 2.0;
    let outer_ry = bounds.size.height / 2.0;
    let inner_rx = outer_rx * 0.4;
    let inner_ry = outer_ry * 0.4;
    let points = points.max(3);
    let total = points * 2;

    let mut path = vello::kurbo::BezPath::new();
    for i in 0..total {
        let angle = std::f64::consts::TAU * (i as f64) / (total as f64)
            - std::f64::consts::FRAC_PI_2;
        let (rx, ry) = if i % 2 == 0 {
            (outer_rx, outer_ry)
        } else {
            (inner_rx, inner_ry)
        };
        let x = cx + rx * angle.cos();
        let y = cy + ry * angle.sin();
        if i == 0 {
            path.move_to((x, y));
        } else {
            path.line_to((x, y));
        }
    }
    path.close_path();
    path
}
