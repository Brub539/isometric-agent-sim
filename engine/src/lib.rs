//! isosim_engine: the simulation and the training loop, compiled.

mod agent;
mod evolution;
mod learning;
mod python;
mod rng;
mod settings;
mod simulation;
mod world;

use pyo3::prelude::*;

#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn probe(py: Python, set: python::SettingsTuple, worlds: usize, ticks: usize, every: usize, on: bool, gamma: f32, lambda: f32, alpha: f32, entropy: f32, rate: f64, size: f32, seed: u64) -> PyResult<Vec<[f64; 6]>> {
    let set = python::settings(set)?;
    let cfg = learning::brain::Learn { on, gamma, lambda, alpha, entropy };
    Ok(py.detach(|| learning::probe::run(set, worlds, ticks, every, cfg, rate, size, seed)))
}

#[pyfunction]
fn seed_rng(seed: u64) -> (i64, i64) {
    let r = rng::Rng::from_seed(seed);
    (r.0, r.1)
}

#[pymodule]
fn isosim_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<python::PyWorld>()?;
    m.add_function(wrap_pyfunction!(seed_rng, m)?)?;
    m.add_function(wrap_pyfunction!(probe, m)?)?;
    m.add("OBS_SIZE", settings::OBS)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
