//! Form controls shared by the input panels.

use crate::utils::CurrencyFormatter;
use dioxus::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use wasm_bindgen::JsCast;

/// Unique id that ties a label to its control. Labels can't be used for this, because some
/// of them appear twice on the page.
pub fn use_field_id() -> String {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    use_hook(|| format!("field-{}", NEXT.fetch_add(1, Ordering::Relaxed)))
}

/// The values a number field accepts
#[derive(Clone, Copy, Default)]
pub struct Limits {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub min_exclusive: bool,
    pub max_exclusive: bool,
}

impl Limits {
    pub fn allow(&self, value: f64) -> bool {
        let above_min = match self.min {
            Some(min) if self.min_exclusive => value > min,
            Some(min) => value >= min,
            None => true,
        };
        let below_max = match self.max {
            Some(max) if self.max_exclusive => value < max,
            Some(max) => value <= max,
            None => true,
        };
        above_min && below_max
    }

    /// What to enter, e.g. "Enter at least 0% and less than 10%". Empty without limits.
    pub fn describe(&self, percent: bool) -> String {
        let show = |value: f64| {
            if percent {
                format!("{value}%")
            } else {
                CurrencyFormatter::format_whole(value)
            }
        };
        let min = self.min.map(|min| {
            let words = if self.min_exclusive {
                "more than"
            } else {
                "at least"
            };
            format!("{words} {}", show(min))
        });
        let max = self.max.map(|max| {
            let words = if self.max_exclusive {
                "less than"
            } else {
                "at most"
            };
            format!("{words} {}", show(max))
        });
        match (min, max) {
            (Some(min), Some(max)) => format!("Enter {min} and {max}"),
            (Some(limit), None) | (None, Some(limit)) => format!("Enter {limit}"),
            (None, None) => String::new(),
        }
    }
}

/// A field's label with a "?" button that explains the field. Hover tooltips alone don't
/// work on phones.
#[component]
pub fn FieldLabel(field_id: String, label: String, help: String) -> Element {
    let mut open = use_signal(|| false);

    rsx! {
        div { class: "mb-1 flex items-center gap-0.5",
            label { r#for: "{field_id}", class: "field-label", "{label}" }
            button {
                r#type: "button",
                class: "group -my-1 flex h-8 w-8 shrink-0 items-center justify-center rounded-full",
                aria_label: "About {label}",
                aria_expanded: open(),
                onclick: move |_| open.toggle(),
                span { class: "flex h-4 w-4 items-center justify-center rounded-full border border-faint text-[10px] font-semibold leading-none text-faint group-hover:border-accent group-hover:text-accent",
                    "?"
                }
            }
        }
        if open() {
            p { class: "field-hint mb-2", "{help}" }
        }
    }
}

/// The text box of a number field. It shows the plain number while the user edits it, and
/// reports the new one when they leave it.
#[component]
pub fn NumberInput(
    id: String,
    label: String,
    tooltip: String,
    value: f64,
    /// Show the value as a percentage ("10.00%") instead of currency ("$10.00")
    percent: bool,
    valid: bool,
    #[props(default = false)] disabled: bool,
    onchange: EventHandler<f64>,
) -> Element {
    // The text while the user edits it
    let mut draft = use_signal(|| None::<String>);

    // Select the plain number once it's on the page, so that typing replaces it
    let editing = use_memo(move || draft.read().is_some());
    let input_id = id.clone();
    use_effect(move || {
        if editing() {
            select_text(&input_id);
        }
    });

    rsx! {
        input {
            id: "{id}",
            r#type: "text",
            class: "field-input",
            disabled: disabled,
            inputmode: "decimal",
            placeholder: if percent { "%" } else { "$" },
            value: match draft() {
                Some(text) => text,
                None if percent => format!("{value:.2}%"),
                None => CurrencyFormatter::format_currency(value),
            },
            onfocus: move |_| draft.set(Some(value.to_string())),
            oninput: move |evt| draft.set(Some(evt.value())),
            onblur: move |_| {
                let text = draft.take();
                if let Some(v) = text.and_then(|text| CurrencyFormatter::parse_edit(&text, value)) {
                    onchange.call(v);
                }
            },
            aria_label: "{label}",
            aria_invalid: !valid,
            title: "{tooltip}",
        }
    }
}

fn select_text(input_id: &str) {
    let input = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id(input_id))
        .and_then(|element| element.dyn_into::<web_sys::HtmlInputElement>().ok());
    if let Some(input) = input {
        input.select();
    }
}

/// A dollar amount or percentage
#[component]
pub fn InputField(
    label: String,
    value: f64,
    onchange: EventHandler<f64>,
    tooltip: String,
    #[props(default = None)] min: Option<f64>,
    #[props(default = None)] max: Option<f64>,
    #[props(default = false)] min_exclusive: bool,
    #[props(default = false)] max_exclusive: bool,
    /// Show the value as a percentage ("10.00%") instead of currency ("$10.00")
    #[props(default = false)]
    percent: bool,
    /// Short note that always shows under the field
    #[props(default = None)]
    hint: Option<String>,
) -> Element {
    let field_id = use_field_id();
    let limits = Limits {
        min,
        max,
        min_exclusive,
        max_exclusive,
    };
    let is_valid = limits.allow(value);

    rsx! {
        div {
            FieldLabel { field_id: field_id.clone(), label: label.clone(), help: tooltip.clone() }
            NumberInput {
                id: field_id,
                label: label,
                tooltip: tooltip,
                value: value,
                percent: percent,
                valid: is_valid,
                onchange: onchange,
            }
            if !is_valid {
                p { class: "field-error", "{limits.describe(percent)}" }
            } else if let Some(hint) = hint {
                p { class: "field-hint mt-1", "{hint}" }
            }
        }
    }
}

/// A dropdown. `options` are (value, text) pairs.
#[component]
pub fn SelectField(
    label: String,
    value: String,
    options: Vec<(String, String)>,
    onchange: EventHandler<String>,
    /// Short note that always shows under the field
    #[props(default = None)]
    hint: Option<String>,
) -> Element {
    let field_id = use_field_id();

    rsx! {
        div {
            label { r#for: "{field_id}", class: "field-label mb-1 block leading-6", "{label}" }
            select {
                id: "{field_id}",
                class: "field-input",
                aria_label: "{label}",
                value: "{value}",
                onchange: move |evt| onchange.call(evt.value()),
                for (option_value, text) in options {
                    option {
                        key: "{option_value}",
                        value: "{option_value}",
                        selected: option_value == value,
                        "{text}"
                    }
                }
            }
            if let Some(hint) = hint {
                p { class: "field-hint mt-1", "{hint}" }
            }
        }
    }
}

/// Builds the options of a [`SelectField`] from fixed text
pub fn options(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(value, text)| (value.to_string(), text.to_string()))
        .collect()
}

/// An on/off setting. The whole row can be tapped.
#[component]
pub fn SwitchField(
    label: String,
    description: String,
    checked: bool,
    ontoggle: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            role: "switch",
            aria_checked: checked,
            aria_label: "{label}",
            class: "flex w-full items-center justify-between gap-4 rounded-lg py-1 text-left",
            onclick: move |_| ontoggle.call(()),
            span {
                span { class: "block text-sm font-medium text-ink", "{label}" }
                span { class: "field-hint mt-0.5 block", "{description}" }
            }
            span {
                class: if checked {
                    "inline-flex h-6 w-11 shrink-0 items-center rounded-full bg-accent transition-colors"
                } else {
                    "inline-flex h-6 w-11 shrink-0 items-center rounded-full bg-faint/50 transition-colors"
                },
                span {
                    class: if checked {
                        "h-5 w-5 translate-x-[1.375rem] rounded-full bg-surface shadow transition-transform"
                    } else {
                        "h-5 w-5 translate-x-0.5 rounded-full bg-surface shadow transition-transform"
                    },
                }
            }
        }
    }
}

/// A group of related fields that can be folded away
#[component]
pub fn FieldGroup(title: String, children: Element) -> Element {
    rsx! {
        details { class: "section border-t border-line", open: true,
            summary { "{title}" }
            div { class: "grid grid-cols-1 items-start gap-x-6 gap-y-4 pb-5 sm:grid-cols-2", {children} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Limits;

    #[test]
    fn test_limits_allow_only_values_in_range() {
        let inclusive = Limits {
            min: Some(0.0),
            max: Some(10.0),
            ..Limits::default()
        };
        assert!(inclusive.allow(0.0) && inclusive.allow(10.0));
        assert!(!inclusive.allow(-0.1) && !inclusive.allow(10.1));

        let exclusive = Limits {
            min_exclusive: true,
            max_exclusive: true,
            ..inclusive
        };
        assert!(!exclusive.allow(0.0) && !exclusive.allow(10.0));
        assert!(exclusive.allow(0.1) && exclusive.allow(9.9));

        assert!(Limits::default().allow(-1e9));
    }

    #[test]
    fn test_limits_describe_what_to_enter() {
        let limits = Limits {
            min: Some(0.0),
            max: Some(10_000_000.0),
            min_exclusive: true,
            max_exclusive: true,
        };
        assert_eq!(
            limits.describe(false),
            "Enter more than $0 and less than $10,000,000"
        );
        let limits = Limits {
            min: Some(-10.0),
            max: Some(20.0),
            ..Limits::default()
        };
        assert_eq!(limits.describe(true), "Enter at least -10% and at most 20%");
        let limits = Limits {
            min: Some(0.0),
            ..Limits::default()
        };
        assert_eq!(limits.describe(false), "Enter at least $0");
        assert_eq!(Limits::default().describe(true), "");
    }
}
