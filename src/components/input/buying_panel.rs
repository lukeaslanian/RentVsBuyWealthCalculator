use crate::calculators::{MortgageCalculator, RefinancePlan};
use crate::components::icon::{Icon, Shape};
use crate::components::input::fields::{options, FieldGroup, InputField, SelectField, SwitchField};
use crate::components::input::DualInputField;
use crate::models::{
    hpap_income_limit, salt_cap, FilingStatus, HpapAtRefinance, HpapRepayment, PropertyData,
    RefinanceCostPayment, RefinanceTerm, CONDO_MAINTENANCE_PERCENT, HOUSE_MAINTENANCE_PERCENT,
    HPAP_MAX_CLOSING_COST_ASSISTANCE, HPAP_MAX_GAP_FINANCING, HPAP_MAX_HOUSEHOLD_SIZE,
    TAX_BASE_YEAR,
};
use dioxus::prelude::*;

#[component]
pub fn BuyingInputPanel(property_data: Signal<PropertyData>) -> Element {
    // HPAP eligibility, amounts, and repayment for the current inputs
    let hpap_max_amount = property_data
        .read()
        .hpap_tier()
        .map(|tier| tier.max_gap_financing)
        .unwrap_or(0.0);
    let hpap_amount_label = format!(
        "HPAP Amount to Use (max {})",
        format_currency_input(hpap_max_amount)
    );
    let (hpap_eligible, hpap_tier_text, hpap_summary, hpap_room_text, hpap_full_percent) = {
        let data = property_data.read();
        match data.hpap_tier() {
            Some(tier) => {
                let tier_label = if data.hpap_enter_own_max {
                    "Your maximum".to_string()
                } else {
                    format!("Your tier ({})", tier.mfi_band)
                };
                let tier_text = format!(
                    "{}: up to {} gap financing + up to {} for closing costs; {}.",
                    tier_label,
                    format_currency_input(tier.max_gap_financing),
                    format_currency_input(HPAP_MAX_CLOSING_COST_ASSISTANCE),
                    tier.repayment.display_name(),
                );
                let mut summary = format!(
                    "HPAP loan: {} ({} gap + {} closing) · Required contribution: {} · Your cash at closing: {} · First mortgage: {} ({:.1}% LTV)",
                    format_currency_input(data.hpap_total_loan()),
                    format_currency_input(data.hpap_gap_financing()),
                    format_currency_input(data.hpap_closing_costs_applied()),
                    format_currency_input(data.hpap_required_contribution()),
                    format_currency_input(data.buyer_cash_at_closing()),
                    format_currency_input(data.loan_amount()),
                    data.initial_ltv_percent(),
                );
                if tier.repayment == HpapRepayment::FiveYearDeferral40Year {
                    summary.push_str(&format!(
                        " · HPAP payment from year 6: {}/mo",
                        format_currency_input(data.hpap_scheduled_payment())
                    ));
                }
                let unused = tier.max_gap_financing - data.hpap_gap_financing();
                let room_text = if unused > 1.0 {
                    format!(
                        "You're using {} of your {} HPAP limit. Using more borrows more from HPAP (0%) and less from the bank.",
                        format_currency_input(data.hpap_gap_financing()),
                        format_currency_input(tier.max_gap_financing),
                    )
                } else {
                    String::new()
                };
                (
                    true,
                    tier_text,
                    summary,
                    room_text,
                    data.hpap_full_use_down_payment_percent(),
                )
            }
            None => {
                let tier_text = if data.hpap_enter_own_max {
                    "HPAP is on, but you haven't entered your maximum, so no HPAP is applied. Enter your HPAP maximum above, or choose \"Calculate it for me\".".to_string()
                } else {
                    format!(
                        "Not eligible: household income of {} is above the 110% MFI limit of {} for a household of {}.",
                        format_currency_input(data.household_income),
                        format_currency_input(hpap_income_limit(data.hpap_household_size)),
                        data.hpap_household_size,
                    )
                };
                (false, tier_text, String::new(), String::new(), None)
            }
        }
    };
    let down_payment_label = if property_data.read().enable_hpap {
        "Down Payment (incl. HPAP)"
    } else {
        "Down Payment"
    };
    let down_payment_tooltip = if property_data.read().enable_hpap {
        "Total down payment, including HPAP gap financing. This sets your first mortgage; HPAP covers what your required contribution doesn't, up to your tier limit."
    } else {
        "Percentage of home price paid upfront (e.g., 3% or 20%)"
    };

    // Refinance summary for the current inputs
    let refinance_summary = {
        let data = property_data.read();
        RefinancePlan::from_property_data(&data).map(|plan| {
            let mut parts = vec![format!(
                "After year {}: {} balance",
                plan.after_month / 12,
                format_currency_input(plan.old_balance)
            )];
            if plan.hpap_rolled_in > 0.0 {
                parts.push(format!(
                    "+ {} HPAP",
                    format_currency_input(plan.hpap_rolled_in)
                ));
            }
            if plan.costs_rolled_in > 0.0 {
                parts.push(format!(
                    "+ {} closing costs",
                    format_currency_input(plan.costs_rolled_in)
                ));
            }
            let mut text = format!(
                "{} → new loan {} at {:.2}% for {} years. Payment {} → {}/mo.",
                parts.join(" "),
                format_currency_input(plan.new_principal),
                plan.new_rate,
                plan.new_term_years,
                format_currency_input(plan.old_payment),
                format_currency_input(plan.new_payment),
            );
            if plan.cash_due() > 0.0 {
                text.push_str(&format!(
                    " Cash due at refinance: {}.",
                    format_currency_input(plan.cash_due())
                ));
            }
            text
        })
    };
    let keep_remaining_years = 30usize.saturating_sub(property_data.read().refinance_after_years);

    // SALT cap note for the first analysis year (depends on income)
    let salt_note = {
        let data = property_data.read();
        format!(
            "Note: State/local income tax + property tax share one SALT cap: {} in {} for your income (rises 1%/yr through 2029, then reverts to $10,000 in 2030). Mortgage interest is fully deductible up to a $750k loan.",
            format_currency_input(salt_cap(TAX_BASE_YEAR, data.household_income)),
            TAX_BASE_YEAR,
        )
    };

    // Where the default interest rate came from, if the build could fetch it
    let rate_info = crate::models::default_interest_rate_date()
        .filter(|_| crate::models::is_default_rate_from_fred())
        .map(|date| {
            format!(
                "Defaults to the FRED 30-yr fixed rate as of {} (updated weekly)",
                date
            )
        });

    rsx! {
        div { class: "card border-t-4 border-t-buy",
            h2 { class: "card-title flex items-center gap-2",
                Icon { shape: Shape::House, class: "text-buy" }
                "Buying Scenario"
            }
            p { class: "mb-4 mt-1 text-sm text-muted",
                "Buyer builds equity through mortgage paydown and appreciation. Any monthly savings vs renting are invested."
            }

            FieldGroup { title: "Purchase and loan",
                // Home Price
                InputField {
                    label: "Home Price ($)",
                    value: property_data.read().home_price,
                    onchange: move |v| {
                        let mut data = property_data.write();
                        data.home_price = v;
                    },
                    tooltip: "The purchase price of the property",
                    min: Some(0.0),
                    max: Some(10_000_000.0),
                    min_exclusive: true,
                    max_exclusive: true,
                }

                // Interest rate; the default comes from FRED at build time
                InputField {
                    label: "Interest Rate (%)",
                    percent: true,
                    value: property_data.read().interest_rate,
                    onchange: move |v| {
                        let mut data = property_data.write();
                        data.interest_rate = v;
                    },
                    tooltip: "Annual mortgage interest rate",
                    min: Some(0.0),
                    max: Some(20.0),
                    min_exclusive: true,
                    max_exclusive: true,
                    hint: rate_info,
                }

                // Down Payment % and $
                DualInputField {
                    label: down_payment_label,
                    percent_value: property_data.read().down_payment_percent,
                    dollar_value: {
                        let data = property_data.read();
                        data.home_price * data.down_payment_percent / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.down_payment_percent = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = property_data.read();
                        let home_price = data_read.home_price;
                        if home_price > 0.01 {
                            let percent = (dollars / home_price) * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.down_payment_percent = percent;
                        }
                    },
                    tooltip: down_payment_tooltip,
                    show_first_year_label: false,
                    percent_min: Some(0.0),
                    percent_max: Some(100.0),
                    dollar_min: Some(0.0),
                    dollar_max: Some(property_data.read().home_price),
                }

                // Purchase Closing Costs % and $
                DualInputField {
                    label: "Purchase Closing Costs",
                    percent_value: property_data.read().closing_costs_percent_purchase,
                    dollar_value: {
                        let data = property_data.read();
                        data.home_price * data.closing_costs_percent_purchase / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.closing_costs_percent_purchase = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = property_data.read();
                        let home_price = data_read.home_price;
                        if home_price > 0.01 {
                            let percent = (dollars / home_price) * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.closing_costs_percent_purchase = percent;
                        }
                    },
                    tooltip: "Closing costs at purchase as percentage of home price (typically 3-5%)",
                    show_first_year_label: false,
                    percent_min: Some(0.0),
                    percent_max: Some(20.0),
                    dollar_min: Some(0.0),
                    dollar_max: Some(property_data.read().home_price * 0.20),
                }

                // PMI: annual % of the loan, shown with the resulting $/mo
                DualInputField {
                    label: "PMI (annual % of loan)",
                    percent_value: property_data.read().pmi_rate_percent,
                    dollar_value: property_data.read().monthly_pmi(),
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.pmi_rate_percent = v;
                    },
                    on_dollar_change: move |dollars_per_month| {
                        let data_read = property_data.read();
                        let loan = data_read.loan_amount();
                        if loan > 0.01 {
                            let percent = dollars_per_month * 12.0 / loan * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.pmi_rate_percent = percent;
                        }
                    },
                    tooltip: "Private mortgage insurance as a yearly % of the first mortgage (typically 0.3-1.0%). It updates automatically with price, down payment and HPAP, and is $0 when the loan starts at or below 80% of the price.",
                    dollar_label: Some("Monthly PMI ($/mo)".to_string()),
                    show_first_year_label: false,
                    percent_min: Some(0.0),
                    percent_max: Some(5.0),
                    dollar_min: Some(0.0),
                    dollar_max: Some(property_data.read().loan_amount().max(0.0) * 0.05 / 12.0),
                }

                // PMI drop-off LTV threshold (only shown when PMI applies)
                if property_data.read().monthly_pmi() > 0.0 {
                    InputField {
                        label: "PMI Drop-off LTV (%)",
                        percent: true,
                        value: property_data.read().pmi_drop_off_ltv,
                        onchange: move |v| {
                            let mut data = property_data.write();
                            data.pmi_drop_off_ltv = v;
                        },
                        tooltip: "Loan-to-value ratio at which PMI is cancelled. Lenders must automatically cancel at 78% of original purchase price (per federal law); you can request cancellation at 80%.",
                        min: Some(0.0),
                        max: Some(100.0),
                    }
                }
            }

            FieldGroup { title: "Ongoing costs",
                // Property Tax % and $
                DualInputField {
                    label: "Property Tax",
                    percent_value: property_data.read().property_tax_rate,
                    dollar_value: {
                        let data = property_data.read();
                        data.home_price * data.property_tax_rate / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.property_tax_rate = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = property_data.read();
                        let home_price = data_read.home_price;
                        if home_price > 0.01 {
                            let percent = (dollars / home_price) * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.property_tax_rate = percent;
                        }
                    },
                    tooltip: "Annual property tax as percentage of home value",
                    show_first_year_label: true,
                    percent_min: Some(0.0),
                    percent_max: Some(10.0),
                    percent_max_exclusive: true,
                    dollar_min: Some(0.0),
                    dollar_max: Some(property_data.read().home_price * 0.10),
                    dollar_max_exclusive: true,
                }

                // Assessment growth cap (SF Prop 13, DC homestead)
                div { class: "space-y-2",
                    SwitchField {
                        label: "Assessment Growth Cap",
                        description: "Limits how fast taxable value rises (SF: 2%/yr, DC owner-occupied: 10%/yr)",
                        checked: property_data.read().enable_assessment_cap,
                        ontoggle: move |_| {
                            let mut data = property_data.write();
                            data.enable_assessment_cap = !data.enable_assessment_cap;
                        },
                    }
                    if property_data.read().enable_assessment_cap {
                        InputField {
                            label: "Max Assessment Increase (%/year)",
                            percent: true,
                            value: property_data.read().assessment_cap_percent,
                            onchange: move |v| {
                                let mut data = property_data.write();
                                data.assessment_cap_percent = v;
                            },
                            tooltip: "Taxable value starts at the purchase price and rises at most this much per year (never above market value). Property tax is charged on the taxable value.",
                            min: Some(0.0),
                            max: Some(100.0),
                        }
                    }
                }

                // HOA Fee
                InputField {
                    label: "HOA/Condo Fee ($/mo)",
                    value: property_data.read().hoa_fee,
                    onchange: move |v| {
                        let mut data = property_data.write();
                        data.hoa_fee = v;
                    },
                    tooltip: "Monthly HOA or condo association fee",
                    min: Some(0.0),
                }

                // HOA Fee Increase % and $
                DualInputField {
                    label: "HOA Fee Increase",
                    percent_value: property_data.read().hoa_fee_increase_rate,
                    dollar_value: {
                        let data = property_data.read();
                        data.hoa_fee * data.hoa_fee_increase_rate / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.hoa_fee_increase_rate = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = property_data.read();
                        let hoa_fee = data_read.hoa_fee;
                        if hoa_fee > 0.01 {
                            let percent = (dollars / hoa_fee) * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.hoa_fee_increase_rate = percent;
                        }
                    },
                    tooltip: "Expected annual increase rate for HOA fees (typically 3%)",
                    dollar_label: Some("$/mo added after year 1".to_string()),
                    percent_min: Some(0.0),
                    percent_max: Some(50.0),
                    percent_max_exclusive: true,
                    dollar_min: Some(0.0),
                    dollar_max: Some(property_data.read().hoa_fee * 0.50),
                    dollar_max_exclusive: true,
                }

                // Home Insurance
                InputField {
                    label: "Home Insurance ($/year)",
                    value: property_data.read().home_insurance_annual,
                    onchange: move |v| {
                        let mut data = property_data.write();
                        data.home_insurance_annual = v;
                    },
                    tooltip: "Annual cost of homeowners insurance",
                    min: Some(0.0),
                }

                // Non-included Utilities
                InputField {
                    label: "Non-Included Utilities ($/mo)",
                    value: property_data.read().non_included_utilities,
                    onchange: move |v| {
                        let mut data = property_data.write();
                        data.non_included_utilities = v;
                    },
                    tooltip: "Monthly cost of utilities you pay separately",
                    min: Some(0.0),
                }

                // Maintenance % and $
                div { class: "grid grid-cols-1 gap-x-6 gap-y-3 sm:col-span-2 sm:grid-cols-2",
                    DualInputField {
                        label: "Maintenance",
                        percent_value: property_data.read().maintenance_percent,
                        dollar_value: {
                            let data = property_data.read();
                            data.home_price * data.maintenance_percent / 100.0
                        },
                        on_percent_change: move |v| {
                            let mut data = property_data.write();
                            data.maintenance_percent = v;
                        },
                        on_dollar_change: move |dollars| {
                            let data_read = property_data.read();
                            let home_price = data_read.home_price;
                            if home_price > 0.01 {
                                let percent = (dollars / home_price) * 100.0;
                                drop(data_read);
                                let mut data = property_data.write();
                                data.maintenance_percent = percent;
                            }
                        },
                        tooltip: "Annual maintenance cost as percentage of home value (typically 0.5% for a condo with an HOA fee, 1% for a house)",
                        show_first_year_label: true,
                        percent_min: Some(0.0),
                        percent_max: Some(10.0),
                        percent_max_exclusive: true,
                        dollar_min: Some(0.0),
                        dollar_max: Some(property_data.read().home_price * 0.10),
                        dollar_max_exclusive: true,
                    }

                    div { class: "space-y-2 sm:pt-7",
                        // Maintenance presets: condo or house
                        div { class: "flex flex-wrap gap-2",
                            for (label, percent) in [
                                ("Condo with HOA: 0.5%", CONDO_MAINTENANCE_PERCENT),
                                ("House, or cautious: 1%", HOUSE_MAINTENANCE_PERCENT),
                            ] {
                                button {
                                    key: "{label}",
                                    r#type: "button",
                                    aria_pressed: property_data.read().maintenance_percent == percent,
                                    class: if property_data.read().maintenance_percent == percent {
                                        "rounded-full border border-accent bg-accent/15 px-3 py-2 text-xs font-medium text-ink"
                                    } else {
                                        "rounded-full border border-line px-3 py-2 text-xs font-medium text-muted transition hover:border-faint hover:text-ink"
                                    },
                                    onclick: move |_| {
                                        property_data.write().maintenance_percent = percent;
                                    },
                                    "{label}"
                                }
                            }
                        }
                        p { class: "field-hint",
                            if property_data.read().hoa_fee <= 0.0 {
                                "With no HOA fee, you pay for the whole building yourself, so 1% is typical."
                            } else {
                                "HOA fees usually cover the building's exterior and shared systems, so 0.5% covers mostly your own unit."
                            }
                        }
                    }
                }
            }

            FieldGroup { title: "Growth and sale",
                // Home Appreciation Rate % and $
                DualInputField {
                    label: "Home Appreciation Rate",
                    percent_value: property_data.read().home_appreciation_rate,
                    dollar_value: {
                        let data = property_data.read();
                        data.home_price * data.home_appreciation_rate / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.home_appreciation_rate = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = property_data.read();
                        let home_price = data_read.home_price;
                        if home_price > 0.01 {
                            let percent = (dollars / home_price) * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.home_appreciation_rate = percent;
                        }
                    },
                    tooltip: "Expected annual home value appreciation rate",
                    show_first_year_label: true,
                    percent_min: Some(-10.0),
                    percent_max: Some(50.0),
                    percent_max_exclusive: true,
                    dollar_min: Some(-property_data.read().home_price * 0.10),
                    dollar_max: Some(property_data.read().home_price * 0.50),
                    dollar_max_exclusive: true,
                }

                // Sale Closing Costs % and $
                DualInputField {
                    label: "Sale Closing Costs",
                    percent_value: property_data.read().closing_costs_percent_sale,
                    dollar_value: {
                        let data = property_data.read();
                        data.home_price * data.closing_costs_percent_sale / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = property_data.write();
                        data.closing_costs_percent_sale = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = property_data.read();
                        let home_price = data_read.home_price;
                        if home_price > 0.01 {
                            let percent = (dollars / home_price) * 100.0;
                            drop(data_read);
                            let mut data = property_data.write();
                            data.closing_costs_percent_sale = percent;
                        }
                    },
                    tooltip: "Closing costs when selling as percentage of sale price (typically 6%)",
                    show_first_year_label: false,
                    percent_min: Some(0.0),
                    percent_max: Some(20.0),
                    dollar_min: Some(0.0),
                    dollar_max: Some(property_data.read().home_price * 0.20),
                }
            }

            FieldGroup { title: "Assistance and refinancing",
                // DC HPAP
                div { class: "space-y-3 sm:col-span-2",
                    SwitchField {
                        label: "DC HPAP",
                        description: "DC Home Purchase Assistance Program: 0% deferred loan for eligible first-time DC buyers",
                        checked: property_data.read().enable_hpap,
                        ontoggle: move |_| {
                            let mut data = property_data.write();
                            data.enable_hpap = !data.enable_hpap;
                        },
                    }

                    // HPAP details (only shown when enabled)
                    if property_data.read().enable_hpap {
                        div { class: "well grid grid-cols-1 items-start gap-x-6 gap-y-4 sm:grid-cols-2",
                            // How the HPAP maximum is determined
                            div { class: "sm:col-span-2",
                                SelectField {
                                    label: "HPAP Maximum",
                                    value: if property_data.read().hpap_enter_own_max { "own" } else { "table" },
                                    options: options(&[
                                        ("own", "I know my maximum"),
                                        ("table", "Calculate it for me (household size + income)"),
                                    ]),
                                    onchange: move |choice: String| {
                                        let mut data = property_data.write();
                                        data.hpap_enter_own_max = choice == "own";
                                    },
                                }
                            }

                            if property_data.read().hpap_enter_own_max {
                                InputField {
                                    label: "Your HPAP Maximum ($)",
                                    value: property_data.read().hpap_own_max,
                                    onchange: move |v| {
                                        let mut data = property_data.write();
                                        data.hpap_own_max = v;
                                    },
                                    tooltip: "Your maximum HPAP gap financing (e.g., from your DHCD eligibility letter), not counting closing cost assistance. The program cap is $202,000.",
                                    min: Some(0.0),
                                    max: Some(HPAP_MAX_GAP_FINANCING),
                                }

                                InputField {
                                    label: "Your Required Contribution ($)",
                                    value: property_data.read().hpap_own_contribution,
                                    onchange: move |v| {
                                        let mut data = property_data.write();
                                        data.hpap_own_contribution = v;
                                    },
                                    tooltip: "Cash you must put in yourself, usually stated in your DHCD paperwork (at least $500, or 50% of liquid assets above $3,000). HPAP covers the rest of the down payment up to your maximum.",
                                    min: Some(0.0),
                                }

                                div { class: "sm:col-span-2",
                                    SelectField {
                                        label: "Your Repayment Terms",
                                        value: if property_data.read().hpap_own_repayment == HpapRepayment::FiveYearDeferral40Year { "payments" } else { "deferred" },
                                        options: options(&[
                                            ("deferred", "No monthly payments; due on sale (up to 80% MFI)"),
                                            ("payments", "No payments for 5 years, then 40-year payments (81-110% MFI)"),
                                        ]),
                                        onchange: move |choice: String| {
                                            let mut data = property_data.write();
                                            data.hpap_own_repayment = if choice == "payments" {
                                                HpapRepayment::FiveYearDeferral40Year
                                            } else {
                                                HpapRepayment::DeferredUntilSale
                                            };
                                        },
                                    }
                                }
                            } else {
                                // Household size (DHCD table column)
                                SelectField {
                                    label: "Household Size",
                                    value: property_data.read().hpap_household_size.to_string(),
                                    options: (1..=HPAP_MAX_HOUSEHOLD_SIZE).map(|n| (n.to_string(), n.to_string())).collect::<Vec<_>>(),
                                    onchange: move |choice: String| {
                                        if let Ok(n) = choice.parse::<usize>() {
                                            let mut data = property_data.write();
                                            data.hpap_household_size = n.clamp(1, HPAP_MAX_HOUSEHOLD_SIZE);
                                        }
                                    },
                                }

                                // Household income (same value as the Tax Benefits section)
                                InputField {
                                    label: "Household Income ($/year)",
                                    value: property_data.read().household_income,
                                    onchange: move |v| {
                                        let mut data = property_data.write();
                                        data.set_household_income(v);
                                    },
                                    tooltip: "Total annual income of everyone in the household. With household size, this sets your HPAP tier from the DHCD FY26 table (loans closed after Oct 1, 2026). Also used for taxes.",
                                    min: Some(0.0),
                                    max: Some(100_000_000.0),
                                    max_exclusive: true,
                                }

                                InputField {
                                    label: "Savings / Liquid Assets ($)",
                                    value: property_data.read().hpap_liquid_assets,
                                    onchange: move |v| {
                                        let mut data = property_data.write();
                                        data.hpap_liquid_assets = v;
                                    },
                                    tooltip: "Cash and liquid assets before buying. HPAP requires you to contribute $500 or 50% of liquid assets above $3,000, whichever is greater.",
                                    min: Some(0.0),
                                }
                            }

                            // Tier / eligibility: the maximum, shown before choosing how much to use
                            p {
                                class: if hpap_eligible {
                                    "text-sm text-ink sm:col-span-2"
                                } else {
                                    "text-sm text-danger sm:col-span-2"
                                },
                                "{hpap_tier_text}"
                            }

                            // How much of the maximum to use (sets the total down payment)
                            if hpap_eligible {
                                div { class: "space-y-2",
                                    InputField {
                                        label: hpap_amount_label.clone(),
                                        value: property_data.read().hpap_gap_financing(),
                                        onchange: move |v| {
                                            let percent = property_data.read().hpap_down_payment_percent_for(v);
                                            if let Some(percent) = percent {
                                                let mut data = property_data.write();
                                                data.down_payment_percent = percent;
                                            }
                                        },
                                        tooltip: "How much of your HPAP maximum to borrow (0% interest). Your total down payment is set to this amount plus your own contribution. Using more HPAP means a smaller bank mortgage.",
                                        min: Some(0.0),
                                        max: Some(hpap_max_amount),
                                    }
                                    if let Some(percent) = hpap_full_percent.filter(|_| !hpap_room_text.is_empty()) {
                                        button {
                                            r#type: "button",
                                            class: "btn-quiet w-full",
                                            onclick: move |_| {
                                                let mut data = property_data.write();
                                                data.down_payment_percent = percent;
                                            },
                                            "Use full HPAP"
                                        }
                                    }
                                }
                            }

                            InputField {
                                label: "HPAP Closing Cost Assistance ($)",
                                value: property_data.read().hpap_closing_cost_assistance,
                                onchange: move |v| {
                                    let mut data = property_data.write();
                                    data.hpap_closing_cost_assistance = v;
                                },
                                tooltip: "HPAP assistance toward closing costs (up to $4,000), added to the HPAP loan balance",
                                min: Some(0.0),
                                max: Some(HPAP_MAX_CLOSING_COST_ASSISTANCE),
                            }

                            div { class: "space-y-2 text-xs leading-relaxed text-muted sm:col-span-2",
                                if hpap_eligible {
                                    p { "{hpap_summary}" }
                                }
                                if !hpap_room_text.is_empty() {
                                    p { "{hpap_room_text}" }
                                }
                                p { class: "text-faint",
                                    "Note: HPAP is a 0% loan, due in full when you sell, refinance to take out equity, or stop living there (the model assumes you stay; use the Refinance section to model a refinance). You must be a first-time buyer (no home ownership in the last 3 years), live in the DC home as your primary residence, and have good credit. Funding is limited each year; confirm with DC DHCD."
                                }
                            }
                        }
                    }
                }

                // Refinance
                div { class: "space-y-3 sm:col-span-2",
                    SwitchField {
                        label: "Refinance",
                        description: "Switch to a new rate and term later (no cash-out)",
                        checked: property_data.read().enable_refinance,
                        ontoggle: move |_| {
                            let mut data = property_data.write();
                            data.enable_refinance = !data.enable_refinance;
                        },
                    }

                    if property_data.read().enable_refinance {
                        div { class: "well grid grid-cols-1 items-start gap-x-6 gap-y-4 sm:grid-cols-2",
                            SelectField {
                                label: "Refinance After Year",
                                value: property_data.read().refinance_after_years.to_string(),
                                options: (1..=29).map(|n| (n.to_string(), n.to_string())).collect::<Vec<_>>(),
                                onchange: move |choice: String| {
                                    if let Ok(n) = choice.parse::<usize>() {
                                        let mut data = property_data.write();
                                        data.refinance_after_years = n.clamp(1, 29);
                                    }
                                },
                            }

                            InputField {
                                label: "New Interest Rate (%)",
                                percent: true,
                                value: property_data.read().refinance_rate,
                                onchange: move |v| {
                                    let mut data = property_data.write();
                                    data.refinance_rate = v;
                                },
                                tooltip: "Interest rate on the new loan",
                                min: Some(0.0),
                                max: Some(20.0),
                                min_exclusive: true,
                                max_exclusive: true,
                            }

                            SelectField {
                                label: "New Loan Term",
                                value: match property_data.read().refinance_term {
                                    RefinanceTerm::KeepRemaining => "keep",
                                    RefinanceTerm::Years30 => "30",
                                    RefinanceTerm::Years20 => "20",
                                    RefinanceTerm::Years15 => "15",
                                },
                                options: options(&[
                                    ("30", "New 30-year loan"),
                                    ("20", "New 20-year loan"),
                                    ("15", "New 15-year loan"),
                                    ("keep", &format!("Keep remaining term ({keep_remaining_years} years)")),
                                ]),
                                onchange: move |choice: String| {
                                    let mut data = property_data.write();
                                    data.refinance_term = match choice.as_str() {
                                        "keep" => RefinanceTerm::KeepRemaining,
                                        "20" => RefinanceTerm::Years20,
                                        "15" => RefinanceTerm::Years15,
                                        _ => RefinanceTerm::Years30,
                                    };
                                },
                            }

                            InputField {
                                label: "Refinance Closing Costs (% of loan)",
                                percent: true,
                                value: property_data.read().refinance_closing_cost_percent,
                                onchange: move |v| {
                                    let mut data = property_data.write();
                                    data.refinance_closing_cost_percent = v;
                                },
                                tooltip: "Lender, title and appraisal fees, as a % of the new loan (typically 2-3%)",
                                min: Some(0.0),
                                max: Some(10.0),
                            }

                            SelectField {
                                label: "Pay Closing Costs",
                                value: if property_data.read().refinance_cost_payment == RefinanceCostPayment::PayCash { "cash" } else { "roll" },
                                options: options(&[
                                    ("roll", "Roll into the new loan"),
                                    ("cash", "Pay in cash"),
                                ]),
                                onchange: move |choice: String| {
                                    let mut data = property_data.write();
                                    data.refinance_cost_payment = if choice == "cash" {
                                        RefinanceCostPayment::PayCash
                                    } else {
                                        RefinanceCostPayment::RollIntoLoan
                                    };
                                },
                            }

                            if property_data.read().enable_hpap {
                                SelectField {
                                    label: "HPAP at Refinance",
                                    value: match property_data.read().hpap_at_refinance {
                                        HpapAtRefinance::RollIntoLoan => "roll",
                                        HpapAtRefinance::PayCash => "cash",
                                        HpapAtRefinance::Keep => "keep",
                                    },
                                    options: options(&[
                                        ("keep", "Keep it (needs DHCD approval)"),
                                        ("roll", "Roll into the new loan (starts costing interest)"),
                                        ("cash", "Pay it off in cash"),
                                    ]),
                                    onchange: move |choice: String| {
                                        let mut data = property_data.write();
                                        data.hpap_at_refinance = match choice.as_str() {
                                            "cash" => HpapAtRefinance::PayCash,
                                            "roll" => HpapAtRefinance::RollIntoLoan,
                                            _ => HpapAtRefinance::Keep,
                                        };
                                    },
                                    hint: Some("DHCD can leave HPAP in place when you refinance only to lower your payment or term. Ask at least 60 days before closing. If your loans would total more than 95% of the home's value or DHCD says no, choose another option.".to_string()),
                                }
                            }

                            if let Some(summary) = refinance_summary.clone() {
                                p { class: "text-sm text-ink sm:col-span-2", "{summary}" }
                            }
                        }
                    }
                }
            }

            FieldGroup { title: "Tax Benefits (US)",
                p { class: "text-sm text-muted sm:col-span-2",
                    "Property taxes and mortgage interest are deductible. You only benefit if itemized deductions exceed the standard deduction."
                }
                div { class: "sm:col-span-2",
                    SwitchField {
                        label: "Enable Tax Benefits",
                        description: "Calculate tax savings from homeownership deductions",
                        checked: property_data.read().enable_tax_benefits,
                        ontoggle: move |_| {
                            let mut data = property_data.write();
                            data.enable_tax_benefits = !data.enable_tax_benefits;
                        },
                    }
                }

                // Only show tax fields if enabled
                if property_data.read().enable_tax_benefits {
                    SelectField {
                        label: "Filing Status",
                        value: if matches!(property_data.read().filing_status, FilingStatus::Single) { "single" } else { "joint" },
                        options: options(&[
                            ("single", "Individual return ($16,100 std deduction)"),
                            ("joint", "Joint return ($32,200 std deduction)"),
                        ]),
                        onchange: move |choice: String| {
                            let mut data = property_data.write();
                            data.set_filing_status(if choice == "joint" {
                                FilingStatus::MarriedFilingJointly
                            } else {
                                FilingStatus::Single
                            });
                        },
                    }

                    // Household Income (drives state income tax and the SALT cap phase-down)
                    InputField {
                        label: "Household Income ($/year)",
                        value: property_data.read().household_income,
                        onchange: move |v| {
                            let mut data = property_data.write();
                            data.set_household_income(v);
                        },
                        tooltip: "Approximate annual household income (MAGI). Used to estimate state income tax and the SALT cap, which phases down above ~$505,000.",
                        min: Some(0.0),
                        max: Some(100_000_000.0),
                        max_exclusive: true,
                    }

                    // Marginal Tax Rate % and estimated tax savings $
                    div { class: "space-y-1",
                        DualInputField {
                            label: "Marginal Tax Rate",
                            percent_value: property_data.read().marginal_tax_rate,
                            dollar_value: {
                                let data = property_data.read();
                                // Calculate first year mortgage interest
                                let loan_amount = data.loan_amount();
                                let annual_interest_rate = data.effective_interest_rate();
                                let calculator = MortgageCalculator::new(loan_amount, annual_interest_rate, 30);
                                let first_year_interest = calculator.calculate_deductible_interest_in_year(1);

                                // Calculate tax savings
                                data.calculate_annual_tax_savings(
                                    1,
                                    first_year_interest
                                        + data.deductible_pmi(data.monthly_pmi() * 12.0)
                                        + data.deductible_points(),
                                    data.home_price,
                                    data.hoa_fee * 12.0,
                                    1.0,
                                )
                            },
                            on_percent_change: move |v| {
                                let mut data = property_data.write();
                                data.marginal_tax_rate = v;
                            },
                            on_dollar_change: move |_| {
                                // Dollar input is read-only, no action needed
                            },
                            tooltip: "Your marginal federal income tax rate (the rate on your last dollar of income)",
                            dollar_label: Some("Estimated first year tax savings".to_string()),
                            percent_min: Some(0.0),
                            percent_max: Some(50.0),
                            dollar_min: Some(0.0),
                            dollar_max: Some(50000.0),
                            disable_dollar_input: true,
                        }
                        if property_data.read().estimated_marginal_tax_rate() != property_data.read().marginal_tax_rate {
                            p { class: "text-xs text-ink",
                                "Your income and filing status suggest the {property_data.read().estimated_marginal_tax_rate()}% federal bracket (2026)."
                            }
                        }
                    }

                    // State/Local Income Tax % of income and $
                    DualInputField {
                        label: "State/Local Income Tax",
                        percent_value: property_data.read().state_income_tax_rate,
                        dollar_value: property_data.read().annual_state_income_tax(),
                        on_percent_change: move |v| {
                            let mut data = property_data.write();
                            data.state_income_tax_rate = v;
                        },
                        on_dollar_change: move |dollars| {
                            let data_read = property_data.read();
                            let income = data_read.household_income;
                            if income > 0.01 {
                                let percent = (dollars / income) * 100.0;
                                drop(data_read);
                                let mut data = property_data.write();
                                data.state_income_tax_rate = percent;
                            }
                        },
                        tooltip: "Effective (average) state + local income tax as a % of income. Shares the SALT cap with property tax, and counts for renters too. DC is roughly 6-7% for middle incomes; enter 0 for states without income tax.",
                        show_first_year_label: false,
                        percent_min: Some(0.0),
                        percent_max: Some(20.0),
                        dollar_min: Some(0.0),
                        dollar_max: Some(property_data.read().household_income * 0.20),
                    }

                    // Other Itemized Deductions
                    InputField {
                        label: "Other Itemized Deductions ($)",
                        value: property_data.read().other_itemized_deductions,
                        onchange: move |v| {
                            let mut data = property_data.write();
                            data.other_itemized_deductions = v;
                        },
                        tooltip: "Other annual itemized deductions (charitable contributions, medical expenses, etc.)",
                        min: Some(0.0),
                    }

                    // HOA/Common Fees Deduction % and $
                    div { class: "space-y-1",
                        DualInputField {
                            label: "HOA Fees Deduction",
                            percent_value: property_data.read().hoa_deduction_percent,
                            dollar_value: {
                                let data = property_data.read();
                                data.hoa_fee * 12.0 * data.hoa_deduction_percent / 100.0
                            },
                            on_percent_change: move |v| {
                                let mut data = property_data.write();
                                data.hoa_deduction_percent = v;
                            },
                            on_dollar_change: move |dollars| {
                                let data_read = property_data.read();
                                let annual_hoa_fees = data_read.hoa_fee * 12.0;
                                if annual_hoa_fees > 0.01 {
                                    let percent = (dollars / annual_hoa_fees) * 100.0;
                                    drop(data_read);
                                    let mut data = property_data.write();
                                    data.hoa_deduction_percent = percent;
                                }
                            },
                            tooltip: "Percentage of HOA fees that are tax deductible",
                            show_first_year_label: true,
                            percent_min: Some(0.0),
                            percent_max: Some(100.0),
                            dollar_min: Some(0.0),
                            dollar_max: Some(property_data.read().hoa_fee * 12.0),
                        }
                        p { class: "field-hint",
                            "Note: HOA fees are typically NOT deductible for primary residences. Only adjust if you have a home office."
                        }
                    }

                    // Info about SALT cap
                    p { class: "field-hint sm:col-span-2", "{salt_note}" }
                }
            }
        }
    }
}

/// Format a number as currency with commas and 2 decimal places ("$1,234.56").
/// Delegates to the shared formatter, which rounds to cents before splitting dollars and
/// cents (so $7,999.9999 shows as $8,000.00, not "$7,999.100").
fn format_currency_input(value: f64) -> String {
    crate::utils::CurrencyFormatter::format_currency(value)
}
