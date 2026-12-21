use crate::window::AppState;

#[derive(Clone, Debug, Default)]
pub struct ComponentsState { pub count: Option<u32> }

impl ComponentsState
{ // ------------------------------------------------------------------
    pub fn new(state: &AppState) -> Self
    { Self { count: Some(state.count) } }

    pub fn prose(&self) -> xilem::view::Prose
    { let count = self.count; xilem::view::prose(count.unwrap_or(0).to_string()) }
} // ------------------------------------------------------------------
