use crate::components::input::fields::{use_field_id, FieldLabel, Limits, NumberInput};
use dioxus::prelude::*;

/// A dual input field component that displays both percentage and dollar inputs side by side.
/// The fields are bidirectionally editable - changing either field updates the other.
#[component]
pub fn DualInputField(
    label: String,
    percent_value: f64,
    dollar_value: f64,
    on_percent_change: EventHandler<f64>,
    on_dollar_change: EventHandler<f64>,
    tooltip: String,
    #[props(default = false)] show_first_year_label: bool,
    #[props(default = None)] dollar_label: Option<String>,
    #[props(default = None)] percent_min: Option<f64>,
    #[props(default = None)] percent_max: Option<f64>,
    #[props(default = None)] dollar_min: Option<f64>,
    #[props(default = None)] dollar_max: Option<f64>,
    #[props(default = false)] percent_min_exclusive: bool,
    #[props(default = false)] percent_max_exclusive: bool,
    #[props(default = false)] dollar_min_exclusive: bool,
    #[props(default = false)] dollar_max_exclusive: bool,
    #[props(default = false)] disable_dollar_input: bool,
) -> Element {
    let field_id = use_field_id();

    let percent_limits = Limits {
        min: percent_min,
        max: percent_max,
        min_exclusive: percent_min_exclusive,
        max_exclusive: percent_max_exclusive,
    };
    let dollar_limits = Limits {
        min: dollar_min,
        max: dollar_max,
        min_exclusive: dollar_min_exclusive,
        max_exclusive: dollar_max_exclusive,
    };
    let percent_is_valid = percent_limits.allow(percent_value);
    let dollar_is_valid = disable_dollar_input || dollar_limits.allow(dollar_value);

    // What the dollar amount means, when it isn't simply the percentage in dollars
    let dollar_caption = match dollar_label {
        Some(text) => Some(text),
        None if show_first_year_label => Some("$/year (first year)".to_string()),
        None => None,
    };

    rsx! {
        div {
            FieldLabel { field_id: field_id.clone(), label: label.clone(), help: tooltip.clone() }

            // Side-by-side inputs
            div { class: "grid grid-cols-2 gap-2",
                NumberInput {
                    id: field_id.clone(),
                    label: "{label} (%)",
                    tooltip: tooltip.clone(),
                    value: percent_value,
                    percent: true,
                    valid: percent_is_valid,
                    onchange: on_percent_change,
                }
                div {
                    NumberInput {
                        id: "{field_id}-dollars",
                        label: "{label} ($)",
                        tooltip: if disable_dollar_input {
                            "Calculated value (read-only)".to_string()
                        } else {
                            tooltip
                        },
                        value: dollar_value,
                        percent: false,
                        valid: dollar_is_valid,
                        disabled: disable_dollar_input,
                        onchange: on_dollar_change,
                    }
                    if let Some(caption) = dollar_caption {
                        p { class: "field-hint mt-1", "{caption}" }
                    }
                }
            }

            // The two inputs hold the same amount, so one message is enough
            if !percent_is_valid {
                p { class: "field-error", "{percent_limits.describe(true)}" }
            } else if !dollar_is_valid {
                p { class: "field-error", "{dollar_limits.describe(false)}" }
            }
        }
    }
}
