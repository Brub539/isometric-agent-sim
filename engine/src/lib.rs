//! An island of foragers that evolve and learn.

pub mod agent;
pub mod brain;
pub mod columns;
pub mod constants;
pub mod controllers;
pub mod evolution;
pub mod rng;
pub mod settings;
pub mod simulation;
pub mod training;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod world;
