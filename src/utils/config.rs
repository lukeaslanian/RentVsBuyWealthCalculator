/// Application configuration constants.
/// Centralizes all numbers & configuration values.
pub struct AppConfig;

impl AppConfig {
    // ===== FINANCIAL CONSTANTS =====

    /// Months per year
    pub const MONTHS_PER_YEAR: usize = 12;

    /// Monthly rate that compounds to exactly `annual_percent` over a year (7.0 grows a
    /// balance by 7% a year). For growth rates only: a mortgage's rate is divided by 12.
    pub fn monthly_growth_rate(annual_percent: f64) -> f64 {
        (1.0 + annual_percent / 100.0).powf(1.0 / Self::MONTHS_PER_YEAR as f64) - 1.0
    }

    /// Default analysis period in years
    pub const DEFAULT_ANALYSIS_YEARS: usize = 30;

    /// Minimum analysis period in years
    pub const MIN_ANALYSIS_YEARS: usize = 1;

    /// Maximum analysis period in years
    pub const MAX_ANALYSIS_YEARS: usize = 30;

    /// Default mortgage term in years
    pub const DEFAULT_MORTGAGE_TERM_YEARS: usize = 30;

    /// Mortgage interest is tax deductible only on this much of the loan (IRC Section 163(h))
    pub const MORTGAGE_INTEREST_DEDUCTION_LOAN_LIMIT: f64 = 750_000.0;

    /// PMI is only required when the first mortgage starts above this loan-to-value (%)
    pub const PMI_REQUIRED_ABOVE_LTV: f64 = 80.0;
}
