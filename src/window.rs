use xilem::style::Style;
use xilem::WindowOptions;
use crate::components::ComponentsState;

pub fn spawn_application_window() {
    app_main();
}

#[derive(Default)]
pub struct AppState {
    pub count: Option<u32>,
}

fn app_main() 
{ // ----------------------------------------------------
    let (event_loop, application_state) = init();
    
    // --------------------------------------------------
    let app = xilem::Xilem::new_simple
    ( // ------------------------------------------------
        application_state, layout, WindowOptions::new("Druid Tool")

    ); // -----------------------------------------------

    app.run_in
    (event_loop)
        .expect("failed to create application window");
} // ----------------------------------------------------

fn layout(state: &mut AppState) -> impl xilem::WidgetView<AppState> + use<>
{ // ----------------------------------------------------------------------
    xilem::view::flex_col
    (ComponentsState::new(state).prose()).padding(100.0)
} // ----------------------------------------------------------------------

fn init() -> (xilem::EventLoopBuilder, AppState) {
    let event_loop = xilem::EventLoop::with_user_event();
    let application_state = AppState::default();
    (event_loop, application_state)
}
