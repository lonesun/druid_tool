use xilem::masonry::layout::AsUnit;
use xilem::style::Style;
use xilem::WindowOptions;
use crate::components::{BarGraphData, ComponentsState, bar_graph};

pub fn spawn_application_window() {
    app_main();
}

#[derive(Default)]
pub struct AppState {
    pub count: Option<u32>,
    pub graph: BarGraphData,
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

/// Sets the layout for the app window.
/// 
/// ---
/// ## Logic
/// `AppState` is the master controller for the app, while `ComponentsState`
/// simply displays what it holds; so the latter holds an `Option<u32>`, as well.
/// `layout()` is passed to `Xilem::new_simple` as an `FnMut` callback that
/// returns an `impl xilem::WidgetView<AppState>`. Whenever `AppState` changes,
/// Xilem calls `layout()` again and diffs the returned view tree to keep the
/// UI in sync.
/// 
/// ## Notes
/// This is a small function, but its signature touches some fairly advanced
/// Rust features, so it is worth tinkering with. For example, try deleting
/// `+ use<>` and see what happens; in Rust 2024, `impl Trait` return types
/// capture input lifetimes by default, so `+ use<>` tells the compiler the
/// returned view does not borrow `state`. The compiler and Clippy are your
/// friends, so don't be afraid to break things in a controlled manner.
fn layout(state: &mut AppState) -> impl xilem::WidgetView<AppState> + use<>
{ // ----------------------------------------------------------------------
    xilem::view::flex_col
    ((ComponentsState::new(state).prose(), bar_graph(&state.graph))).padding(100.0.px())
} // ----------------------------------------------------------------------

fn init() -> (xilem::EventLoopBuilder, AppState) {
    let event_loop = xilem::EventLoop::with_user_event();
    let application_state = AppState { graph: load_graph(), ..AppState::default() };
    (event_loop, application_state)
}

fn load_graph() -> BarGraphData
{ // ----------------------------------------------------------------------
    let from_arg = std::env::args().nth(1).and_then(|p| std::fs::read_to_string(p).ok());
    let from_env = std::env::var("TREASURER_GRAPH_JSON").ok();
    from_arg.or(from_env).and_then(|j| BarGraphData::from_json(&j).ok()).unwrap_or_else(BarGraphData::sample)
} // ----------------------------------------------------------------------
