//! tool-vrchat-2026 weights table (build kcm7-c3c8f4).

pub const BUILD: &str = "kcm7-c3c8f4";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 3),
    ("misc", 4),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 8qnu-73eb
