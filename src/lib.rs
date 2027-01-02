//! An island of foragers that evolve and learn.

pub mod agent;
pub mod attack;
pub mod brain;
pub mod columns;
pub mod constants;
pub mod evolution;
pub mod goals;
pub mod planner;
pub mod rng;
pub mod settings;
pub mod simulation;
pub mod training;
pub mod web;
pub mod world;

/// Only the browser's engine has a single thread.
#[cfg_attr(not(test), allow(dead_code))]
mod heap;
#[cfg(target_arch = "wasm32")]
#[global_allocator]
static HEAP: heap::Heap = heap::Heap::new();
#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static HEAPS: heap::Heaps = heap::Heaps;

// The tests in tests/ belong to the same program as those beside the code: it is compiled once and not once
// for every file, and all of them share the cores.
#[cfg(test)]
extern crate self as isosim_engine;
#[cfg(test)]
#[path = "../tests/all.rs"]
mod all;
