#![forbid(unsafe_code)]

// Module declarations
pub mod calculators;
pub mod components;
pub mod models;
pub mod utils;

// Re-export the main App component
pub use components::App;
