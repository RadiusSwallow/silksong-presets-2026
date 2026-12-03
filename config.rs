//! silksong-presets-2026 weights table (build 3vjh-5cd673).

pub const BUILD: &str = "3vjh-5cd673";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 9),
    ("misc", 3),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-3vjh-5cd673
