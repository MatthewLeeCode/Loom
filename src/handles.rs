use vello::{
    Scene,
    kurbo::{Point, Rect, Stroke},
    peniko::Color,
};
use winit::window::CursorIcon;

use crate::element::{BoundingBox, Bounds, Element, Render};

// Offsets are realtive to the bounding box of the element this
// handle is attached to.
//        1
//        |
//        |
// -1 --- 0 --- 1
//        |
//        |
//       -1
// Offset is a percentage of the bounding box's width and height
struct HandleProperties {
    x_offset: f64,
    y_offset: f64,
    height: f64,
    width: f64,
    color: Color,
    cursor: CursorIcon,
    parent: Option<Box<dyn Element>>,
}

pub trait Handle: Bounds + Render {
    fn get_properties(&self) -> &HandleProperties;

    fn get_cursor(&self) -> &CursorIcon {
        &self.get_properties().cursor
    }

    fn get_parent(&self) -> Option<&Box<dyn Element>> {
        self.get_properties().parent.as_ref()
    }

    fn get_parent_bounds(&self) -> Option<BoundingBox> {
        self.get_parent().map(|parent| parent.get_bounds())
    }

    fn get_world_point(&self, bounding_box: &BoundingBox) -> Point {
        let properties = self.get_properties();
        let x = properties.x_offset;
        let y = properties.y_offset;
        let point = bounding_box.get_center();
        let bb_width = bounding_box.width() / 2.0;
        let bb_height = bounding_box.height() / 2.0;
        Point::new(point.x + x * bb_width, point.y - y * bb_height)
    }
}

macro_rules! define_handle {
    ($name:ident, $x_offset:expr, $y_offset:expr, $height:expr, $width:expr, $cursor:expr) => {
        pub struct $name {
            properties: HandleProperties,
        }

        impl Handle for $name {
            fn get_properties(&self) -> &HandleProperties {
                &self.properties
            }
        }

        impl Render for $name {
            fn render(&self, scene: &mut Scene) {
                let parent_bounds = &self.get_parent_bounds();
                if let Some(parent_bounds) = parent_bounds {
                    let point = self.get_world_point(&parent_bounds);
                    standard_square_handle_render(scene, &point, &self.properties.width);
                }
            }
        }

        impl Bounds for $name {
            fn get_bounds(&self) -> BoundingBox {
                let parent_bounds = &self.get_parent_bounds();
                if let Some(parent_bounds) = parent_bounds {
                    let point = self.get_world_point(&parent_bounds);
                    BoundingBox {
                        x: point.x - self.properties.width / 2.0,
                        y: point.y - self.properties.height / 2.0,
                        width: self.properties.width,
                        height: self.properties.height,
                    }
                } else {
                    let properties = &self.get_properties();
                    BoundingBox {
                        x: properties.x_offset,
                        y: properties.y_offset,
                        width: self.properties.width,
                        height: self.properties.height,
                    }
                }
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self {
                    properties: HandleProperties {
                        x_offset: $x_offset,
                        y_offset: $y_offset,
                        height: $height,
                        width: $width,
                        color: Color::WHITE,
                        cursor: $cursor,
                        parent: None,
                    },
                }
            }
        }
    };
}

// Implement Requirements for the Default Handles
fn standard_square_handle_render(scene: &mut Scene, point: &Point, size: &f64) {
    let rect = Rect::new(
        point.x - size / 2.0,
        point.y - size / 2.0,
        point.x + size / 2.0,
        point.y + size / 2.0,
    );
    let stroke = Stroke::new(2.0); // border width
    let cyan = Color::from_rgba8(0, 255, 255, 255);

    scene.stroke(&stroke, vello::kurbo::Affine::IDENTITY, cyan, None, &rect);
}

define_handle!(ScaleNE, 1.0, 1.0, 10.0, 10.0, CursorIcon::NeResize);
define_handle!(ScaleNW, -1.0, 1.0, 10.0, 10.0, CursorIcon::NwResize);
define_handle!(ScaleSE, 1.0, -1.0, 10.0, 10.0, CursorIcon::SeResize);
define_handle!(ScaleSW, -1.0, -1.0, 10.0, 10.0, CursorIcon::SwResize);

define_handle!(ScaleE, 1.0, 0.0, 10.0, 10.0, CursorIcon::EwResize);
define_handle!(ScaleW, -1.0, 0.0, 10.0, 10.0, CursorIcon::EwResize);

define_handle!(ScaleN, 0.0, 1.0, 10.0, 10.0, CursorIcon::NsResize);
define_handle!(ScaleS, 0.0, -1.0, 10.0, 10.0, CursorIcon::NsResize);

define_handle!(Rotate, 0.0, 1.5, 10.0, 10.0, CursorIcon::Grabbing);

pub fn create_default_handles() -> Vec<Box<dyn Handle>> {
    vec![
        Box::new(ScaleNE::default()),
        Box::new(ScaleNW::default()),
        Box::new(ScaleSE::default()),
        Box::new(ScaleSW::default()),
        Box::new(ScaleW::default()),
        Box::new(ScaleE::default()),
        Box::new(ScaleN::default()),
        Box::new(ScaleS::default()),
        Box::new(Rotate::default()),
    ]
}

pub fn draw_bounding_box(scene: &mut Scene, bounding_box: &BoundingBox) {
    let x = bounding_box.x();
    let y = bounding_box.y();
    let width = bounding_box.width();
    let height = bounding_box.height();
    let stroke = Stroke::new(2.0); // border width
    let cyan = Color::from_rgba8(0, 255, 255, 255);

    scene.stroke(
        &stroke,
        vello::kurbo::Affine::IDENTITY,
        cyan,
        None,
        &Rect::new(x, y, x + width, y + height),
    );
}
