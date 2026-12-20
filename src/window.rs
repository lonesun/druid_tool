use xilem::style::Style;
use xilem::WindowOptions;
use crate::components::ComponentsState;

pub fn spawn_application_window() {
    app_main();
}

#[derive(Default)]
struct AppState {
    count: u32,
}

fn app_main() 
{ // ----------------------------------------------------
    let event_loop = xilem::EventLoop::with_user_event();
    let application_state = AppState::default();
    // --------------------------------------------------
    let app = xilem::Xilem::new_simple
    ( // ------------------------------------------------
        application_state, |state: &mut AppState|
        { xilem::view::flex_col(ComponentsState::new(state.count).prose()).padding(100.100) }, WindowOptions::new("Druid Tool")
    ); // -----------------------------------------------

    app.run_in
    (event_loop)
        .expect("failed to create application window");
} // ----------------------------------------------------
