use super::{ChartsGrid, YearByYearTable};
use crate::components::icon::{Icon, Shape};
use crate::models::FinancialResults;
use crate::utils::CurrencyFormatter;
use dioxus::prelude::*;

/// Length of a bar for `amount` when the longest bar shows `largest`, always 0-100%.
/// Negative wealth (e.g., selling after a year) has no bar.
fn bar_percent(amount: f64, largest: f64) -> f64 {
    if amount > 0.0 && largest > 0.0 {
        (amount / largest * 100.0).min(100.0)
    } else {
        0.0
    }
}

#[component]
pub fn ResultsPanel(
    results: FinancialResults,
    /// Yearly inflation (%), to restate the final difference in today's dollars
    #[props(default = 0.0)]
    inflation_rate: f64,
    #[props(default = false)] dark_mode: bool,
) -> Element {
    let years = results.buy_total_wealth.len();
    let last_year_idx = years - 1;
    let buy_final_wealth = results.buy_total_wealth[last_year_idx];
    let rent_final_wealth = results.rent_total_wealth[last_year_idx];
    let winner = results.get_winner();
    let wealth_diff = (buy_final_wealth - rent_final_wealth).abs();
    let largest = buy_final_wealth.max(rent_final_wealth);

    let todays_dollars = wealth_diff / (1.0 + inflation_rate / 100.0).powi(years as i32);

    let period = if years == 1 {
        "1 year".to_string()
    } else {
        format!("{years} years")
    };
    let (better, worse, badge_class, badge_icon) = if buy_final_wealth > rent_final_wealth {
        (
            "Buying",
            "renting",
            "border-buy bg-buy/15",
            rsx! { Icon { shape: Shape::House, class: "text-buy" } },
        )
    } else {
        (
            "Renting",
            "buying",
            "border-rent bg-rent/15",
            rsx! { Icon { shape: Shape::Building, class: "text-rent" } },
        )
    };

    rsx! {
        div { class: "space-y-6",
            // The verdict, and how the two compare
            div { class: "card enter grid grid-cols-1 items-center gap-6 lg:grid-cols-2 lg:gap-12 lg:p-8",
                if wealth_diff == 0.0 {
                    div {
                        p { class: "text-3xl font-bold", "{winner}" }
                        p { class: "mt-1 text-lg text-muted",
                            "Both options leave you with the same wealth after {period}"
                        }
                    }
                } else {
                    div {
                        p { class: "inline-flex items-center gap-2 rounded-full border px-4 py-1.5 text-sm font-bold {badge_class}",
                            {badge_icon}
                            "{winner}"
                        }
                        p { class: "mt-4 text-lg text-muted", "{better} leaves you" }
                        p { class: "font-display text-5xl font-bold tracking-tight sm:text-6xl",
                            "{CurrencyFormatter::format_whole(wealth_diff)}"
                        }
                        p { class: "mt-1 text-lg text-muted", "wealthier than {worse} after {period}" }
                        if inflation_rate != 0.0 {
                            p { class: "mt-3 text-sm text-faint",
                                "About {CurrencyFormatter::format_whole(todays_dollars)} in today's dollars, at {inflation_rate}% inflation a year. Other amounts on this page are in future dollars."
                            }
                        }
                    }
                }

                div { class: "space-y-5",
                    WealthBar {
                        label: "Buy: total wealth in year {years}",
                        amount: buy_final_wealth,
                        percent: bar_percent(buy_final_wealth, largest),
                        color: "bg-buy",
                    }
                    WealthBar {
                        label: "Rent: total wealth in year {years}",
                        amount: rent_final_wealth,
                        percent: bar_percent(rent_final_wealth, largest),
                        color: "bg-rent",
                    }
                }
            }

            // Key metrics
            div { class: "grid grid-cols-2 gap-3 sm:gap-4 lg:grid-cols-4",
                MetricCard {
                    label: "Break-Even Point",
                    value: results.break_even_description.clone(),
                    icon: Shape::ScaleBalanced,
                }
                MetricCard {
                    label: match results.refinance_after_years {
                        Some(years) => format!("Monthly Mortgage (refi after year {years})"),
                        None => "Monthly Mortgage".to_string(),
                    },
                    value: match results.refinance_monthly_payment {
                        Some(new_payment) => format!(
                            "{} → {}",
                            CurrencyFormatter::format_whole(results.monthly_mortgage_payment),
                            CurrencyFormatter::format_whole(new_payment)
                        ),
                        None => CurrencyFormatter::format_whole(results.monthly_mortgage_payment),
                    },
                    icon: Shape::MoneyBillWave,
                }
                MetricCard {
                    label: "Home Value (Year {years})",
                    value: CurrencyFormatter::format_whole(results.home_value[last_year_idx]),
                    icon: Shape::HouseChimney,
                }
                MetricCard {
                    label: "Home Equity (Year {years})",
                    value: CurrencyFormatter::format_whole(results.home_equity[last_year_idx]),
                    icon: Shape::PiggyBank,
                }
            }

            ChartsGrid { results: results.clone(), dark_mode: dark_mode }

            YearByYearTable { results: results.clone() }

            p { class: "text-center text-sm text-faint",
                "Change inputs in the Input tab, then come back here to see updated results"
            }
        }
    }
}

#[component]
fn WealthBar(label: String, amount: f64, percent: f64, color: String) -> Element {
    rsx! {
        div {
            div { class: "mb-1.5 flex flex-wrap items-baseline justify-between gap-x-4",
                span { class: "text-sm text-muted", "{label}" }
                span { class: "text-xl font-semibold", "{CurrencyFormatter::format_whole(amount)}" }
            }
            div { class: "h-4 overflow-hidden rounded bg-raised",
                div { class: "h-full rounded-r {color}", style: "width: {percent:.1}%" }
            }
        }
    }
}

#[component]
fn MetricCard(label: String, value: String, icon: Shape) -> Element {
    rsx! {
        div { class: "card p-4 sm:p-5",
            p { class: "flex items-baseline gap-2 text-sm text-muted",
                // Icons stand on the baseline, which looks too high next to text
                Icon { shape: icon, class: "translate-y-[0.125em] text-faint" }
                "{label}"
            }
            p { class: "mt-1 text-lg font-semibold sm:text-xl", "{value}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::bar_percent;

    #[test]
    fn test_bar_stays_between_0_and_100() {
        assert_eq!(bar_percent(300.0, 300.0), 100.0);
        assert_eq!(bar_percent(75.0, 300.0), 25.0);
        // Negative wealth has no bar, even when both sides are negative
        assert_eq!(bar_percent(-20000.0, 30000.0), 0.0);
        assert_eq!(bar_percent(-1.0, -1.0), 0.0);
        assert_eq!(bar_percent(0.0, 0.0), 0.0);
    }
}
