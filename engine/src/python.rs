//! The door to Python: one world at a time, for the app, the experiments and the parity tests.

use numpy::{IntoPyArray, PyArray1, PyArray2, PyArrayMethods, PyReadonlyArray1, PyReadonlyArray2, PyUntypedArrayMethods};
use pyo3::exceptions::{PyAttributeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::agent::senses::Senses;
use crate::learning::colony::Customs;
use crate::learning::genome::{Genome, GENES as GENOME};
use crate::learning::nursery::Nursery;
use crate::settings::*;
use crate::simulation::World;

/// Must match `rust_settings` in isosim/simulation.py.
pub type SettingsTuple = (usize, usize, u8, usize, usize, f64, usize, u32, u8, u8, u8);

pub fn settings(t: SettingsTuple) -> PyResult<Settings> {
    let (w, h, shape, slots, food, regrow, animals, parts, selection, crossover, mutation) = t;
    if w < MIN_SIZE || h < MIN_SIZE || slots == 0 || food > i16::MAX as usize || !(regrow >= 0.0 && regrow.is_finite()) || shape > 3 {
        return Err(PyValueError::new_err("impossible settings; build them with isosim.settings.Settings"));
    }
    Ok(Settings { w, h, shape, slots, food, regrow, animals, parts, selection, crossover, mutation })
}

/// Anything a world is made of, on its way to a NumPy array of int64 or float64.
trait Export {
    fn export<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny>;
}
macro_rules! whole {
    ($($t:ty),*) => { $(
        impl Export for [$t] {
            fn export<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
                self.iter().map(|&x| x as i64).collect::<Vec<_>>().into_pyarray(py).into_any()
            }
        }
    )* };
}
whole!(i8, u8, i32, u32, i64, bool);
impl Export for [f64] {
    fn export<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
        PyArray1::from_slice(py, self).into_any()
    }
}
impl Export for [[f64; N_GENES]] {
    fn export<'py>(&self, py: Python<'py>) -> Bound<'py, PyAny> {
        PyArray1::from_slice(py, self.as_flattened()).reshape([self.len(), N_GENES]).unwrap().into_any()
    }
}

#[pyclass(name = "World")]
pub struct PyWorld(pub World);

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
            return Err(PyValueError::new_err(format!("need one action from 0 to {} per slot", N_ACTIONS - 1)));
        }
        self.0.set.regrow = regrow;
        self.0.step(a);
        Ok(())
    }

    fn observe<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f32>> {
        let n = self.0.px.len();
        let mut out = vec![0.0f32; n * SENSES];
        let mut s = Senses::default();
        for (i, row) in out.chunks_exact_mut(SENSES).enumerate().filter(|(i, _)| self.0.energy[*i] > 0.0) {
            self.0.sense(i, &mut s);
            let (places, me) = row.split_at_mut(PLACES * PLACE);
            places.copy_from_slice(s.places.as_flattened());
            me.copy_from_slice(&s.me);
        }
        out.into_pyarray(py).reshape([n, SENSES]).unwrap()
    }

    fn decide(&mut self, i: usize, kind: u8, told: u32) -> PyResult<u8> {
        if i >= self.0.px.len() {
            return Err(PyValueError::new_err("no such slot"));
        }
        Ok(self.0.decide(i, kind, told))
    }

    /// One part of the world by name; see the lists in isosim/simulation.py.
    fn get<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
        let w = &self.0;
        macro_rules! find {
            ($name:ident; map: $($m:ident)*; facts: $($f:ident)*; world: $($v:ident)*; counters: $($c:ident)*) => {
                match $name {
                    $(stringify!($m) => w.map.$m[..].export(py),)*
                    $(stringify!($f) => w.facts.$f[..].export(py),)*
                    $(stringify!($v) => w.$v[..].export(py),)*
                    $(stringify!($c) => (w.$c as i64).into_pyobject(py)?.into_any(),)*
                    "wind" => (w.map.wind as i64).into_pyobject(py)?.into_any(),
                    "tinder" => (w.facts.tinder as i64).into_pyobject(py)?.into_any(),
                    "rng" => [w.rng.0, w.rng.1][..].export(py),
                    "mind" => [w.mind.0, w.mind.1][..].export(py),
                    _ => return Err(PyAttributeError::new_err(format!("a world has no {}", $name))),
                }
            };
        }
        Ok(find!(name;
            map: level kind flowx flowy land fertile rain warmth horizon body;
            facts: nature rhythm treat animal_look animal_cry lasting dry oasis;
            world: moist rich burning scorched plant_at pile_look pile pile_quality track_look track_tick hearth shelter wet
                plantx planty look biomass count
                ax ay akind afood ahurt amode aclock await_ aprey aheading acry
                px py energy cap mass water core gut broth hurt felt poison tired held held_quality bitter sweet moved effort
                company frailty gained eaten gifts thinking genes unborn
                age team female uid line mother father mother_slot sire sire_slot sire_generation generation children rest
                pregnant ready mate sick immune carried held_look helped harmed voice last_action blocked heading died born
                conceived weather;
            counters: tick next_uid fires hearths planted))
    }
}

/// Parts, inherit, mutation rate, mutation size.
type CustomsTuple = (u32, bool, f64, f32);

fn customs((parts, inherit, mutation_rate, mutation_size): CustomsTuple) -> Customs {
    Customs { parts, inherit, mutation_rate, mutation_size }
}

fn genomes(stock: PyReadonlyArray2<f32>) -> PyResult<Vec<Genome>> {
    if stock.shape()[1] != GENOME {
        return Err(PyValueError::new_err(format!("a brain genome has {GENOME} genes, not {}", stock.shape()[1])));
    }
    Ok(stock.as_slice()?.chunks(GENOME).map(|g| Genome(g.to_vec())).collect())
}

#[pyclass(name = "Nursery")]
pub struct PyNursery(Nursery);

#[pymethods]
impl PyNursery {
    #[new]
    fn new(py: Python, set: SettingsTuple, seed: u64, islands: usize, founders: usize, stock: PyReadonlyArray2<f32>, ways: CustomsTuple) -> PyResult<Self> {
        let (set, stock) = (settings(set)?, genomes(stock)?);
        if founders > set.slots || islands == 0 {
            return Err(PyValueError::new_err("a nursery needs islands, and a slot for every founder"));
        }
        Ok(PyNursery(py.detach(|| Nursery::new(set, seed, islands, founders, &stock, customs(ways)))))
    }

    fn run<'py>(&mut self, py: Python<'py>, ticks: usize) -> PyResult<Bound<'py, PyDict>> {
        let r = py.detach(|| self.0.run(ticks));
        let d = PyDict::new(py);
        d.set_item("tick", r.tick)?;
        d.set_item("seconds", r.seconds)?;
        d.set_item("lived", r.lived)?;
        d.set_item("deaths", r.deaths.to_vec())?;
        d.set_item("meals", r.meals.to_vec())?;
        d.set_item("actions", r.actions.to_vec())?;
        d.set_item("units", r.units)?;
        d.set_item("generation", r.generation)?;
        Ok(d)
    }

    fn move_on(&mut self, py: Python) {
        py.detach(|| self.0.move_on());
    }

    fn genomes<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f32>> {
        let all: Vec<f32> = self.0.genomes().into_iter().flat_map(|g| g.0).collect();
        let n = all.len() / GENOME;
        all.into_pyarray(py).reshape([n, GENOME]).unwrap()
    }
}
