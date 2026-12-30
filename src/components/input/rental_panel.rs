use crate::components::icon::{Icon, Shape};
use crate::components::input::fields::{InputField, SwitchField};
use crate::components::input::DualInputField;
use crate::models::RentalData;
use dioxus::prelude::*;

#[component]
pub fn RentalInputPanel(rental_data: Signal<RentalData>) -> Element {
    rsx! {
        div { class: "card border-t-4 border-t-rent",
            h2 { class: "card-title flex items-center gap-2",
                Icon { shape: Shape::Building, class: "text-rent" }
                "Renting Scenario"
            }
            p { class: "mb-4 mt-1 text-sm text-muted",
                "Renter invests down payment savings immediately. Any monthly savings vs owning are invested."
            }

            div { class: "grid grid-cols-1 items-start gap-x-6 gap-y-4 sm:grid-cols-2 lg:grid-cols-1",
                // Monthly Rent
                InputField {
                    label: "Monthly Rent ($)",
                    value: rental_data.read().monthly_rent,
                    onchange: move |v| {
                        let mut data = rental_data.write();
                        data.monthly_rent = v;
                    },
                    tooltip: "Monthly rent payment",
                    min: Some(0.0),
                    max: Some(50_000.0),
                    min_exclusive: true,
                    max_exclusive: true,
                }

                // Amenity Fees
                InputField {
                    label: "Amenity Fees ($/mo)",
                    value: rental_data.read().amenity_fees,
                    onchange: move |v| {
                        let mut data = rental_data.write();
                        data.amenity_fees = v;
                    },
                    tooltip: "Monthly amenity fees (parking, gym, etc.)",
                    min: Some(0.0),
                }

                // Non-included Utilities
                InputField {
                    label: "Non-Included Utilities ($/mo)",
                    value: rental_data.read().rent_non_included_utilities,
                    onchange: move |v| {
                        let mut data = rental_data.write();
                        data.rent_non_included_utilities = v;
                    },
                    tooltip: "Monthly utilities you pay separately",
                    min: Some(0.0),
                }

                // Renters Insurance
                InputField {
                    label: "Renters Insurance ($/mo)",
                    value: rental_data.read().renters_insurance,
                    onchange: move |v| {
                        let mut data = rental_data.write();
                        data.renters_insurance = v;
                    },
                    tooltip: "Monthly renters insurance",
                    min: Some(0.0),
                }

                // Rent Increase Rate % and $
                DualInputField {
                    label: "Rent Increase Rate",
                    percent_value: rental_data.read().rent_increase_rate,
                    dollar_value: {
                        let data = rental_data.read();
                        data.monthly_rent * 12.0 * data.rent_increase_rate / 100.0
                    },
                    on_percent_change: move |v| {
                        let mut data = rental_data.write();
                        data.rent_increase_rate = v;
                    },
                    on_dollar_change: move |dollars| {
                        let data_read = rental_data.read();
                        let annual_rent = data_read.monthly_rent * 12.0;
                        if annual_rent > 0.01 {
                            let percent = (dollars / annual_rent) * 100.0;
                            drop(data_read);
                            let mut data = rental_data.write();
                            data.rent_increase_rate = percent;
                        }
                    },
                    tooltip: "Expected annual rent increase (e.g., 4%)",
                    show_first_year_label: true,
                    percent_min: Some(0.0),
                    percent_max: Some(50.0),
                    percent_max_exclusive: true,
                    dollar_min: Some(0.0),
                    dollar_max: Some(rental_data.read().monthly_rent * 12.0 * 0.50),
                    dollar_max_exclusive: true,
                }

                // Security Deposit
                InputField {
                    label: "Security Deposit ($)",
                    value: rental_data.read().security_deposit,
                    onchange: move |v| {
                        let mut data = rental_data.write();
                        data.security_deposit = v;
                    },
                    tooltip: "Upfront security deposit (typically 1 month's rent)",
                    min: Some(0.0),
                }

                // Broker's fee, with its amount once it's on
                div { class: "space-y-3 border-t border-line pt-4 sm:col-span-2 lg:col-span-1",
                    SwitchField {
                        label: "Broker's Fee",
                        description: "Common in NYC and some other markets",
                        checked: rental_data.read().enable_broker_fee,
                        ontoggle: move |_| {
                            let mut data = rental_data.write();
                            data.enable_broker_fee = !data.enable_broker_fee;
                        },
                    }
                    if rental_data.read().enable_broker_fee {
                        div { class: "well",
                            DualInputField {
                                label: "Broker Fee",
                                percent_value: rental_data.read().broker_fee_percent,
                                dollar_value: {
                                    let data = rental_data.read();
                                    data.monthly_rent * 12.0 * data.broker_fee_percent / 100.0
                                },
                                on_percent_change: move |v| {
                                    let mut data = rental_data.write();
                                    data.broker_fee_percent = v;
                                },
                                on_dollar_change: move |dollars| {
                                    let data_read = rental_data.read();
                                    let annual_rent = data_read.monthly_rent * 12.0;
                                    if annual_rent > 0.01 {
                                        let percent = (dollars / annual_rent) * 100.0;
                                        drop(data_read);
                                        let mut data = rental_data.write();
                                        data.broker_fee_percent = percent;
                                    }
                                },
                                tooltip: "Broker's fee as percentage of annual rent (e.g., 15%)",
                                show_first_year_label: false,
                                percent_min: Some(0.0),
                                percent_max: Some(100.0),
                                dollar_min: Some(0.0),
                                dollar_max: Some(rental_data.read().monthly_rent * 12.0),
                            }
                        }
                    }
                }
            }
        }
    }
}
