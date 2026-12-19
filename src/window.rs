use xilem::style::Style;
use xilem::WindowOptions;

pub fn spawn_application_window() {
    app_main();
}

fn app_main() 
{ // ----------------------------------------------------
    let event_loop = xilem::EventLoop::with_user_event();
    let application_state = ();
    // --------------------------------------------------
    let app = xilem::Xilem::new_simple
    ( // ------------------------------------------------
        application_state, |_state: &mut ()|
        { xilem::view::flex_col(()).padding(0.0) }, WindowOptions::new("Druid Tool")
    ); // -----------------------------------------------

    app.run_in
    (event_loop)
        .expect("failed to create application window");
} // ----------------------------------------------------
