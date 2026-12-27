## To Buy Or Not To Buy: A Comprehensive Rent vs Buy Calculator with Ample Analytics

An interactive financial calculator comparing the long-term wealth outcomes of buying vs. renting a home over 30 years (or a time period of your choice), built with Rust and Dioxus for WebAssembly deployment. 

Unlike most Rent vs. Buy Calculators that I am aware of, this app assumes that the renter invests what they _would have spent_ on a down payment and closing costs into index funds or other investments. It also differs from most Rent vs. Buy calculators in that it assumes that each month, the hypothetical person who has lower monthly costs (than they would have had they chosen the other modality) invests the amount they 'saved' that month. These changes make the calculator fairer to (at least financially savvy) renters and make it more of a hypothetical "wealth" calculator than just a cost comparison calculator. 

I also added a [Monte Carlo](https://en.wikipedia.org/wiki/Monte_Carlo_method) feature I haven't ever seen in a Rent vs. Buy calculator before that accounts for some of the randomness that could exist in real life variations of our hypothetical renter and buyer. The result is a % and a "X out of Y times" result of which modality was better in our simulation.

I built this app after completing a Java & Swing version for one of my Harvard Extension School Courses, as I wanted to make a much more modern and web-friendly (or in this case due to Dioxus' strengths, an almost platform-agnostic) version of my app!

## Screenshots

Input Panel:
<img width="1904" height="926" alt="image" src="https://github.com/user-attachments/assets/0adbe7c1-6112-4a3f-91a7-87365a9ca366" />

Results Panel:
<img width="1340" height="929" alt="image" src="https://github.com/user-attachments/assets/1f18695c-1461-410c-bb47-d7f64c0e6cc1" />

Monte Carlo Panel:
<img width="1047" height="932" alt="image" src="https://github.com/user-attachments/assets/3c996702-413c-4d24-9409-3dd8c42435c0" />

## Features

- Complete buy vs. rent financial analysis over whatever time period you choose (defaults to 30 years)
- **Live mortgage rate fetching** from FRED API (optional, with fallback to defaults)
- Real-time input validation with visual feedback and smart formatting
  - Dollar amounts display with commas and $ symbol (e.g., $575,000.00)
  - Percentages auto-format with % symbol (e.g., 5.99%)
- 16 city presets (Washington DC, Boston, NYC (Manhattan), San Francisco x 4 bedroom sizes), updated November 2026
- US Tax Benefits calculation (mortgage interest and property tax deductions, **enabled by default**)
- Optional add-ons: NYC-style broker's fee for renters, and DC's [Home Purchase Assistance Program (HPAP)](https://dhcd.dc.gov/page/hpap-eligibility-how-apply-and-program-details) for buyers. HPAP is a 0% second loan. Your household size and income set your tier from the DHCD FY26 table (maximum amount and repayment terms), and you must contribute $500 or half your savings above $3,000. HPAP covers the rest of the down payment up to your tier limit, plus up to $4,000 of closing costs. Repayment is either nothing until you sell (up to 80% MFI) or no payments for 5 years, then 40-year payments (81-110% MFI). The remaining balance is repaid at sale. If you model a refinance, HPAP stays in place by default, since DHCD can approve that when no equity is taken out; you can also roll it into the new loan or pay it off.
- Monte Carlo simulations for probabilistic analysis over the time period
- Interactive charts showing wealth accumulation with tooltips
- Year-by-year data breakdown table
- Responsive design with Tailwind CSS
- Dark mode support with a nice ristretto-monokai-esque colorway

## Tax Benefits

The calculator includes US tax benefit calculations following current tax law, **enabled by default**:

- **Standard Deduction**: $16,100 (single) / $32,200 (married filing jointly) in 2026, rising each year with your inflation rate
- **SALT Cap**: State/local income tax and property tax share one cap: $40,400 in 2026, rising 1%/yr through 2029, then back to $10,000 in 2030. Above ~$505k of income the cap shrinks by 30% of the excess, never below $10,000. Household income and state income tax rate are inputs.
- **Incremental Benefit**: The buyer is only credited with deductions that come from owning. State income tax or other deductions a renter would also itemize don't count.
- **Mortgage Interest**: Fully deductible for loans up to $750,000; on larger loans, only the interest on the first $750,000 counts
- **PMI**: Deductible like mortgage interest, phasing out between $100,000 and $109,000 of income
- **Itemized vs Standard**: Only provides benefit when itemized deductions exceed standard deduction
- **HOA Fees**: Generally NOT deductible (default: 0%) unless you have a home office

This reflects the 2017 Tax Cuts and Jobs Act (TCJA) as extended and modified by the One Big Beautiful Bill Act (July 2025).

### Capital Gains

Total wealth is measured as if everything were sold and cashed out that year:

- **Investment portfolios** (buyer's and renter's): gains above what was contributed are taxed at the capital gains rate you set (15% federal plus the state and city rate; the default is DC's 23.5%, and each city preset sets its own).
- **Home sale**: profit above purchase price and closing costs is tax-free up to $250k (single) / $500k (joint) after 2 years of ownership. Anything above that is taxed at the same rate.

## Live Mortgage Rates

The app fetches current 30-year fixed mortgage rates from the [Federal Reserve Economic Data (FRED)](https://fred.stlouisfed.org/) API at build time. 
It also rebuilds weekly to get refreshed rates and avoid CORS related issues that arise when trying to call directly instead (updates to the FRED data itself are released approx. weekly anyways).

### For Local Development (Optional)

To use the current rate locally:

1. Get a free API key from https://fred.stlouisfed.org/docs/api/api_key.html
2. Set the environment variable before building:
   ```bash
   export FRED_API_KEY=your_api_key_here
   dx serve
   ```

Without the API key, the build uses a fallback rate of 7.15% (the Freddie Mac average on December 17, 2026). The key is read only at build time and never included in the app.

### For GitHub Pages Deployment

The GitHub Actions workflow passes the `FRED_API_KEY` repository secret to the build:

1. Go to your repo's Settings → Secrets and variables → Actions (or run `gh secret set FRED_API_KEY`)
2. Add a repository secret named `FRED_API_KEY`
3. The next deployment (and the weekly scheduled rebuild) will use the latest rate

## Prerequisites

1. **Install Rust**: https://rustup.rs/
2. **Install wasm32 target**:
   ```bash
   rustup target add wasm32-unknown-unknown
   ```
3. **Install Dioxus CLI**:
   ```bash
   cargo install dioxus-cli
   ```
4. **Install Node.js** (https://nodejs.org/), then the Tailwind CSS build tool. Run this once in the project folder; builds and tests fail without it:
   ```bash
   npm install
   ```

## Development

### Run Development Server
```bash
dx serve
```

The app will be available at `http://localhost:8080`

### Build for Production
```bash
dx build --release
```

Output will be in `target/dx/rent-vs-buy-calculator/release/web/public/`.

## Project Structure

```
├── Cargo.toml                  # Dependencies and configuration
├── build.rs                    # Build script (fetches FRED mortgage rates)
├── Dioxus.toml                 # Dioxus CLI configuration
├── index.html                  # HTML template
├── src/
│   ├── main.rs                 # Entry point
│   ├── lib.rs                  # Library root
│   ├── models/                 # Data models
│   │   ├── property_data.rs    # Buy parameters (includes tax settings, default rates)
│   │   ├── rental_data.rs      # Rent parameters
│   │   ├── investment_params.rs
│   │   ├── financial_results.rs
│   │   └── city_preset.rs      # 16 city presets
│   ├── calculators/            # Financial calculation engines
│   │   ├── mortgage_calculator.rs
│   │   ├── loan_schedule.rs
│   │   ├── wealth_analysis_engine.rs
│   │   ├── breakeven_analyzer.rs
│   │   └── monte_carlo_simulator.rs
│   ├── components/             # Dioxus UI components
│   │   ├── app.rs
│   │   ├── input/              # Input panels (with smart formatting)
│   │   │   ├── city_selection_panel.rs
│   │   │   ├── buying_panel.rs
│   │   │   ├── rental_panel.rs
│   │   │   ├── shared_params_panel.rs
│   │   │   └── dual_input_field.rs
│   │   ├── results/            # Results display
│   │   └── monte_carlo_panel.rs
│   └── utils/                  # Utilities
│       ├── config.rs
│       └── currency_formatter.rs
└── .github/workflows/
    └── deploy.yml              # GitHub Actions
```

## Tech Stack

- **Dioxus**: React-like framework for Rust
- **WebAssembly**: Compile to WASM for browser execution
- **Charming**: Rust charting library based on Apache EChart
- **Tailwind CSS**: Utility-first CSS framework
- **Serde**: Serialization/deserialization

## Testing

Run all tests (after `npm install`):
```bash
cargo test
```

## Deployment

The built application is a static site that can be deployed to GitHub Pages, Netlify, Vercel or other static hosting services.

To do so, deploy the contents of the build output directory (see [Build for Production](#build-for-production)).

### GitHub Pages

This repo includes a GitHub Actions workflow (`.github/workflows/deploy.yml`) that automatically builds and deploys to GitHub Pages on push to `main`, if the tests pass. The weekly mortgage rate update skips the tests and rebuilds the last version that passed them, so a failing test never blocks a new rate.

**For live mortgage rates:** Add the `FRED_API_KEY` secret to your repository (see [Live Mortgage Rates](#live-mortgage-rates) section above).

## License

MIT License - Luke Aslanian
