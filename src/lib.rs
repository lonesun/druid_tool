/// Components module containing reusable UI components.
pub mod components;
/// Guide module containing introductory functions and explanations.
pub mod guide;
/// Window module for handling application window creation and management.
pub mod window;

pub trait ShellWidget<S>
{ // --------------------------------------------------------
    fn view(&self, state: &mut S) -> Box<xilem::AnyWidgetView<S>>;
} // --------------------------------------------------------

/// Main shell of this crate's window.
/// 
/// ---
/// ## Generics
/// `S` is the state type for the shell, which holds the app state and acts as
/// the central state for the external program being run within this crate's
/// `xilem` window.
/// 
/// ### Example usage
/// ```rust
/// use druid_tool::MainShell; // <- import the main shell struct
///
/// pub struct CanvasState {} // <- define a struct for the app/widget state
/// 
/// pub struct Canvas {
///     _root: druid_tool::MainShell<CanvasState>, // <- MainShell<S> accepts the struct as its generic
/// }```
/// 
/// This is handy because it allows other crates to easily spawn their own
/// application window. For the time being, the event loop is crammed inside,
/// which means other crates can't control the loop to render their own content,
/// but it still provides a simple entry point and a good anchoring point for
/// other apps to grow around it.
pub struct MainShell<S> { state: S, widgets: Vec<Box<dyn ShellWidget<S>>> }
 impl<S: 'static> MainShell<S> {
    pub fn new(state: S) -> Self { Self { state, widgets: Vec::new() } }
    pub fn main_shell() {
        guide::introduction();
        window::spawn_application_window();
    }

    /// Register a widget/component with the app shell.
    pub fn widget
    (&mut self, w: impl ShellWidget<S> + 'static)
        { self.widgets.push(Box::new(w)); }

    /// Hand ownership of state + widgets to Xilem and start the event loop.
    pub fn run
    (self, title: &str)
    { // --------------------------------------------------------------------
        let widgets = self.widgets;
        let app = xilem::Xilem::new_simple(
            self.state,
            move |state: &mut S| {
                let views: Vec<Box<_>> = widgets.iter().map(|w| Box::new(w.view(state))).collect();
                xilem::view::flex_col(views)
            },
            xilem::WindowOptions::new(title),
        );
        let event_loop = xilem::EventLoop::with_user_event();
        app.run_in(event_loop).expect("failed to create application window");
    } // --------------------------------------------------------------------
}
