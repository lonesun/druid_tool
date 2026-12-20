use crate::window::AppState;

#[derive(Clone, Debug, Default)]
pub struct ComponentsState { pub count: u32 }

impl ComponentsState
{ // ------------------------------------------------------------------
    pub fn new(state: &AppState) -> Self
    { Self { count: state.count } }

    pub fn prose(&self) -> xilem::view::Prose
    { let count = self.count; xilem::view::prose(count.to_string()) }
} // ------------------------------------------------------------------
