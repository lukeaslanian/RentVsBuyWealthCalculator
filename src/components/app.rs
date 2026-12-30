use super::chart::load_echarts;
use super::icon::{Icon, Shape};
use super::input::*;
use super::results::*;
use super::MonteCarloPanel;
use crate::calculators::WealthAnalysisEngine;
use crate::models::{FinancialResults, InvestmentParameters, PropertyData, RentalData};
use dioxus::prelude::*;

// The build links this from index.html, so the form never shows up without its styles
const _: Asset = asset!(
    "/assets/tailwind.css",
    AssetOptions::css().with_static_head(true)
);

#[component]
pub fn App() -> Element {
    // State
    let mut property_data = use_signal(PropertyData::new);
    let mut rental_data = use_signal(RentalData::new);
    let mut investment_params = use_signal(InvestmentParameters::new);
    let mut results = use_signal(|| None::<FinancialResults>);
    let mut active_tab = use_signal(|| 0);
    let mut error_message = use_signal(|| None::<String>);
    // Kept here so the selection survives switching tabs
    let mut selected_city = use_signal(|| NO_SELECTION.to_string());
    let mut selected_bedrooms = use_signal(|| NO_SELECTION.to_string());
    let mut dark_mode = use_signal(|| true); // Dark mode enabled by default

    // The first tab has no charts, so their library can wait until the form is up
    use_effect(|| {
        spawn(async {
            // If this fails, the charts try again and say so
            let _ = load_echarts().await;
        });
    });

    // Tabs differ in length, so start each one at its top
    let mut open_tab = move |tab: i32| {
        active_tab.set(tab);
        if let Some(window) = web_sys::window() {
            window.scroll_to_with_x_and_y(0.0, 0.0);
        }
    };

    // Checks all inputs. If any are out of range, shows what to fix on the Input tab.
    let mut inputs_ok = move || {
        let problem = if !property_data.read().is_valid() {
            Some("Invalid property data. Please check the fields marked in red.")
        } else if !rental_data.read().is_valid() {
            Some("Invalid rental data. Please check the fields marked in red.")
        } else if !investment_params.read().is_valid() {
            Some("Invalid shared parameters. Please check the fields marked in red.")
        } else {
            None
        };
        error_message.set(problem.map(str::to_string));
        if problem.is_some() {
            open_tab(0);
        }
        problem.is_none()
    };

    // Runs the analysis on the current inputs and opens the Results tab. Used by both the
    // Calculate button and the tab itself, so the results always match the inputs.
    let mut show_results = move || {
        if !inputs_ok() {
            return;
        }
        let mut engine = WealthAnalysisEngine::new(
            property_data.read().clone(),
            rental_data.read().clone(),
            investment_params.read().clone(),
        );
        engine.run_analysis();
        results.set(engine.results().cloned());
        open_tab(1);
    };

    // Reset handler
    let reset = move |_| {
        property_data.set(PropertyData::new());
        rental_data.set(RentalData::new());
        investment_params.set(InvestmentParameters::new());
        selected_city.set(NO_SELECTION.to_string());
        selected_bedrooms.set(NO_SELECTION.to_string());
        results.set(None);
        error_message.set(None);
        open_tab(0);
    };

    rsx! {
        div {
            class: if dark_mode() { "dark min-h-screen bg-page text-ink" } else { "min-h-screen bg-page text-ink" },

            header { class: "bg-surface",
                div { class: "mx-auto flex max-w-7xl items-center justify-between gap-4 px-4 pb-2 pt-4 sm:px-6 sm:pt-5 lg:px-8",
                    div { class: "flex items-center gap-3",
                        span { class: "hidden h-11 w-11 shrink-0 items-center justify-center rounded-xl bg-accent text-lg text-on-accent sm:flex",
                            Icon { shape: Shape::House }
                        }
                        div {
                            h1 { class: "font-display text-2xl font-bold tracking-tight sm:text-3xl", "To Buy Or Not To Buy" }
                            p { class: "text-sm text-muted",
                                "Rent vs. Buy Calculator"
                                span { class: "hidden sm:inline", " - Compare long-term wealth outcomes" }
                            }
                        }
                    }

                    // Dark mode toggle
                    button {
                        r#type: "button",
                        class: "flex h-11 w-11 shrink-0 items-center justify-center rounded-lg border border-line text-muted transition hover:bg-raised hover:text-ink",
                        onclick: move |_| dark_mode.set(!dark_mode()),
                        title: if dark_mode() { "Switch to light mode" } else { "Switch to dark mode" },
                        aria_label: if dark_mode() { "Switch to light mode" } else { "Switch to dark mode" },
                        Icon { shape: if dark_mode() { Shape::Sun } else { Shape::Moon } }
                    }
                }
            }

            // Tabs stay on screen, so results are one tap away from anywhere in the form
            div { class: "sticky top-0 z-20 border-b border-line bg-surface",
                nav { class: "mx-auto flex max-w-7xl px-2 sm:gap-2 sm:px-4 lg:px-6", role: "tablist",
                    TabButton {
                        label: "Input",
                        icon: Shape::Sliders,
                        selected: active_tab() == 0,
                        onselect: move |_| open_tab(0),
                    }
                    TabButton {
                        label: "Results",
                        icon: Shape::ChartLine,
                        selected: active_tab() == 1,
                        onselect: move |_| show_results(),
                    }
                    TabButton {
                        label: "Monte Carlo",
                        icon: Shape::Dice,
                        selected: active_tab() == 2,
                        onselect: move |_| {
                            if inputs_ok() {
                                open_tab(2);
                            }
                        },
                    }
                }
            }

            main { class: "mx-auto max-w-7xl px-4 py-6 sm:px-6 sm:py-8 lg:px-8",
                if let Some(err) = error_message.read().as_ref() {
                    div { role: "alert", class: "mb-6 flex items-center gap-3 rounded-lg border border-danger bg-danger/10 p-4 text-sm text-ink",
                        Icon { shape: Shape::CircleExclamation, class: "text-danger" }
                        "{err}"
                    }
                }

                // Tab content
                match active_tab() {
                    0 => rsx! {
                        div { class: "space-y-6",
                            CitySelectionPanel {
                                selected_city: selected_city,
                                selected_bedrooms: selected_bedrooms,
                                property_data: property_data,
                                rental_data: rental_data,
                                investment_params: investment_params,
                            }

                            // Buying has the most fields, so it gets two thirds of a wide screen
                            div { class: "grid grid-cols-1 items-start gap-6 lg:grid-cols-3",
                                div { class: "lg:col-span-2",
                                    BuyingInputPanel { property_data: property_data }
                                }
                                div { class: "space-y-6",
                                    RentalInputPanel { rental_data: rental_data }
                                    SharedParamsPanel { investment_params: investment_params }
                                }
                            }

                            div { class: "flex gap-3",
                                button {
                                    r#type: "button",
                                    class: "btn-primary flex-1 sm:flex-none sm:px-10",
                                    onclick: move |_| show_results(),
                                    "Calculate"
                                }
                                button {
                                    r#type: "button",
                                    class: "btn-quiet",
                                    onclick: reset,
                                    "Reset"
                                }
                            }
                        }
                    },
                    1 => rsx! {
                        if let Some(calc_results) = results.read().as_ref() {
                            ResultsPanel {
                                results: calc_results.clone(),
                                inflation_rate: investment_params.read().inflation_rate,
                                dark_mode: dark_mode(),
                            }
                        }
                    },
                    2 => rsx! {
                        MonteCarloPanel {
                            property_data: property_data.read().clone(),
                            rental_data: rental_data.read().clone(),
                            investment_params: investment_params.read().clone(),
                            dark_mode: dark_mode(),
                        }
                    },
                    _ => rsx! { div { "Unknown tab" } }
                }
            }

            footer { class: "mt-6 border-t border-line px-4 py-6 text-center text-sm text-faint",
                p { "Built with Rust, Dioxus, and WebAssembly" }
                p { class: "mt-1", "© 2025 Luke Aslanian" }
            }
        }
    }
}

#[component]
fn TabButton(label: String, icon: Shape, selected: bool, onselect: EventHandler<()>) -> Element {
    rsx! {
        button {
            r#type: "button",
            role: "tab",
            aria_selected: selected,
            class: if selected {
                "flex flex-auto items-center justify-center gap-2 whitespace-nowrap border-b-2 border-accent px-1.5 py-3.5 text-sm font-semibold text-ink sm:flex-none sm:px-2"
            } else {
                "flex flex-auto items-center justify-center gap-2 whitespace-nowrap border-b-2 border-transparent px-1.5 py-3.5 text-sm font-medium text-muted transition hover:text-ink sm:flex-none sm:px-2"
            },
            onclick: move |_| onselect.call(()),
            Icon { shape: icon, class: if selected { "text-accent" } else { "" } }
            "{label}"
        }
    }
}
