use crate::components::input::fields::{use_field_id, FieldLabel, InputField};
use crate::models::InvestmentParameters;
use crate::utils::AppConfig;
use dioxus::prelude::*;

#[component]
pub fn SharedParamsPanel(investment_params: Signal<InvestmentParameters>) -> Element {
    let years_id = use_field_id();
    let years = investment_params.read().analysis_years;
    let years_valid =
        (AppConfig::MIN_ANALYSIS_YEARS..=AppConfig::MAX_ANALYSIS_YEARS).contains(&years);

    rsx! {
        div { class: "card",
            h2 { class: "card-title", "Shared Parameters" }
            p { class: "mb-4 mt-1 text-sm text-muted",
                "Parameters that affect both buying and renting scenarios"
            }

            div { class: "grid grid-cols-1 items-start gap-x-6 gap-y-4 sm:grid-cols-2 lg:grid-cols-1",
                // Analysis Years
                div {
                    FieldLabel {
                        field_id: years_id.clone(),
                        label: "Analysis Period (years)",
                        help: "Number of years to analyze (1-30)",
                    }
                    input {
                        id: "{years_id}",
                        r#type: "number",
                        class: "field-input",
                        value: "{years}",
                        min: "1",
                        max: "30",
                        oninput: move |evt| {
                            if let Ok(v) = evt.value().parse::<usize>() {
                                let mut params = investment_params.write();
                                params.analysis_years = v.clamp(AppConfig::MIN_ANALYSIS_YEARS, AppConfig::MAX_ANALYSIS_YEARS);
                            }
                        },
                        aria_label: "Analysis Period (years)",
                        aria_invalid: !years_valid,
                        title: "Number of years to analyze (1-30)"
                    }
                    if !years_valid {
                        p { class: "field-error", "Enter 1 to 30 years" }
                    }
                }

                InputField {
                    label: "Investment Return Rate (%/year)",
                    percent: true,
                    value: investment_params.read().annual_return_rate,
                    onchange: move |v| {
                        let mut params = investment_params.write();
                        params.annual_return_rate = v;
                    },
                    tooltip: "Expected annual return on investments (e.g., 7% for stock market)",
                    min: Some(-50.0),
                    max: Some(50.0),
                    max_exclusive: true,
                }

                InputField {
                    label: "Inflation Rate (%/year)",
                    percent: true,
                    value: investment_params.read().inflation_rate,
                    onchange: move |v| {
                        let mut params = investment_params.write();
                        params.inflation_rate = v;
                    },
                    tooltip: "Expected annual inflation rate (3% is 10-year US average)",
                    min: Some(-10.0),
                    max: Some(20.0),
                    hint: Some("Default 3% (10-year US avg)".to_string()),
                }

                InputField {
                    label: "Capital Gains Tax Rate (%)",
                    percent: true,
                    value: investment_params.read().capital_gains_tax_rate,
                    onchange: move |v| {
                        let mut params = investment_params.write();
                        params.capital_gains_tax_rate = v;
                    },
                    tooltip: "Combined long-term capital gains rate (federal 0/15/20%, + 3.8% NIIT for high earners, + state; DC taxes gains as income at ~6-10%). Applied to investment gains when cashed out, and to home-sale gains above the $250k/$500k exclusion. Set 0 to ignore.",
                    min: Some(0.0),
                    max: Some(50.0),
                    hint: Some("Federal + state (default: 15% + DC's 8.5%)".to_string()),
                }
            }
        }
    }
}
