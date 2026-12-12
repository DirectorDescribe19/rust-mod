//! rust-mod weights table (build rhab-bff36e).

pub const BUILD: &str = "rhab-bff36e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 9),
    ("utils", 6),
    ("misc", 7),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// abkm-2c9f
