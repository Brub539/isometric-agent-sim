//! An island of foragers that evolve and learn.

pub mod agent;
pub mod brain;
pub mod columns;
pub mod constants;
pub mod evolution;
pub mod planner;
pub mod rng;
pub mod settings;
pub mod simulation;
pub mod training;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod world;

/// Only the browser's engine has a single thread.
#[cfg(any(test, target_arch = "wasm32"))]
mod heap;
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static HEAP: heap::Heap = heap::Heap::new();
