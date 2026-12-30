// Colors are CSS variables set in assets/input.css, once for each theme, so a class like
// "bg-surface" is right in both light and dark mode.
const color = (name) => `rgb(var(--${name}) / <alpha-value>)`;

/** @type {import('tailwindcss').Config} */
module.exports = {
    content: ["./src/**/*.rs", "./index.html"],
    darkMode: "class",
    theme: {
        extend: {
            fontFamily: {
                sans: ["Figtree", "system-ui", "sans-serif"],
                // The title and the headline numbers
                display: ["Fraunces", "Georgia", "serif"],
            },
            // Small text is one step larger than Tailwind's, for reading on phones
            fontSize: {
                xs: ["0.8125rem", "1.25rem"],
                sm: ["0.9375rem", "1.375rem"],
            },
            colors: {
                page: color("page"),
                surface: color("surface"), // cards and the header
                raised: color("raised"), // inputs and quiet buttons
                line: color("line"), // borders
                ink: color("ink"), // main text
                muted: color("muted"), // secondary text
                faint: color("faint"), // hints
                accent: color("accent"), // main buttons and the selected tab
                "on-accent": color("on-accent"),
                // Buying is always blue and renting always orange, in cards, tables and charts
                buy: color("buy"),
                rent: color("rent"),
                danger: color("danger"), // invalid inputs
            },
        },
    },
    plugins: [],
};
