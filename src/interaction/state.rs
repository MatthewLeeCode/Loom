use crate::interaction::handles::SkewAxis;
use crate::math::{Point, Size};

#[derive(Clone, Debug)]
pub enum Interaction {
    Idle,
    Translating {
        start: Point,
    },
    Scaling {
        /// Anchor position in unrotated bounds space (for ratio calculation).
        anchor_local: Point,
        /// The -1..1 handle anchor offset (for computing new anchor from new size).
        anchor_offset: Point,
        /// Anchor in world space at drag start (the point that must stay fixed).
        world_anchor: Point,
        /// Cursor in unrotated space at drag start (for ratio calculation).
        start: Point,
        scales_x: bool,
        scales_y: bool,
        original_scale: Size,
        /// Bounds center at drag start (for unrotating cursor consistently).
        original_center: Point,
        /// Rotation at drag start (for unrotating cursor and world anchor fixation).
        original_rotation: f64,
    },
    Rotating {
        center: Point,
        start_angle: f64,
    },
    Skewing {
        axis: SkewAxis,
        start: Point,
        original_skew: f64,
    },
    MovingPoint {
        index: usize,
        start: Point,
    },
}
