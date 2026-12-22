/// Components module containing reusable UI components.
pub mod components;
/// Guide module containing introductory functions and explanations.
pub mod guide;
/// Window module for handling application window creation and management.
pub mod window;

pub fn main_shell() {
    guide::introduction();
    window::spawn_application_window();
}
