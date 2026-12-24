//! isosim_engine: the simulation and the learning, compiled.

mod agent;
mod constants;
mod evolution;
mod learning;
mod python;
mod rng;
mod settings;
mod simulation;
mod world;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

#[pyfunction]
fn seed_rng(seed: u64) -> (i64, i64) {
    let r = rng::Rng::from_seed(seed);
    (r.0, r.1)
}

/// Lives, survivors, ticks lived, children and generations; see learning/trial.rs.
#[pyfunction]
fn trial<'py>(
    py: Python<'py>, set: python::SettingsTuple, seeds: Vec<u64>, minds: Vec<learning::trial::Mind>, founders: Vec<u8>,
    ticks: usize, every: usize,
) -> PyResult<Bound<'py, PyDict>> {
    let set = python::settings(set)?;
    if founders.len() > set.slots || founders.iter().any(|&t| t as usize >= minds.len()) {
        return Err(PyValueError::new_err("every founder needs a slot and a mind"));
    }
    let o = py.detach(|| learning::trial::run(set, &seeds, &minds, &founders, ticks, every));
    let d = PyDict::new(py);
    d.set_item("lives", o.lives)?;
    d.set_item("alive", o.alive)?;
    d.set_item("lived", o.lived)?;
    d.set_item("children", o.children)?;
    d.set_item("generation", o.generation)?;
    Ok(d)
}

#[pymodule]
fn isosim_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<python::PyWorld>()?;
    m.add_class::<python::PyNursery>()?;
    m.add("GENOME", learning::genome::GENES)?;
    m.add("WEIGHTS", learning::mind::Mind::WEIGHTS)?;
    m.add_function(wrap_pyfunction!(seed_rng, m)?)?;
    m.add_function(wrap_pyfunction!(trial, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
