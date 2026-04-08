pub mod element;
pub mod id;

use crate::interaction::handles;
use crate::math::{Color, Point, Size, Transform};
use element::{Element, Shape};
use id::ElementId;

pub struct Document {
    elements: Vec<Element>,
    next_index: u32,
    generation: u32,
}

impl Document {
    pub fn new() -> Self {
        Self {
            elements: Vec::new(),
            next_index: 0,
            generation: 0,
        }
    }

    pub fn add(
        &mut self,
        shape: Shape,
        position: Point,
        size: Size,
        fill: Color,
    ) -> ElementId {
        let id = ElementId {
            index: self.next_index,
            generation: self.generation,
        };
        self.next_index += 1;

        let handle_set = match &shape {
            Shape::Line => handles::line_handles(),
            _ => handles::default_handles(),
        };

        let element = Element {
            id,
            shape,
            transform: Transform::from_position(position.x, position.y),
            fill,
            stroke: None,
            size,
            hit_margin: 0.0,
            handles: handle_set,
        };
        self.elements.push(element);
        id
    }

    pub fn remove(&mut self, id: ElementId) -> Option<Element> {
        if let Some(pos) = self.elements.iter().position(|e| e.id == id) {
            self.generation += 1;
            Some(self.elements.remove(pos))
        } else {
            None
        }
    }

    pub fn get(&self, id: ElementId) -> Option<&Element> {
        self.elements.iter().find(|e| e.id == id)
    }

    pub fn get_mut(&mut self, id: ElementId) -> Option<&mut Element> {
        self.elements.iter_mut().find(|e| e.id == id)
    }

    /// Iterate elements back-to-front (render order).
    pub fn iter(&self) -> impl Iterator<Item = &Element> {
        self.elements.iter()
    }

    /// Hit test front-to-back, return first (topmost) hit.
    pub fn pick(&self, point: Point) -> Option<ElementId> {
        self.elements
            .iter()
            .rev()
            .find(|e| e.hit_test(point))
            .map(|e| e.id)
    }

    pub fn bring_to_front(&mut self, id: ElementId) {
        if let Some(pos) = self.elements.iter().position(|e| e.id == id) {
            let elem = self.elements.remove(pos);
            self.elements.push(elem);
        }
    }

    pub fn send_to_back(&mut self, id: ElementId) {
        if let Some(pos) = self.elements.iter().position(|e| e.id == id) {
            let elem = self.elements.remove(pos);
            self.elements.insert(0, elem);
        }
    }
}
