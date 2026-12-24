//! The door to Python: one world at a time, for the app and for the parity tests.

use numpy::{IntoPyArray, PyArray1, PyArray2, PyArrayMethods, PyReadonlyArray1};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::settings::*;
use crate::simulation::World;

/// Must match `rust_settings` in isosim/simulation.py.
pub type SettingsTuple = (usize, usize, usize, usize, f64, u8, u8, u8, u8, u8, u8, u8);

pub fn settings(t: SettingsTuple) -> PyResult<Settings> {
    let (w, h, slots, food, regrow, births, sun, genetic, social, selection, crossover, mutation) = t;
    if w < MIN_SIZE || h < MIN_SIZE || slots == 0 || food > i16::MAX as usize || !(regrow >= 0.0 && regrow.is_finite()) {
        return Err(PyValueError::new_err("impossible settings; build them with isosim.settings.Settings"));
    }
    Ok(Settings {
        w, h, slots, food, regrow, births: births > 0, sun: sun > 0, genetic: genetic > 0, social: social > 0,
        selection, crossover, mutation,
    })
}

pub fn unpack(bits: &Bits, out: &mut [f32]) {
    out.iter_mut().enumerate().for_each(|(j, o)| *o = (bits[j / 64] >> (j % 64) & 1) as f32);
}

pub fn pack(row: &[f32]) -> Bits {
    let mut bits = Bits::default();
    row.iter().enumerate().filter(|(_, &v)| v != 0.0).for_each(|(j, _)| bits[j / 64] |= 1 << (j % 64));
    bits
}

trait Whole: Copy {
    fn whole(self) -> i64;
}
macro_rules! whole {
    ($($t:ty),*) => { $(impl Whole for $t { fn whole(self) -> i64 { self as i64 } })* };
}
whole!(i8, u8, i16, i32, u32, i64, bool);

fn ints<'py, T: Whole>(py: Python<'py>, v: &[T]) -> Bound<'py, PyArray1<i64>> {
    v.iter().map(|&x| x.whole()).collect::<Vec<_>>().into_pyarray(py)
}

#[pyclass(name = "World")]
pub struct PyWorld(World);

#[pymethods]
impl PyWorld {
    #[new]
    fn new(seed: u64, set: SettingsTuple, founders: PyReadonlyArray1<u8>) -> PyResult<Self> {
        let set = settings(set)?;
        let founders = founders.as_slice()?;
        if founders.len() > set.slots {
            return Err(PyValueError::new_err("more founders than slots"));
        }
        Ok(PyWorld(World::new(set, seed, founders)))
    }

    fn step(&mut self, actions: PyReadonlyArray1<u8>, regrow: f64) -> PyResult<()> {
        let a = actions.as_slice()?;
        if a.len() != self.0.px.len() || a.iter().any(|&a| a as usize >= N_ACTIONS) {
            return Err(PyValueError::new_err("need one action from 0 to 8 per slot"));
        }
        self.0.set.regrow = regrow;
        self.0.step(a);
        Ok(())
    }

    fn observe<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f32>> {
        let n = self.0.px.len();
        let mut out = vec![0.0f32; n * OBS];
        let mut bits = Bits::default();
        for (i, row) in out.chunks_exact_mut(OBS).enumerate().filter(|(i, _)| self.0.alive(*i)) {
            let (dense, sparse) = row.split_at_mut(DENSE);
            self.0.observe(i, dense, &mut bits);
            unpack(&bits, sparse);
        }
        out.into_pyarray(py).reshape([n, OBS]).unwrap()
    }

    fn decide(&mut self, i: usize, kind: u8) -> PyResult<u8> {
        if i >= self.0.px.len() {
            return Err(PyValueError::new_err("no such slot"));
        }
        Ok(self.0.decide(i, kind))
    }

    /// The parts that never change.
    fn land<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let (d, m) = (PyDict::new(py), &self.0.map);
        d.set_item("level", ints(py, &m.level))?;
        d.set_item("ttype", ints(py, &m.ttype))?;
        d.set_item("flowx", m.flowx.clone().into_pyarray(py))?;
        d.set_item("flowy", m.flowy.clone().into_pyarray(py))?;
        d.set_item("land", ints(py, &m.land))?;
        d.set_item("fertile", ints(py, &m.fertile))?;
        d.set_item("horizon", m.horizon.clone().into_pyarray(py))?;
        Ok(d)
    }

    /// The parts that do.
    fn state<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let (d, w) = (PyDict::new(py), &self.0);
        macro_rules! floats { ($($f:ident)*) => { $(d.set_item(stringify!($f), w.$f.clone().into_pyarray(py))?;)* } }
        macro_rules! wholes { ($($f:ident)*) => { $(d.set_item(stringify!($f), ints(py, &w.$f))?;)* } }
        floats!(px py energy eaten warmth groupx groupy groupw gained);
        wholes!(foodx foody food_at age team uid line mother father generation children rest ready mate told last_action
                blocked heading died born);
        let genes: Vec<f64> = w.genes.iter().flatten().copied().collect();
        d.set_item("genes", genes.into_pyarray(py).reshape([w.genes.len(), N_GENES])?)?;
        d.set_item("grave", vec![w.grave as i64].into_pyarray(py))?;
        d.set_item("rng", vec![w.rng.0, w.rng.1].into_pyarray(py))?;
        d.set_item("mind", vec![w.mind.0, w.mind.1].into_pyarray(py))?;
        d.set_item("tick", vec![w.tick].into_pyarray(py))?;
        d.set_item("next_uid", vec![w.next_uid as i64].into_pyarray(py))?;
        Ok(d)
    }
}
