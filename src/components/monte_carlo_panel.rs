use super::chart::{use_chart, ChartColors, ChartKind};
use crate::calculators::{MonteCarloSimulator, RateRanges, SimulationResults, ValueRange};
use crate::models::{InvestmentParameters, PropertyData, RentalData};
use crate::utils::CurrencyFormatter;
use charming::{
    component::Grid,
    element::{AxisLabel, AxisPointerType, ItemStyle},
    series::Bar,
    Chart,
};
use dioxus::prelude::*;

/// Simulations to run between looks at the clock
const BATCH_SIZE: usize = 50;

/// How long to simulate before the page may update. Short enough to stay responsive on slow
/// devices, long enough that most of the time goes into simulating.
const WORK_MS: f64 = 25.0;

#[component]
pub fn MonteCarloPanel(
    property_data: PropertyData,
    rental_data: RentalData,
    investment_params: InvestmentParameters,
    #[props(default = false)] dark_mode: bool,
) -> Element {
    let mut selected_count = use_signal(|| 1000usize);
    let mut summary = use_signal(|| None::<SimulationSummary>);
    let mut is_running = use_signal(|| false);
    let mut progress = use_signal(|| 0.0f64);

    let ranges = RateRanges::new(&property_data, &rental_data, &investment_params);
    let has_refinance = property_data.enable_refinance;

    let run_simulation = move |_| {
        if is_running() {
            return;
        }

        is_running.set(true);
        summary.set(None);
        progress.set(0.0);

        let simulator = MonteCarloSimulator::new(
            property_data.clone(),
            rental_data.clone(),
            investment_params.clone(),
        );
        let count = selected_count();

        spawn(async move {
            let mut all = SimulationResults {
                num_simulations: count,
                buy_wins: 0,
                rent_wins: 0,
                buy_final_wealth: Vec::with_capacity(count),
                rent_final_wealth: Vec::with_capacity(count),
            };
            let mut completed = 0;

            while completed < count {
                let started = js_sys::Date::now();
                while completed < count && js_sys::Date::now() - started < WORK_MS {
                    let batch_size = BATCH_SIZE.min(count - completed);
                    let batch = simulator.run_simulation(batch_size);
                    all.buy_wins += batch.buy_wins;
                    all.rent_wins += batch.rent_wins;
                    all.buy_final_wealth.extend(batch.buy_final_wealth);
                    all.rent_final_wealth.extend(batch.rent_final_wealth);
                    completed += batch_size;
                }
                progress.set(completed as f64 / count as f64 * 100.0);

                // Let the page update before going on
                gloo_timers::future::TimeoutFuture::new(0).await;
            }

            summary.set(Some(SimulationSummary::new(all)));
            is_running.set(false);
        });
    };

    rsx! {
        div { class: "space-y-6",
            // Control Panel
            div { class: "card",
                h2 { class: "card-title", "Monte Carlo Simulation" }
                p { class: "mb-5 mt-1 text-sm text-muted",
                    "The Results tab shows one future. This plays out many, each with different rates, to show how often buying or renting comes out ahead."
                }

                p { class: "mb-3 text-sm font-medium",
                    "Each simulation picks these at random, evenly within the range, and keeps them for the whole period:"
                }
                dl { class: "grid grid-cols-2 gap-x-6 gap-y-3 lg:grid-cols-3",
                    RangeItem { label: "Home appreciation", range: "{format_range(ranges.home_appreciation)} a year" }
                    RangeItem { label: "Rent increase", range: "{format_range(ranges.rent_increase)} a year" }
                    RangeItem { label: "Investment return", range: "{format_range(ranges.investment_return)} a year" }
                    RangeItem { label: "HOA/condo fee increase", range: "{format_range(ranges.hoa_increase)} a year" }
                    RangeItem { label: "Maintenance", range: "{format_range(ranges.maintenance)} of the home's value a year" }
                    RangeItem {
                        label: "Home insurance",
                        range: "{CurrencyFormatter::format_whole(ranges.home_insurance.low())} to {CurrencyFormatter::format_whole(ranges.home_insurance.high())} in the first year",
                    }
                }
                div { class: "field-hint mt-4 space-y-2",
                    p {
                        "Real rates change from year to year. Over long periods that averages out, but over short ones (about 10 years or less) the real range of outcomes is wider than shown here."
                    }
                    p {
                        if has_refinance {
                            "Everything else stays as you entered it, including the home price, mortgage and refinance rates, property tax rate and inflation."
                        } else {
                            "Everything else stays as you entered it, including the home price, mortgage rate, property tax rate and inflation."
                        }
                    }
                }

                // Simulation count selection
                fieldset { class: "mt-6",
                    legend { class: "mb-2 text-sm font-medium", "Number of simulations" }
                    div { class: "grid grid-cols-1 gap-3 sm:grid-cols-3",
                        for (value, note) in [
                            (1000, "Recommended: within about 3 points"),
                            (10000, "Thorough"),
                            (100000, "Comprehensive; may be slow"),
                        ] {
                            SimulationOption {
                                key: "{value}",
                                value,
                                note,
                                selected: selected_count() == value,
                                onselect: move |v| selected_count.set(v),
                            }
                        }
                    }
                }

                // Run button, with progress while it runs
                div { class: "mt-6 flex flex-col gap-4 sm:flex-row sm:items-center",
                    button {
                        r#type: "button",
                        class: "btn-primary shrink-0 sm:px-10",
                        onclick: run_simulation,
                        disabled: is_running(),
                        if is_running() {
                            i { class: "fa-solid fa-spinner animate-spin" }
                            "Running {progress():.0}%"
                        } else {
                            "Run Simulation"
                        }
                    }
                    if is_running() {
                        div { class: "h-2 w-full overflow-hidden rounded-full bg-raised",
                            div {
                                class: "h-full rounded-full bg-accent transition-all duration-300",
                                style: "width: {progress()}%",
                            }
                        }
                    }
                }
            }

            // Results Panel
            if let Some(summary) = summary() {
                SimulationResultsDisplay { summary: summary, dark_mode: dark_mode }
            } else {
                div { class: "rounded-xl border-2 border-dashed border-line p-10 text-center text-muted",
                    i { class: "fa-solid fa-dice mb-3 text-3xl text-faint" }
                    p { "Run a simulation to see results" }
                }
            }
        }
    }
}

#[component]
fn RangeItem(label: String, range: String) -> Element {
    rsx! {
        div {
            dt { class: "text-xs text-faint", "{label}" }
            dd { class: "text-sm", "{range}" }
        }
    }
}

#[component]
fn SimulationOption(
    value: usize,
    note: String,
    selected: bool,
    onselect: EventHandler<usize>,
) -> Element {
    rsx! {
        label {
            class: if selected {
                "flex cursor-pointer items-center gap-3 rounded-lg border border-accent bg-accent/10 p-3"
            } else {
                "flex cursor-pointer items-center gap-3 rounded-lg border border-line p-3 transition hover:border-faint"
            },
            input {
                r#type: "radio",
                name: "simulation_count",
                checked: selected,
                onchange: move |_| onselect.call(value),
                class: "h-4 w-4 shrink-0 cursor-pointer accent-accent",
            }
            span {
                span { class: "block font-semibold", "{format_with_commas(value)}" }
                span { class: "block text-xs text-muted", "{note}" }
            }
        }
    }
}

#[component]
fn SimulationResultsDisplay(
    summary: SimulationSummary,
    #[props(default = false)] dark_mode: bool,
) -> Element {
    let SimulationSummary {
        num_simulations,
        buy_wins,
        rent_wins,
        buy_win_pct,
        rent_win_pct,
        buy,
        rent,
        difference,
        histogram,
    } = summary;

    // Lead with whichever wins more often
    let (leader, leader_pct) = if buy_win_pct >= rent_win_pct {
        ("Buying", buy_win_pct)
    } else {
        ("Renting", rent_win_pct)
    };
    let interpretation = if buy_win_pct > 60.0 {
        "Buying tends to be better in most scenarios."
    } else if rent_win_pct > 60.0 {
        "Renting tends to be better in most scenarios."
    } else {
        "Outcome is highly sensitive to assumptions. Consider your risk tolerance carefully."
    };

    rsx! {
        div { class: "space-y-6",
            // How often each side wins
            div { class: "card enter grid grid-cols-1 items-center gap-6 lg:grid-cols-2 lg:gap-12 lg:p-8",
                div {
                    p { class: "text-lg text-muted", "{leader} comes out ahead in" }
                    p { class: "text-5xl font-bold tracking-tight sm:text-6xl", "{leader_pct:.0}%" }
                    p { class: "mt-1 text-lg text-muted", "of {format_with_commas(num_simulations)} simulations" }
                    p { class: "mt-3 text-sm", "{interpretation}" }
                }
                div {
                    div { class: "flex h-7 gap-0.5",
                        if buy_wins > 0 {
                            div { class: "rounded bg-buy", style: "width: {buy_win_pct}%" }
                        }
                        if rent_wins > 0 {
                            div { class: "rounded bg-rent", style: "width: {rent_win_pct}%" }
                        }
                    }
                    div { class: "mt-3 flex flex-wrap justify-between gap-x-6 gap-y-2 text-sm",
                        WinCount { label: "Buying wins", wins: format_with_commas(buy_wins), percent: buy_win_pct, dot: "bg-buy" }
                        WinCount { label: "Renting wins", wins: format_with_commas(rent_wins), percent: rent_win_pct, dot: "bg-rent" }
                    }
                }
            }

            HistogramChart { histogram: histogram, dark_mode: dark_mode }

            // Detailed statistics
            div { class: "card overflow-hidden p-0 sm:p-0",
                h2 { class: "card-title border-b border-line p-4 sm:px-6", "Final Wealth Across Simulations" }
                div { class: "overflow-x-auto",
                    table { class: "w-full whitespace-nowrap text-right text-xs tabular-nums sm:text-sm",
                        thead {
                            tr { class: "bg-raised text-muted",
                                th { class: "py-3 pl-3 pr-1 sm:px-6" }
                                th { class: "px-1.5 py-3 font-semibold sm:px-6", "Buy" }
                                th { class: "px-1.5 py-3 font-semibold sm:px-6", "Rent" }
                                th { class: "py-3 pl-1.5 pr-3 font-semibold sm:px-6", "Buy - Rent" }
                            }
                        }
                        tbody {
                            for (label, value) in STATISTICS {
                                tr { key: "{label}", class: "border-t border-line",
                                    th { class: "py-2.5 pl-3 pr-1 text-left font-medium text-muted sm:px-6", scope: "row", "{label}" }
                                    td { class: "px-1.5 py-2.5 sm:px-6", "{CurrencyFormatter::format_whole(value(&buy))}" }
                                    td { class: "px-1.5 py-2.5 sm:px-6", "{CurrencyFormatter::format_whole(value(&rent))}" }
                                    td { class: "py-2.5 pl-1.5 pr-3 font-medium sm:px-6", "{CurrencyFormatter::format_whole(value(&difference))}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn WinCount(label: String, wins: String, percent: f64, dot: String) -> Element {
    rsx! {
        span { class: "flex items-center gap-2",
            span { class: "h-2.5 w-2.5 rounded-full {dot}" }
            span { class: "text-muted", "{label}" }
            span { class: "font-semibold", "{wins} ({percent:.1}%)" }
        }
    }
}

#[component]
fn HistogramChart(histogram: Histogram, #[props(default = false)] dark_mode: bool) -> Element {
    const TITLE: &str = "Wealth Difference Distribution";
    let chart = use_chart(
        "monte-carlo-histogram",
        TITLE,
        340,
        ChartKind::Simulations,
        (histogram, dark_mode),
        histogram_chart,
    );

    rsx! {
        div { class: "card min-w-0 overflow-hidden",
            h2 { class: "card-title", "{TITLE}" }
            p { class: "mb-4 mt-1 text-sm text-muted",
                "How many simulations ended with each difference in wealth between buying and renting"
            }
            {chart}
        }
    }
}

// Helper structures and functions

/// Everything the results show. Worked out once when a run ends, because copying and sorting
/// up to 100,000 simulations again for each redraw would be slow.
#[derive(Clone, PartialEq)]
struct SimulationSummary {
    num_simulations: usize,
    buy_wins: usize,
    rent_wins: usize,
    buy_win_pct: f64,
    rent_win_pct: f64,
    buy: Stats,
    rent: Stats,
    /// Buy wealth minus rent wealth
    difference: Stats,
    histogram: Histogram,
}

impl SimulationSummary {
    fn new(results: SimulationResults) -> Self {
        let differences: Vec<f64> = results
            .buy_final_wealth
            .iter()
            .zip(&results.rent_final_wealth)
            .map(|(buy, rent)| buy - rent)
            .collect();
        Self {
            num_simulations: results.num_simulations,
            buy_wins: results.buy_wins,
            rent_wins: results.rent_wins,
            buy_win_pct: results.buy_win_percentage(),
            rent_win_pct: results.rent_win_percentage(),
            histogram: Histogram::new(&differences),
            buy: calculate_stats(results.buy_final_wealth),
            rent: calculate_stats(results.rent_final_wealth),
            difference: calculate_stats(differences),
        }
    }
}

#[derive(Clone, PartialEq)]
struct Stats {
    min: f64,
    max: f64,
    mean: f64,
    median: f64,
    q1: f64,
    q3: f64,
    std_dev: f64,
}

type Statistic = (&'static str, fn(&Stats) -> f64);

/// Rows of the statistics table
const STATISTICS: [Statistic; 7] = [
    ("Minimum", |stats| stats.min),
    ("25th percentile", |stats| stats.q1),
    ("Median", |stats| stats.median),
    ("Mean", |stats| stats.mean),
    ("75th percentile", |stats| stats.q3),
    ("Maximum", |stats| stats.max),
    ("Std dev", |stats| stats.std_dev),
];

fn calculate_stats(mut sorted: Vec<f64>) -> Stats {
    sorted.sort_unstable_by(f64::total_cmp);

    let len = sorted.len();
    let min = sorted[0];
    let max = sorted[len - 1];
    let mean = sorted.iter().sum::<f64>() / len as f64;
    let median = if len.is_multiple_of(2) {
        (sorted[len / 2 - 1] + sorted[len / 2]) / 2.0
    } else {
        sorted[len / 2]
    };

    let q1 = sorted[len / 4];
    let q3 = sorted[len * 3 / 4];

    let variance = sorted.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / len as f64;
    let std_dev = variance.sqrt();

    Stats {
        min,
        max,
        mean,
        median,
        q1,
        q3,
        std_dev,
    }
}

/// Counts of values in about 50 equal bins. $0 is always a bin edge, so no bar mixes runs
/// where buying won with runs where renting won.
#[derive(Clone, PartialEq)]
struct Histogram {
    first_edge: f64,
    bin_width: f64,
    counts: Vec<i32>,
}

impl Histogram {
    fn new(data: &[f64]) -> Self {
        let min = data.iter().copied().fold(f64::INFINITY, f64::min);
        let max = data.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let bin_width = ((max - min) / 50.0).max(1.0);
        let first_bin = (min / bin_width).floor();
        let num_bins = ((max / bin_width).floor() - first_bin) as usize + 1;
        let mut counts = vec![0; num_bins];
        for value in data {
            counts[((value / bin_width).floor() - first_bin) as usize] += 1;
        }
        Self {
            first_edge: first_bin * bin_width,
            bin_width,
            counts,
        }
    }

    fn bin_center(&self, index: usize) -> f64 {
        self.first_edge + (index as f64 + 0.5) * self.bin_width
    }
}

/// A range of percentages, e.g. "-0.5% to 7.5%"
fn format_range(range: ValueRange) -> String {
    format!("{:.1}% to {:.1}%", range.low(), range.high())
}

fn histogram_chart((histogram, dark_mode): &(Histogram, bool)) -> Chart {
    let colors = ChartColors::new(*dark_mode);
    let bin_labels: Vec<String> = (0..histogram.counts.len())
        .map(|i| format_compact(histogram.bin_center(i)))
        .collect();
    let label_interval = (histogram.counts.len() / 5).max(1);

    // Separate series for buy wins and rent wins, so each gets its own color
    let bars = |name: &str, color: &str, buy_wins: bool| {
        let counts = histogram
            .counts
            .iter()
            .enumerate()
            .map(|(i, &count)| {
                if (histogram.bin_center(i) >= 0.0) == buy_wins {
                    count
                } else {
                    0
                }
            })
            .collect();
        // Stacked, so both series share one bar per bin
        Bar::new()
            .name(name)
            .data(counts)
            .stack("simulations")
            .item_style(ItemStyle::new().color(color))
    };

    Chart::new()
        .tooltip(colors.tooltip(AxisPointerType::Shadow))
        .legend(colors.legend())
        .grid(
            Grid::new()
                .left(12)
                .right(8)
                .top(44)
                .bottom(24)
                .contain_label(true),
        )
        .x_axis(
            colors
                .x_axis("Buy wealth minus rent wealth", bin_labels)
                .axis_label(
                    AxisLabel::new()
                        .color(colors.text)
                        .interval(label_interval as f64),
                ),
        )
        .y_axis(colors.y_axis())
        .series(bars("Rent ahead", colors.rent, false))
        .series(bars("Buy ahead", colors.buy, true))
}

fn format_compact(value: f64) -> String {
    let abs = value.abs();
    // Choose the unit AFTER rounding, so $999,700 shows as "$1.0M" (not "$1000K")
    // and $999.60 as "$1K" (not "$1000")
    let (scaled, suffix, decimals) = if (abs / 1_000.0).round() >= 1_000.0 {
        (abs / 1_000_000.0, "M", 1)
    } else if abs.round() >= 1_000.0 {
        (abs / 1_000.0, "K", 0)
    } else {
        (abs, "", 0)
    };
    let number = format!("{:.*}", decimals, scaled);
    // Sign goes before the dollar sign, and never on a value that rounds to zero
    let is_zero = number.chars().all(|c| c == '0' || c == '.');
    let sign = if value < 0.0 && !is_zero { "-" } else { "" };
    format!("{sign}${number}{suffix}")
}

fn format_with_commas(n: usize) -> String {
    let s = n.to_string();
    let bytes: Vec<_> = s.bytes().rev().collect();
    let chunks: Vec<String> = bytes
        .chunks(3)
        .map(|chunk| chunk.iter().rev().map(|&b| b as char).collect::<String>())
        .collect();
    let reversed: Vec<&str> = chunks.iter().map(|s| s.as_str()).rev().collect();
    reversed.join(",")
}

#[cfg(test)]
mod tests {
    use super::{format_compact, Histogram};

    #[test]
    fn test_histogram_never_mixes_wins_and_losses() {
        let data: Vec<f64> = (-370..=1234).map(|v| v as f64 * 1000.0 + 7.0).collect();
        let histogram = Histogram::new(&data);
        assert_eq!(histogram.counts.iter().sum::<i32>() as usize, data.len());
        assert!((50..=52).contains(&histogram.counts.len()));
        let buy_wins: i32 = histogram
            .counts
            .iter()
            .enumerate()
            .filter(|(i, _)| histogram.bin_center(*i) >= 0.0)
            .map(|(_, count)| count)
            .sum();
        assert_eq!(
            buy_wins as usize,
            data.iter().filter(|v| **v >= 0.0).count()
        );
        // Identical results still draw one bar
        assert_eq!(Histogram::new(&[5.0, 5.0]).counts, vec![2]);
    }

    #[test]
    fn test_format_compact() {
        assert_eq!(format_compact(1_250_000.0), "$1.2M");
        assert_eq!(format_compact(850_000.0), "$850K");
        assert_eq!(format_compact(500.0), "$500");
        // Unit boundaries: rounding up moves to the next unit
        assert_eq!(format_compact(999_700.0), "$1.0M");
        assert_eq!(format_compact(999_400.0), "$999K");
        assert_eq!(format_compact(999.6), "$1K");
        // Negative values: sign before the dollar sign; no "-$0"
        assert_eq!(format_compact(-50_000.0), "-$50K");
        assert_eq!(format_compact(-1_500_000.0), "-$1.5M");
        assert_eq!(format_compact(-0.4), "$0");
    }
}
