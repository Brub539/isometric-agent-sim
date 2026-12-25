//! Animals that live beside people.

/// Biomass a grown grazer eats in a tick from a plant that is as well tended as can be. Its grazing
/// on full grass is worth about as much [chosen].
pub const BROWSING: f64 = 0.012;
/// Tiles from which a hungry grazer is drawn to a garden, and ticks between two looks around.
pub const SMELLS: f64 = 5.0;
pub const LOOKS_EVERY: i32 = 8;
/// Leaves times care from which a plant is worth the way.
pub const TENDER: f64 = 0.2;
