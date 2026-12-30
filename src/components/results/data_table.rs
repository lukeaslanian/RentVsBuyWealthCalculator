use crate::models::FinancialResults;
use crate::utils::CurrencyFormatter;
use dioxus::prelude::*;

const COLUMNS: [&str; 7] = [
    "Home Value",
    "Equity",
    "Buy Portfolio",
    "Rent Portfolio",
    "Buy Wealth",
    "Rent Wealth",
    "Who's Ahead",
];

#[component]
pub fn YearByYearTable(results: FinancialResults) -> Element {
    let years = results.buy_total_wealth.len();

    rsx! {
        div { class: "card overflow-hidden p-0 sm:p-0",
            div { class: "border-b border-line p-4 sm:px-6",
                h2 { class: "card-title", "Year-by-Year Breakdown" }
                p { class: "mt-1 text-sm text-muted",
                    "Detailed financial projections over {years} years"
                }
            }

            // The heading row and the year column stay in view while scrolling. The height cuts
            // off a row partway, which shows that there are more.
            div { class: "max-h-[37rem] overflow-auto", tabindex: "0", role: "region", aria_label: "Year-by-Year Breakdown",
                table { class: "w-full whitespace-nowrap text-right text-sm tabular-nums",
                    thead {
                        tr { class: "text-xs text-muted",
                            th { class: "sticky left-0 top-0 z-10 bg-raised px-4 py-3 text-left font-semibold", "Year" }
                            for column in COLUMNS {
                                th { key: "{column}", class: "sticky top-0 bg-raised px-4 py-3 font-semibold", "{column}" }
                            }
                        }
                    }
                    tbody {
                        for year in 0..years {
                            {
                                let buy_wealth = results.buy_total_wealth[year];
                                let rent_wealth = results.rent_total_wealth[year];
                                let lead = CurrencyFormatter::format_whole((buy_wealth - rent_wealth).abs());
                                let (leader, dot) = if buy_wealth > rent_wealth {
                                    ("Buy by", "bg-buy")
                                } else if rent_wealth > buy_wealth {
                                    ("Rent by", "bg-rent")
                                } else {
                                    ("Tie", "bg-faint")
                                };
                                let amounts = [
                                    results.home_value[year],
                                    results.home_equity[year],
                                    results.buy_investment_portfolio[year],
                                    results.rent_investment_portfolio[year],
                                ];

                                rsx! {
                                    tr { key: "{year}", class: "border-t border-line hover:bg-raised/50",
                                        td { class: "sticky left-0 bg-surface px-4 py-2.5 text-left font-medium", "{year + 1}" }
                                        for amount in amounts {
                                            td { class: "px-4 py-2.5 text-muted", "{CurrencyFormatter::format_whole(amount)}" }
                                        }
                                        for wealth in [buy_wealth, rent_wealth] {
                                            td { class: "px-4 py-2.5 font-medium", "{CurrencyFormatter::format_whole(wealth)}" }
                                        }
                                        td { class: "px-4 py-2.5 font-medium",
                                            span { class: "mr-2 inline-block h-2 w-2 rounded-full {dot}" }
                                            "{leader} {lead}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
