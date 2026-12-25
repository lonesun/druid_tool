/// Components module containing reusable UI components.
pub mod components;
/// Guide module containing introductory functions and explanations.
pub mod guide;
/// Window module for handling application window creation and management.
pub mod window;

pub trait ShellWidget<S>
{ // --------------------------------------------------------
    fn view(&self, state: &mut S) -> xilem::AnyWidgetView<S>;
} // --------------------------------------------------------

/// Main shell of this crate's window.
/// 
/// ---
/// This is handy because it allows other crates to easily spawn their own
/// application window. For the time being, the event loop is crammed inside,
/// which means other crates can't control the loop to render their own content,
/// but it still provides a simple entry point and a good anchoring point for
/// other apps to grow around it.
pub struct MainShell<S> { state: S, widgets: Vec<Box<dyn ShellWidget<S>>>, }
 impl<S: 'static> MainShell<S> {
    pub fn new() -> Self { Self { state: todo!(), widgets: vec![] } }
    pub fn main_shell() {
        guide::introduction();
        window::spawn_application_window();
    }
}
