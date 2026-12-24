//! isosim_engine: the world, the brains and their evolution, compiled. `python.rs` opens it to Python,
//! `web.rs` to the browser.

// The browser needs neither the hand-written minds nor the training.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

mod agent;
mod columns;
mod constants;
mod controllers;
mod evolution;
mod learning;
mod recording;
mod rng;
mod settings;
mod simulation;
#[cfg(test)]
mod tests;
mod world;

#[cfg(feature = "python")]
mod python;
#[cfg(target_arch = "wasm32")]
mod web;
