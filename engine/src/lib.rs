//! isosim_engine: the simulation and the training loop, compiled.

mod agent;
mod evolution;
mod python;
mod rng;
mod settings;
mod simulation;
mod world;

use pyo3::prelude::*;

#[pyfunction]
fn seed_rng(seed: u64) -> (i64, i64) {
    let r = rng::Rng::from_seed(seed);
    (r.0, r.1)
}

#[pymodule]
fn isosim_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<python::PyWorld>()?;
    m.add_function(wrap_pyfunction!(seed_rng, m)?)?;
    m.add("OBS_SIZE", settings::OBS)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
