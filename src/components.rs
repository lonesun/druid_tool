#[derive(Clone, Debug, Default)]
pub struct ComponentsState { pub count: u32 }

impl ComponentsState
{ // ------------------------------------------------------------------
    pub fn new(count: u32) -> Self
    { Self { count } }

    pub fn prose(&self) -> xilem::view::Prose
    { xilem::view::prose(self.count.to_string()) }
} // ------------------------------------------------------------------
