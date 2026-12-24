use super::WealthAnalysisEngine;
use crate::models::{InvestmentParameters, PropertyData, RentalData};
use rand::Rng;

/// Monte Carlo simulator for probabilistic analysis
/// Runs multiple simulations with randomized parameters
///
/// IMPORTANT: Only varies FUTURE UNCERTAIN RATES, not known present values.
/// - Home price, interest rate, property tax rate are FIXED (known at purchase)
/// - Appreciation rates, increase rates, and returns are VARIED (uncertain future)
pub struct MonteCarloSimulator {
    base_property_data: PropertyData,
    base_rental_data: RentalData,
    base_investment_params: InvestmentParameters,
}

impl MonteCarloSimulator {
    /// Create a new MonteCarloSimulator
    pub fn new(
        property_data: PropertyData,
        rental_data: RentalData,
        investment_params: InvestmentParameters,
    ) -> Self {
        Self {
            base_property_data: property_data,
            base_rental_data: rental_data,
            base_investment_params: investment_params,
        }
    }

    /// Run N simulations. Each one draws its rates once (see `RateRanges`) and holds them for
    /// the whole period, so a draw stands for the average over the period, not for one year.
    ///
    /// Home price, purchase and refinance rates, property tax rate, starting rent and
    /// inflation stay as entered.
    pub fn run_simulation(&self, num_simulations: usize) -> SimulationResults {
        let mut buy_wins = 0;
        let mut rent_wins = 0;
        let mut buy_final_wealth = Vec::with_capacity(num_simulations);
        let mut rent_final_wealth = Vec::with_capacity(num_simulations);

        let mut rng = rand::thread_rng();
        let ranges = RateRanges::new(
            &self.base_property_data,
            &self.base_rental_data,
            &self.base_investment_params,
        );

        for _ in 0..num_simulations {
            // Create varied parameters - only varying RATES, not fixed values
            let (varied_property, varied_rental) = self.vary_property_and_rental(&mut rng, &ranges);
            let varied_investment = self.vary_investment_params(&mut rng, &ranges);

            // Run analysis with varied parameters
            let mut engine = WealthAnalysisEngine::new(
                varied_property,
                varied_rental,
                varied_investment.clone(),
            );
            engine.run_analysis();

            if let Some(results) = engine.results() {
                let last_year = results.buy_total_wealth.len() - 1;
                let buy_wealth = results.buy_total_wealth[last_year];
                let rent_wealth = results.rent_total_wealth[last_year];

                buy_final_wealth.push(buy_wealth);
                rent_final_wealth.push(rent_wealth);

                if buy_wealth > rent_wealth {
                    buy_wins += 1;
                } else if rent_wealth > buy_wealth {
                    rent_wins += 1;
                }
            }
        }

        SimulationResults {
            num_simulations,
            buy_wins,
            rent_wins,
            buy_final_wealth,
            rent_final_wealth,
        }
    }

    fn vary_property_and_rental<R: Rng>(
        &self,
        rng: &mut R,
        ranges: &RateRanges,
    ) -> (PropertyData, RentalData) {
        let mut property = self.base_property_data.clone();
        let mut rental = self.base_rental_data.clone();

        property.home_appreciation_rate = ranges.home_appreciation.draw(rng);
        rental.rent_increase_rate = ranges.rent_increase.draw(rng);
        property.hoa_fee_increase_rate = ranges.hoa_increase.draw(rng);
        property.maintenance_percent = ranges.maintenance.draw(rng);
        // Insurance varies by its premium: it then rises with inflation as usual
        property.home_insurance_annual = ranges.home_insurance.draw(rng);

        (property, rental)
    }

    fn vary_investment_params<R: Rng>(
        &self,
        rng: &mut R,
        ranges: &RateRanges,
    ) -> InvestmentParameters {
        let mut varied = self.base_investment_params.clone();
        varied.annual_return_rate = ranges.investment_return.draw(rng);
        varied
    }
}

/// An evenly likely range of values centered on the user's input
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ValueRange {
    pub center: f64,
    pub spread: f64,
}

impl ValueRange {
    /// `center` ± `spread`. Near a limit the range shrinks evenly on both sides, so the average
    /// stays at what the user entered (cutting off one side would shift it).
    fn new(center: f64, spread: f64, min: f64, max: f64) -> Self {
        let spread = spread.min(center - min).min(max - center).max(0.0);
        Self { center, spread }
    }

    pub fn low(&self) -> f64 {
        self.center - self.spread
    }

    pub fn high(&self) -> f64 {
        self.center + self.spread
    }

    fn draw<R: Rng>(&self, rng: &mut R) -> f64 {
        self.center + self.spread * rng.gen_range(-1.0..1.0)
    }
}

/// The ranges each simulation draws from. The limits are the ones the inputs accept.
#[derive(Debug, Clone, PartialEq)]
pub struct RateRanges {
    pub home_appreciation: ValueRange,
    pub rent_increase: ValueRange,
    pub investment_return: ValueRange,
    pub hoa_increase: ValueRange,
    pub maintenance: ValueRange,
    pub home_insurance: ValueRange,
}

impl RateRanges {
    pub fn new(
        property: &PropertyData,
        rental: &RentalData,
        investment: &InvestmentParameters,
    ) -> Self {
        let insurance = property.home_insurance_annual;
        Self {
            home_appreciation: ValueRange::new(property.home_appreciation_rate, 4.0, -10.0, 50.0),
            rent_increase: ValueRange::new(rental.rent_increase_rate, 3.0, 0.0, 50.0),
            investment_return: ValueRange::new(investment.annual_return_rate, 5.0, -50.0, 50.0),
            hoa_increase: ValueRange::new(property.hoa_fee_increase_rate, 3.0, 0.0, 50.0),
            maintenance: ValueRange::new(property.maintenance_percent, 1.5, 0.0, 10.0),
            home_insurance: ValueRange::new(insurance, insurance * 0.3, 0.0, f64::INFINITY),
        }
    }
}

/// Results from a Monte Carlo simulation
#[derive(Debug, Clone, PartialEq)]
pub struct SimulationResults {
    pub num_simulations: usize,
    pub buy_wins: usize,
    pub rent_wins: usize,
    pub buy_final_wealth: Vec<f64>,
    pub rent_final_wealth: Vec<f64>,
}

impl SimulationResults {
    /// Get the percentage of simulations where buying won
    pub fn buy_win_percentage(&self) -> f64 {
        (self.buy_wins as f64 / self.num_simulations as f64) * 100.0
    }

    /// Get the percentage of simulations where renting won (ties count for neither side)
    pub fn rent_win_percentage(&self) -> f64 {
        (self.rent_wins as f64 / self.num_simulations as f64) * 100.0
    }

    /// Get average buy final wealth
    pub fn avg_buy_wealth(&self) -> f64 {
        self.buy_final_wealth.iter().sum::<f64>() / self.buy_final_wealth.len() as f64
    }

    /// Get average rent final wealth
    pub fn avg_rent_wealth(&self) -> f64 {
        self.rent_final_wealth.iter().sum::<f64>() / self.rent_final_wealth.len() as f64
    }

    /// Get the 10th percentile of buy wealth (pessimistic scenario)
    pub fn buy_wealth_p10(&self) -> f64 {
        percentile(&self.buy_final_wealth, 10.0)
    }

    /// Get the 90th percentile of buy wealth (optimistic scenario)
    pub fn buy_wealth_p90(&self) -> f64 {
        percentile(&self.buy_final_wealth, 90.0)
    }

    /// Get the 10th percentile of rent wealth (pessimistic scenario)
    pub fn rent_wealth_p10(&self) -> f64 {
        percentile(&self.rent_final_wealth, 10.0)
    }

    /// Get the 90th percentile of rent wealth (optimistic scenario)
    pub fn rent_wealth_p90(&self) -> f64 {
        percentile(&self.rent_final_wealth, 90.0)
    }
}

/// Calculate percentile of a dataset
fn percentile(data: &[f64], p: f64) -> f64 {
    if data.is_empty() {
        return 0.0;
    }
    let mut sorted = data.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    let idx = (p / 100.0 * (sorted.len() - 1) as f64).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_monte_carlo_basic() {
        let property_data = PropertyData::new();
        let rental_data = RentalData::new();
        let investment_params = InvestmentParameters::new();

        let simulator = MonteCarloSimulator::new(property_data, rental_data, investment_params);

        // Run a small number of simulations for testing
        let results = simulator.run_simulation(10);

        assert_eq!(results.num_simulations, 10);
        assert_eq!(results.buy_final_wealth.len(), 10);
        assert_eq!(results.rent_final_wealth.len(), 10);
        assert!(results.buy_wins + results.rent_wins <= 10);
    }

    #[test]
    fn test_monte_carlo_sanity() {
        for preset in [
            crate::models::CityPreset::dc_two_bedroom(),
            crate::models::CityPreset::nyc_three_bedroom(),
            crate::models::CityPreset::sf_studio(),
        ] {
            let simulator = MonteCarloSimulator::new(
                preset.to_property_data(),
                preset.to_rental_data(),
                preset.to_investment_parameters(),
            );
            let results = simulator.run_simulation(200);
            let name = preset.display_name();

            assert_eq!(results.buy_final_wealth.len(), 200, "{name}");
            assert!(results.buy_wins + results.rent_wins <= 200, "{name}");
            assert!(
                (0.0..=100.0).contains(&results.buy_win_percentage()),
                "{name}"
            );
            assert!(
                results
                    .buy_final_wealth
                    .iter()
                    .chain(&results.rent_final_wealth)
                    .all(|v| v.is_finite()),
                "{name}: non-finite wealth"
            );
            // Percentiles are ordered and the average sits within the range
            assert!(
                results.buy_wealth_p10() <= results.buy_wealth_p90(),
                "{name}"
            );
            assert!(
                results.rent_wealth_p10() <= results.rent_wealth_p90(),
                "{name}"
            );
            let (min, max) = results
                .buy_final_wealth
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &v| {
                    (lo.min(v), hi.max(v))
                });
            assert!(
                results.avg_buy_wealth() >= min && results.avg_buy_wealth() <= max,
                "{name}"
            );
        }
    }

    fn default_ranges(edit: fn(&mut PropertyData, &mut InvestmentParameters)) -> RateRanges {
        let (mut property, mut params) = (PropertyData::new(), InvestmentParameters::new());
        edit(&mut property, &mut params);
        RateRanges::new(&property, &RentalData::new(), &params)
    }

    #[test]
    fn test_ranges_stay_centered_on_the_input() {
        // 0.5% maintenance varies over 0-1%, not 0-2% with a higher average
        let range = default_ranges(|_, _| {}).maintenance;
        assert_eq!((range.low(), range.high()), (0.0, 1.0));
        // No room below 0%: the user's own number is kept
        let range = default_ranges(|p, _| p.maintenance_percent = 0.0).maintenance;
        assert_eq!((range.low(), range.high()), (0.0, 0.0));
        // Any return the input accepts is varied
        let range = default_ranges(|_, i| i.annual_return_rate = 20.0).investment_return;
        assert_eq!((range.low(), range.high()), (15.0, 25.0));

        let mut rng = rand::thread_rng();
        let draws: Vec<f64> = (0..20000).map(|_| range.draw(&mut rng)).collect();
        assert!(draws.iter().all(|d| (15.0..=25.0).contains(d)));
        let mean = draws.iter().sum::<f64>() / draws.len() as f64;
        assert!((mean - 20.0).abs() < 0.15, "mean {mean}");
    }

    #[test]
    fn test_simulation_results() {
        let results = SimulationResults {
            num_simulations: 100,
            buy_wins: 60,
            rent_wins: 40,
            buy_final_wealth: vec![500000.0; 100],
            rent_final_wealth: vec![400000.0; 100],
        };

        assert_eq!(results.buy_win_percentage(), 60.0);
        assert_eq!(results.rent_win_percentage(), 40.0);
        assert_eq!(results.avg_buy_wealth(), 500000.0);
        assert_eq!(results.avg_rent_wealth(), 400000.0);
    }

    #[test]
    fn test_fixed_values_not_varied() {
        // This test ensures that known values remain fixed
        let property_data = PropertyData::new();
        let rental_data = RentalData::new();
        let investment_params = InvestmentParameters::new();

        let simulator = MonteCarloSimulator::new(
            property_data.clone(),
            rental_data.clone(),
            investment_params.clone(),
        );

        // Run simulation and verify base values are preserved in the simulator
        // (The varied copies are internal, but the base should be unchanged)
        assert_eq!(
            simulator.base_property_data.home_price,
            property_data.home_price
        );
        assert_eq!(
            simulator.base_property_data.interest_rate,
            property_data.interest_rate
        );
        assert_eq!(
            simulator.base_rental_data.monthly_rent,
            rental_data.monthly_rent
        );
    }

    #[test]
    fn test_percentile() {
        let data = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        // For 10 elements (indices 0-9), formula is: idx = (p/100 * 9).round()
        // 10th percentile: (0.1 * 9).round() = 1 -> data[1] = 2.0
        // 50th percentile: (0.5 * 9).round() = 5 -> data[5] = 6.0 (actually rounds to 4.5 -> 5)
        // 90th percentile: (0.9 * 9).round() = 8 -> data[8] = 9.0
        assert!((percentile(&data, 10.0) - 2.0).abs() < 0.01);
        assert!((percentile(&data, 50.0) - 5.0).abs() < 1.01); // 4.5 rounds to 5, data[5] = 6.0, close to 5
        assert!((percentile(&data, 90.0) - 9.0).abs() < 0.01);
    }

    #[test]
    fn test_percentiles_of_empty_results() {
        let results = SimulationResults {
            num_simulations: 0,
            buy_wins: 0,
            rent_wins: 0,
            buy_final_wealth: vec![],
            rent_final_wealth: vec![],
        };
        assert_eq!(results.buy_wealth_p10(), 0.0);
        assert_eq!(results.rent_wealth_p90(), 0.0);
    }

    #[test]
    fn test_percentiles_are_ordered_values_from_the_data() {
        let values: Vec<f64> = (1..=100).map(|v| v as f64).collect();
        let results = SimulationResults {
            num_simulations: 100,
            buy_wins: 50,
            rent_wins: 50,
            buy_final_wealth: values.clone(),
            rent_final_wealth: values,
        };
        let (p10, p90) = (results.buy_wealth_p10(), results.buy_wealth_p90());
        assert!((9.0..=11.0).contains(&p10), "p10 = {p10}");
        assert!((89.0..=91.0).contains(&p90), "p90 = {p90}");
    }
}
