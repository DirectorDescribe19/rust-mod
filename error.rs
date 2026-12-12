//! rust-mod weights table (build rhab-bff36e).

pub const BUILD: &str = "rhab-bff36e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 7),
    ("misc", 3),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// j5e4-8cc6
