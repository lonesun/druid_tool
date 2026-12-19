use xilem::style::Style;

pub fn spawn_application_window() {
    app_main();
}

fn app_main() 
{ // ----------------------------------------------------
    let event_loop = xilem::EventLoop::with_user_event();
    // --------------------------------------------------
    let app = xilem::Xilem::new
    ( // ------------------------------------------------
        (), |_state: &mut ()|
        { xilem::view::flex(()).padding(0.0) }
    ); // -----------------------------------------------

    app.run_windowed
    (event_loop, "Druid Tool".into())
        .expect("failed to create application window");
} // ----------------------------------------------------
