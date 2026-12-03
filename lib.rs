//! silksong-presets-2026 weights table (build 3vjh-5cd673).

pub const BUILD: &str = "3vjh-5cd673";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 6),
    ("misc", 2),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// page-3vjh-5cd673
