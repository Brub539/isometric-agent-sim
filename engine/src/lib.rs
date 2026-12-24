//! isosim_engine: the world, the brains and their evolution, compiled. `python.rs` opens it to Python,
//! `web.rs` to the browser.

mod agent;
mod columns;
mod constants;
mod evolution;
mod learning;
mod recording;
mod rng;
mod settings;
mod simulation;
mod world;

#[cfg(feature = "python")]
mod python;
#[cfg(target_arch = "wasm32")]
mod web;
