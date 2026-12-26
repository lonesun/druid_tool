use serde::Deserialize;
use xilem::masonry::layout::AsUnit; use xilem::masonry::properties::types::CrossAxisAlignment;
use xilem::style::Style;
use xilem::{Color, WidgetView};
use crate::window::AppState;

const BAR_MAX_HEIGHT: f64 = 220.0;
const BAR_WIDTH: f64      = 64.0;
const BAR_COLOR: Color    = Color::from_rgb8(118, 98, 132);

#[derive(Clone, Debug, Default)]
pub struct ComponentsState { pub count: Option<u32> }

impl ComponentsState
{ // ------------------------------------------------------------------
    pub fn new(state: &AppState) -> Self
    { Self { count: state.count } }

    pub fn prose(&self) -> impl WidgetView<AppState> + use<>
    { let count = self.count; xilem::view::prose(count.map_or_else(String::new, |count| count.to_string())) }
} // ------------------------------------------------------------------

#[derive(Clone, Debug, Default, Deserialize)]
pub struct Bar { pub label: String, pub value: u32, pub ratio: f64 }

#[derive(Clone, Debug, Default, Deserialize)]
pub struct BarGraphData
{ // ------------------------------------------------------------------
    pub title: String, pub x_axis: String, pub y_axis: String,
    pub max_value: u32, pub total: u32, pub bars: Vec<Bar>,
} // ------------------------------------------------------------------

impl BarGraphData
{ // ------------------------------------------------------------------
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error>
    { serde_json::from_str(json) }

    pub fn sample() -> Self
    {
        let pairs = [("Vegetables", 12), ("Fruits", 5), ("Grains", 7), ("Protein", 9), ("Dairy", 4), ("Fats & Oils", 3), ("Sweets", 2)];
        let max_value = pairs.iter().map(|(_, v)| *v).max().unwrap_or(0);
        let total = pairs.iter().map(|(_, v)| *v).sum();
        let bars = pairs.into_iter().map(|(l, v)| Bar { label: l.into(), value: v, ratio: if max_value == 0 { 0.0 } else { f64::from(v) / f64::from(max_value) } }).collect();
        Self { title: "Weekly Nutrition".into(), x_axis: "Food Group".into(), y_axis: "Servings / Week".into(), max_value, total, bars }
    }
} // ------------------------------------------------------------------

pub fn bar_graph(graph: &BarGraphData) -> impl WidgetView<AppState> + use<>
{ // ------------------------------------------------------------------
    let header  = xilem::view::label(format!("{} — {} by {}", graph.title, graph.y_axis, graph.x_axis)).text_size(18.0);
    let columns = graph.bars.iter().map(bar_column).collect::<Vec<_>>();
    let plot    = xilem::view::flex_row(columns).cross_axis_alignment(CrossAxisAlignment::End).gap(16.px());
    let footer  = xilem::view::label(format!("Total: {}  |  Peak: {}", graph.total, graph.max_value)).text_size(12.0);
    xilem::view::flex_col((header, plot, footer)).gap(16.px())
} // ------------------------------------------------------------------

fn bar_column(bar: &Bar) -> impl WidgetView<AppState> + use<>
{ // ------------------------------------------------------------------
    let height = (bar.ratio.clamp(0.0, 1.0) * BAR_MAX_HEIGHT).max(4.0);
    let count  = xilem::view::label(bar.value.to_string()).text_size(12.0);
    let pillar = xilem::view::sized_box(xilem::view::label("")).width(BAR_WIDTH.px()).height(height.px()).background_color(BAR_COLOR).corner_radius(4.0.px());
    let name   = xilem::view::label(bar.label.clone()).text_size(11.0);
    xilem::view::flex_col((count, pillar, name)).gap(6.px())
} // ------------------------------------------------------------------
