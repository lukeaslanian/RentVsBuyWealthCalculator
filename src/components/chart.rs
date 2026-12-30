//! Draws charts with ECharts, the JavaScript library that `charming` describes charts for.
//! Everything ECharts calls back into (axis labels, tooltips) is Rust.

use crate::utils::CurrencyFormatter;
use charming::{
    component::{Axis, Legend},
    element::{
        AxisLabel, AxisLine, AxisPointer, AxisPointerType, AxisTick, AxisType, LineStyle,
        NameLocation, SplitLine, TextStyle, Tooltip, Trigger,
    },
    Chart,
};
use dioxus::prelude::*;
use js_sys::{Array, Function, Object, Promise, Reflect};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

const ECHARTS_URL: &str = "https://cdn.jsdelivr.net/npm/echarts@5.4.3/dist/echarts.min.js";

/// Chart colors for one theme. These match the variables in assets/input.css, which a canvas
/// can't read. Buying is always blue and renting always orange; the two stay distinguishable
/// with the common forms of color blindness.
pub struct ChartColors {
    pub text: &'static str,
    pub grid: &'static str,
    pub tooltip: &'static str,
    pub buy: &'static str,
    pub rent: &'static str,
    /// The buyer's investments, shown next to their home equity
    pub invest: &'static str,
}

const DARK: ChartColors = ChartColors {
    text: "#c1c0c0",
    grid: "#4a474b",
    tooltip: "#383539",
    buy: "#2fa8c4",
    rent: "#e97b41",
    invest: "#bd9623",
};

const LIGHT: ChartColors = ChartColors {
    text: "#55564f",
    grid: "#d9d8cf",
    tooltip: "#ffffff",
    buy: "#0e86a8",
    rent: "#c9591a",
    invest: "#a87b00",
};

impl ChartColors {
    pub fn new(dark_mode: bool) -> &'static Self {
        if dark_mode {
            &DARK
        } else {
            &LIGHT
        }
    }

    pub fn tooltip(&self, pointer: AxisPointerType) -> Tooltip {
        Tooltip::new()
            .trigger(Trigger::Axis)
            .background_color(self.tooltip)
            .border_color(self.grid)
            .axis_pointer(AxisPointer::new().type_(pointer))
    }

    pub fn legend(&self) -> Legend {
        Legend::new()
            .left(0)
            .top(0)
            .item_width(14)
            .item_height(10)
            .text_style(TextStyle::new().color(self.text).font_size(13))
    }

    pub fn axis_label(&self) -> AxisLabel {
        AxisLabel::new().color(self.text).font_size(13)
    }

    pub fn x_axis(&self, name: &str, labels: Vec<String>) -> Axis {
        Axis::new()
            .type_(AxisType::Category)
            .data(labels)
            .name(name)
            .name_location(NameLocation::Middle)
            .name_gap(28)
            .name_text_style(TextStyle::new().color(self.text).font_size(13))
            .axis_label(self.axis_label())
            .axis_tick(AxisTick::new().show(false))
            .axis_line(AxisLine::new().show(true))
    }

    pub fn y_axis(&self) -> Axis {
        Axis::new()
            .type_(AxisType::Value)
            .split_number(4)
            .axis_label(self.axis_label())
            .split_line(SplitLine::new().line_style(LineStyle::new().color(self.grid)))
    }
}

/// What a chart's numbers mean, which decides how they are written out
#[derive(Clone, Copy, PartialEq)]
pub enum ChartKind {
    /// Dollars by year
    Yearly,
    /// Dollars by year, where the series add up to a total
    YearlyTotal,
    /// Numbers of simulations by dollar amount
    Simulations,
}

/// Draws the chart that `build` makes from `data`, and draws it again when `data` changes.
/// Returns the element that holds the chart.
pub fn use_chart<D: Clone + PartialEq + 'static>(
    id: &str,
    title: &str,
    height: u32,
    kind: ChartKind,
    data: D,
    build: fn(&D) -> Chart,
) -> Element {
    // Dropped with the component, which frees the chart
    let mut drawn = use_signal(|| None::<DrawnChart>);
    let mut failed = use_signal(|| false);

    let element_id = id.to_string();
    use_effect(use_reactive((&data,), move |(data,)| {
        let element_id = element_id.clone();
        spawn(async move {
            let library = load_echarts().await;
            load_font().await;
            // Free the old chart before drawing in the same element
            drawn.set(None);
            let result = library
                .and_then(|echarts| DrawnChart::new(&echarts, &element_id, &build(&data), kind));
            if *failed.peek() != result.is_err() {
                failed.set(result.is_err());
            }
            drawn.set(result.ok());
        });
    }));

    rsx! {
        if failed() {
            p { class: "text-sm text-danger", "This chart couldn't be loaded. Check your connection, then switch tabs to try again." }
        }
        div {
            id: "{id}",
            class: if !failed() { "chart" },
            role: "img",
            aria_label: "{title}",
            style: "height: {height}px",
            onresize: move |event| {
                if let (Some(chart), Ok(size)) = (&*drawn.peek(), event.get_content_box_size()) {
                    chart.fit_width(size.width);
                }
            },
        }
    }
}

/// The ECharts library, which is as big a download as the app itself. `App` asks for it once
/// the form is up, so the form doesn't have to wait for it.
pub async fn load_echarts() -> Result<JsValue, JsValue> {
    const SCRIPT_ID: &str = "chart-library";

    let window = web_sys::window().ok_or("no window")?;
    let library = get(&window, "echarts")?;
    if library.is_object() {
        return Ok(library);
    }

    // Wait for the script if it's already on its way
    let document = window.document().ok_or("no document")?;
    let script = match document.get_element_by_id(SCRIPT_ID) {
        Some(script) => script,
        None => {
            let script = document.create_element("script")?;
            script.set_id(SCRIPT_ID);
            script.set_attribute("src", ECHARTS_URL)?;
            document.head().ok_or("no head")?.append_child(&script)?;
            script
        }
    };
    let finished = Promise::new(&mut |done, _| {
        for event in ["load", "error"] {
            // Adding a listener can't fail
            let _ = script.add_event_listener_with_callback(event, &done);
        }
    });
    JsFuture::from(finished).await?;

    let library = get(&window, "echarts")?;
    if !library.is_object() {
        // Without the failed script on the page, the next chart tries again
        script.remove();
        return Err("ECharts didn't load".into());
    }
    Ok(library)
}

/// Waits for the page's font, since a chart keeps the font it was drawn with
async fn load_font() {
    if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        // Without the font, charts use the same one as the rest of the page: the device's own
        let _ = JsFuture::from(document.fonts().load("1em Figtree")).await;
    }
}

/// A chart on the page. Dropping it frees the chart and its callbacks, so opening the
/// results again and again doesn't use more and more memory.
struct DrawnChart {
    chart: JsValue,
    // ECharts calls these for as long as the chart exists
    _axis_label: Closure<dyn Fn(f64) -> String>,
    _tooltip: Closure<dyn Fn(Array) -> String>,
}

impl DrawnChart {
    fn new(
        echarts: &JsValue,
        element_id: &str,
        chart: &Chart,
        kind: ChartKind,
    ) -> Result<Self, JsValue> {
        let element = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(element_id))
            .ok_or("no element for the chart")?;

        let axis_label = Closure::<dyn Fn(f64) -> String>::new(axis_dollars);
        let tooltip = Closure::<dyn Fn(Array) -> String>::new(move |points: Array| {
            let points: Vec<TooltipPoint> = points.iter().map(TooltipPoint::from).collect();
            tooltip_html(kind, &points)
        });

        // charming can't put functions in a chart, so add them to the finished options
        let options = serde_wasm_bindgen::to_value(chart)?;
        let tooltip_options = get(&options, "tooltip")?;
        set(&tooltip_options, "formatter", tooltip.as_ref())?;
        set(&tooltip_options, "confine", &JsValue::TRUE)?;
        if kind != ChartKind::Simulations {
            let y_axis = get(&get(&options, "yAxis")?, "0")?;
            set(
                &get(&y_axis, "axisLabel")?,
                "formatter",
                axis_label.as_ref(),
            )?;
        }
        let font = Object::new();
        set(
            &font,
            "fontFamily",
            &"Figtree, system-ui, sans-serif".into(),
        )?;
        set(&options, "textStyle", &font)?;

        let drawn = Self {
            chart: call(echarts, "init", &element)?,
            _axis_label: axis_label,
            _tooltip: tooltip,
        };
        call(&drawn.chart, "setOption", &options)?;
        Ok(drawn)
    }

    /// Redraws the chart if its element is no longer as wide as the chart
    fn fit_width(&self, width: f64) {
        let drawn_width = call(&self.chart, "getWidth", &JsValue::UNDEFINED)
            .ok()
            .and_then(|width| width.as_f64());
        if drawn_width.is_some_and(|drawn_width| (drawn_width - width).abs() >= 1.0) {
            // Without a size, ECharts measures the element itself. If this fails, the chart
            // only keeps its old width.
            let _ = call(&self.chart, "resize", &JsValue::UNDEFINED);
        }
    }
}

impl Drop for DrawnChart {
    fn drop(&mut self) {
        // Nothing left to do if this fails: the chart is gone from the page either way
        let _ = call(&self.chart, "dispose", &JsValue::UNDEFINED);
    }
}

fn get(object: &JsValue, name: &str) -> Result<JsValue, JsValue> {
    Reflect::get(object, &name.into())
}

fn set(object: &JsValue, name: &str, value: &JsValue) -> Result<(), JsValue> {
    Reflect::set(object, &name.into(), value).map(|_| ())
}

/// Calls `object.name(argument)`
fn call(object: &JsValue, name: &str, argument: &JsValue) -> Result<JsValue, JsValue> {
    get(object, name)?
        .dyn_into::<Function>()?
        .call1(object, argument)
}

/// A dollar amount for a chart axis, e.g. "$1.5M", "$500K" or "-$2K". Axis steps are round
/// numbers, so nothing is lost.
fn axis_dollars(value: f64) -> String {
    let size = value.abs();
    let (scaled, unit) = if size >= 1_000_000.0 {
        (size / 1_000_000.0, "M")
    } else if size >= 1_000.0 {
        (size / 1_000.0, "K")
    } else {
        (size, "")
    };
    let scaled = (scaled * 100.0).round() / 100.0;
    let sign = if value < 0.0 { "-" } else { "" };
    format!("{sign}${scaled}{unit}")
}

/// One series at the point under the cursor
struct TooltipPoint {
    /// Colored dot, as HTML from ECharts
    marker: String,
    series: String,
    /// Label on the x axis
    label: String,
    value: f64,
}

impl From<JsValue> for TooltipPoint {
    fn from(point: JsValue) -> Self {
        let field = |name| get(&point, name).unwrap_or_default();
        Self {
            marker: field("marker").as_string().unwrap_or_default(),
            series: field("seriesName").as_string().unwrap_or_default(),
            label: field("axisValue").as_string().unwrap_or_default(),
            value: field("value").as_f64().unwrap_or_default(),
        }
    }
}

fn tooltip_html(kind: ChartKind, points: &[TooltipPoint]) -> String {
    let Some(first) = points.first() else {
        return String::new();
    };
    let mut html = String::from("<div class=\"text-sm text-ink\">");

    if kind == ChartKind::Simulations {
        // Each bar belongs to one side, so the other side has no simulations here
        match points.iter().find(|point| point.value > 0.0) {
            Some(TooltipPoint {
                marker,
                series,
                label,
                value,
            }) => {
                let amount = label.trim_start_matches('-');
                html += &format!(
                    "{marker}{series} by about <b>{amount}</b><br>Simulations: <b>{value}</b>"
                );
            }
            None => html += "No simulations",
        }
    } else {
        html += &match first.label.as_str() {
            "0" => "<b>Start</b>".to_string(),
            year => format!("<b>Year {year}</b>"),
        };
        let mut row = |name: &str, value: f64| {
            let amount = CurrencyFormatter::format_whole(value);
            html += &format!(
                "<div class=\"flex justify-between gap-4\"><span>{name}</span><b>{amount}</b></div>"
            );
        };
        for point in points {
            row(&format!("{}{}", point.marker, point.series), point.value);
        }
        if kind == ChartKind::YearlyTotal {
            row("Total", points.iter().map(|point| point.value).sum());
        }
    }

    html + "</div>"
}

#[cfg(test)]
mod tests {
    use super::{axis_dollars, tooltip_html, ChartKind, TooltipPoint};

    fn point(series: &str, label: &str, value: f64) -> TooltipPoint {
        TooltipPoint {
            marker: String::new(),
            series: series.to_string(),
            label: label.to_string(),
            value,
        }
    }

    #[test]
    fn test_axis_dollars_are_short_and_exact() {
        assert_eq!(axis_dollars(0.0), "$0");
        assert_eq!(axis_dollars(500.0), "$500");
        assert_eq!(axis_dollars(1_500.0), "$1.5K");
        assert_eq!(axis_dollars(500_000.0), "$500K");
        assert_eq!(axis_dollars(1_250_000.0), "$1.25M");
        assert_eq!(axis_dollars(-300_000.0), "-$300K");
    }

    #[test]
    fn test_yearly_tooltip_lists_each_series() {
        let points = [
            point("Buy", "13", 532_457.74),
            point("Rent", "13", 529_786.38),
        ];
        let html = tooltip_html(ChartKind::Yearly, &points);
        assert!(html.contains("Year 13"));
        assert!(html.contains("<span>Buy</span><b>$532,458</b>"));
        assert!(html.contains("<span>Rent</span><b>$529,786</b>"));
        assert!(!html.contains("Total"));
        assert!(
            tooltip_html(ChartKind::YearlyTotal, &points).contains("Total</span><b>$1,062,244</b>")
        );
        assert!(tooltip_html(ChartKind::Yearly, &[point("Buy", "0", 1.0)]).contains("Start"));
        // Every series can be switched off in the legend
        assert_eq!(tooltip_html(ChartKind::Yearly, &[]), "");
    }

    #[test]
    fn test_simulation_tooltip_names_the_side_ahead() {
        let points = [
            point("Rent ahead", "-$453K", 34.0),
            point("Buy ahead", "-$453K", 0.0),
        ];
        let html = tooltip_html(ChartKind::Simulations, &points);
        assert!(html.contains("Rent ahead by about <b>$453K</b>"));
        assert!(html.contains("Simulations: <b>34</b>"));
        let empty = [point("Rent ahead", "$4M", 0.0)];
        assert!(tooltip_html(ChartKind::Simulations, &empty).contains("No simulations"));
    }
}
