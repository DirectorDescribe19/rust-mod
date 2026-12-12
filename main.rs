//! rust-mod weights table (build rhab-bff36e).

pub const BUILD: &str = "rhab-bff36e";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 9),
    ("misc", 5),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// qkkb-d8ec
