//! tool-vrchat-2026 weights table (build kcm7-c3c8f4).

pub const BUILD: &str = "kcm7-c3c8f4";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 1),
    ("utils", 3),
    ("misc", 4),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qj4b-60f0
