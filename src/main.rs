#![forbid(unsafe_code)]

use dioxus::launch;
use rent_vs_buy_calculator::App;

fn main() {
    // Launch the web app
    launch(App);
}
