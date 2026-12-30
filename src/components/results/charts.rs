use crate::calculators::BreakEvenAnalyzer;
use crate::components::chart::{use_chart, ChartColors, ChartKind};
use crate::models::FinancialResults;
use charming::{
    component::Grid,
    element::{
        AreaStyle, AxisPointerType, Emphasis, EmphasisFocus, ItemStyle, Label, LabelAlign,
        LineStyle, LineStyleType, MarkLine, MarkLineData, MarkLineVariant, Symbol,
    },
    series::Line,
    Chart,
};
use dioxus::prelude::*;

/// Yearly chart points from a monthly series: the starting value (year 0), then the last
/// month of each year, matching the year-by-year table.
fn yearly_points(start: f64, monthly: &[f64]) -> Vec<f64> {
    std::iter::once(start)
        .chain(monthly.chunks_exact(12).map(|year| year[11]))
        .collect()
}

#[component]
pub fn ChartsGrid(results: FinancialResults, #[props(default = false)] dark_mode: bool) -> Element {
    rsx! {
        div { class: "grid grid-cols-1 gap-6 lg:grid-cols-2",
            // The chart behind the verdict gets the full width
            div { class: "lg:col-span-2",
                WealthChart {
                    chart_id: "total-wealth",
                    title: "Total Wealth Over Time",
                    description: "What you'd have if you cashed out that year: buyer (equity + investments) vs renter (investments only). Higher line wins.",
                    crossover_label: "Break-even",
                    height: 360,
                    data1: yearly_points(results.start.buy_wealth, &results.monthly_buy_total_wealth),
                    data2: yearly_points(results.start.rent_wealth, &results.monthly_rent_total_wealth),
                    dark_mode: dark_mode,
                }
            }

            WealthChart {
                chart_id: "monthly-costs",
                title: "Monthly Costs",
                description: "Monthly housing costs over time (buying increases with property taxes and HOA fees, renting increases with rent inflation)",
                data1: yearly_points(results.monthly_buy_costs[0], &results.monthly_buy_costs),
                data2: yearly_points(results.monthly_rent_costs[0], &results.monthly_rent_costs),
                dark_mode: dark_mode,
            }

            WealthChart {
                chart_id: "cost-comparison",
                title: "Total Housing Costs",
                description: "Total money spent on housing over time (mortgage, taxes, insurance, maintenance vs rent)",
                data1: yearly_points(results.start.buy_cost, &results.monthly_buy_cumulative_costs),
                data2: yearly_points(results.start.rent_cost, &results.monthly_rent_cumulative_costs),
                dark_mode: dark_mode,
            }

            WealthChart {
                chart_id: "buyer-wealth-components",
                title: "Buyer Wealth Components",
                description: "Buyer's wealth breakdown: home equity from mortgage paydown and appreciation plus investment portfolio",
                stacked: true,
                label1: "Home equity",
                label2: "Investments",
                data1: yearly_points(results.start.home_equity, &results.monthly_home_equity),
                data2: yearly_points(results.start.buy_portfolio, &results.monthly_buy_investment_portfolio),
                dark_mode: dark_mode,
            }

            WealthChart {
                chart_id: "investment-portfolios",
                title: "Investment Portfolios",
                description: "Investment portfolio growth from monthly savings differences and down payment (renter invests saved down payment)",
                data1: yearly_points(results.start.buy_portfolio, &results.monthly_buy_investment_portfolio),
                data2: yearly_points(results.start.rent_portfolio, &results.monthly_rent_investment_portfolio),
                dark_mode: dark_mode,
            }
        }
    }
}

/// Two yearly series: as lines that show which one is ahead, or stacked into a total
#[component]
fn WealthChart(
    chart_id: String,
    title: String,
    description: String,
    /// Values by year, starting with year 0 (right after closing)
    data1: Vec<f64>,
    data2: Vec<f64>,
    #[props(default = "Buy")] label1: &'static str,
    #[props(default = "Rent")] label2: &'static str,
    /// Text for the line marking the year the two series cross
    #[props(default = "Crossover")]
    crossover_label: &'static str,
    /// Stack the series as areas. They are then two parts of the buyer's wealth.
    #[props(default = false)]
    stacked: bool,
    #[props(default = 280)] height: u32,
    #[props(default = false)] dark_mode: bool,
) -> Element {
    let kind = if stacked {
        ChartKind::YearlyTotal
    } else {
        ChartKind::Yearly
    };
    let data = WealthChartData {
        series: [(label1, data1), (label2, data2)],
        crossover_label,
        stacked,
        dark_mode,
    };
    let chart = use_chart(&chart_id, &title, height, kind, data, wealth_chart);

    rsx! {
        div { class: "card h-full min-w-0 overflow-hidden",
            h2 { class: "card-title", "{title}" }
            p { class: "mb-4 mt-1 text-sm text-muted", "{description}" }
            {chart}
        }
    }
}

#[derive(Clone, PartialEq)]
struct WealthChartData {
    /// Name and yearly values of each series
    series: [(&'static str, Vec<f64>); 2],
    crossover_label: &'static str,
    stacked: bool,
    dark_mode: bool,
}

fn wealth_chart(data: &WealthChartData) -> Chart {
    let colors = ChartColors::new(data.dark_mode);
    let [(label1, values1), (label2, values2)] = &data.series;
    let color2 = if data.stacked {
        colors.invest
    } else {
        colors.rent
    };
    let last_year = values1.len().min(values2.len()) - 1;

    let line = |label: &str, values: &[f64], color: &str| {
        let line = Line::new()
            .name(label)
            .data(values.to_vec())
            .symbol(Symbol::Circle)
            .symbol_size(8)
            .show_symbol(false)
            .line_style(LineStyle::new().width(2))
            .item_style(ItemStyle::new().color(color));
        if data.stacked {
            line.stack("Total")
                .area_style(AreaStyle::new().opacity(0.35))
        } else {
            line.emphasis(Emphasis::new().focus(EmphasisFocus::Series))
        }
    };
    let mut line1 = line(label1, values1, colors.buy);
    let line2 = line(label2, values2, color2);

    // First year the leader changes, from the same year-end values and rule as the
    // break-even years on the results card
    let crossover_year = BreakEvenAnalyzer::new(&values1[1..], &values2[1..])
        .find_all_break_even_years()
        .first()
        .copied()
        .filter(|_| !data.stacked);
    if let Some(year) = crossover_year {
        // Keep the label inside the chart when the line is near its right edge
        let align = if year * 4 > last_year * 3 {
            LabelAlign::Right
        } else {
            LabelAlign::Center
        };
        line1 = line1.mark_line(
            MarkLine::new()
                .symbol(vec![Symbol::None, Symbol::None])
                .data(vec![MarkLineVariant::Simple(
                    MarkLineData::new()
                        .x_axis(year as i32)
                        .name(format!("{}: year {year}", data.crossover_label)),
                )])
                .label(
                    Label::new()
                        .formatter("{b}")
                        .align(align)
                        .color(colors.text)
                        .font_size(13),
                )
                .line_style(
                    LineStyle::new()
                        .color(colors.text)
                        .width(1.5)
                        .type_(LineStyleType::Dashed),
                ),
        );
    }

    Chart::new()
        .tooltip(colors.tooltip(AxisPointerType::Line))
        .legend(colors.legend())
        .grid(
            Grid::new()
                // Room for the widest axis label, which contain_label measures a bit short
                .left(12)
                .right(16)
                .top(52)
                .bottom(24)
                .contain_label(true),
        )
        .x_axis(
            colors
                .x_axis(
                    "Year",
                    (0..=last_year).map(|year| year.to_string()).collect(),
                )
                .boundary_gap(false),
        )
        .y_axis(colors.y_axis())
        .series(line1)
        .series(line2)
}

#[cfg(test)]
mod tests {
    use super::{wealth_chart, yearly_points, WealthChartData};

    #[test]
    fn test_yearly_points_are_year_end_months() {
        let monthly: Vec<f64> = (1..=36).map(f64::from).collect();
        assert_eq!(yearly_points(0.5, &monthly), vec![0.5, 12.0, 24.0, 36.0]);
        assert_eq!(yearly_points(0.5, &[]), vec![0.5]);
    }

    #[test]
    fn test_chart_marks_the_year_the_leader_changes() {
        let mut data = WealthChartData {
            series: [
                ("Buy", vec![0.0, 1.0, 2.0, 9.0]),
                ("Rent", vec![5.0, 5.0, 5.0, 5.0]),
            ],
            crossover_label: "Break-even",
            stacked: false,
            dark_mode: true,
        };
        assert!(wealth_chart(&data)
            .to_string()
            .contains("Break-even: year 3"));
        // Parts of a total don't compete
        data.stacked = true;
        assert!(!wealth_chart(&data).to_string().contains("Break-even"));
    }
}
