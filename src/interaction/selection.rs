use crate::document::id::ElementId;
use crate::interaction::state::Interaction;

#[derive(Clone, Debug)]
pub struct Selection {
    pub element: Option<ElementId>,
    pub interaction: Interaction,
}

impl Selection {
    pub fn new() -> Self {
        Self {
            element: None,
            interaction: Interaction::Idle,
        }
    }

    pub fn select(&mut self, id: ElementId) {
        self.element = Some(id);
        self.interaction = Interaction::Idle;
    }

    pub fn deselect(&mut self) {
        self.element = None;
        self.interaction = Interaction::Idle;
    }

    pub fn is_interacting(&self) -> bool {
        !matches!(self.interaction, Interaction::Idle)
    }
}
