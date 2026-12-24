//! The door to Python: one world at a time, for the app, the experiments and the parity tests.

use numpy::{IntoPyArray, PyArray1, PyArray2, PyArrayMethods, PyReadonlyArray1, PyReadonlyArray2, PyReadonlyArray3, PyUntypedArrayMethods};
use pyo3::exceptions::{PyAttributeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict};
use rayon::prelude::*;

use crate::agent::senses::Senses;
use crate::columns::{AsColumn, Column};
use crate::learning::colony::{Colony, Customs, Inherit};
use crate::learning::genome::{Genome, GENES as GENOME, HIDDEN};
use crate::learning::nursery::Nursery;
use crate::learning::ppo::{self, Pupil};
use crate::learning::school::Schooled;
use crate::learning::simd;
use crate::recording::Rhythm;
use crate::rng::Rng;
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

/// A copy as a NumPy array of int64 or float64.
fn array<'py>(py: Python<'py>, column: Column) -> Bound<'py, PyAny> {
    macro_rules! whole {
        ($($kind:ident)*) => {
            match column {
                $(Column::$kind(v) => v.iter().map(|&x| x as i64).collect::<Vec<_>>().into_pyarray(py).into_any(),)*
                Column::F32(v) => PyArray1::from_slice(py, v).into_any(),
                Column::F64(v) => PyArray1::from_slice(py, v).into_any(),
            }
        };
    }
    whole!(I8 U8 U16 I32 U32 I64)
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
        Ok(match name {
            "wind" => (w.map.wind as i64).into_pyobject(py)?.into_any(),
            "tinder" => (w.facts.tinder as i64).into_pyobject(py)?.into_any(),
            "rng" => array(py, [w.rng.0, w.rng.1][..].column()),
            "mind" => array(py, [w.mind.0, w.mind.1][..].column()),
            "tick" | "next_uid" | "fires" | "hearths" | "planted" => array(py, w.column(name).unwrap()).get_item(0)?,
            "genes" | "unborn" => array(py, w.column(name).unwrap()).call_method1("reshape", (-1, N_GENES))?,
            _ => array(py, w.column(name).ok_or_else(|| PyAttributeError::new_err(format!("a world has no {name}")))?),
        })
    }
}

/// Parts, inherit (0 nothing, 1 from parents, 2 from the founders' stock), mutation rate, mutation size.
type CustomsTuple = (u32, u8, f64, f32);

fn customs((parts, inherit, mutation_rate, mutation_size): CustomsTuple) -> Customs {
    let inherit = [Inherit::Nothing, Inherit::Parents, Inherit::Stock][inherit.min(2) as usize];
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
        d.set_item("alive", r.alive)?;
        d.set_item("children", r.children)?;
        d.set_item("inborn", r.inborn.to_vec())?;
        d.set_item("known", r.known.to_vec())?;
        d.set_item("each", r.each.iter().map(|e| e.to_vec()).collect::<Vec<_>>())?;
        Ok(d)
    }

    fn upheaval(&mut self) {
        self.0.upheaval();
    }

    fn move_on(&mut self, py: Python) {
        py.detach(|| self.0.move_on());
    }

    fn genomes<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f32>> {
        rows(py, self.0.genomes().into_iter().flat_map(|g| g.0).collect())
    }
}

/// One island whose foragers have brains, thinking side by side on all cores.
#[pyclass(name = "Colony")]
pub struct PyColony(Colony, u64);

#[pymethods]
impl PyColony {
    #[new]
    fn new(py: Python, set: SettingsTuple, seed: u64, founders: usize, stock: PyReadonlyArray2<f32>, ways: CustomsTuple) -> PyResult<Self> {
        let (set, stock) = (settings(set)?, genomes(stock)?);
        if founders > set.slots {
            return Err(PyValueError::new_err("a colony needs a slot for every founder"));
        }
        Ok(PyColony(py.detach(|| Colony::new(set, seed, founders, &stock, customs(ways))), seed))
    }

    /// Runs for so many ticks, or until nobody is left. Returns how many are alive.
    fn run(&mut self, py: Python, ticks: usize) -> usize {
        py.detach(|| {
            for _ in 0..ticks {
                if self.0.alive() == 0 {
                    break;
                }
                self.0.tick(true);
            }
            self.0.alive()
        })
    }

    /// Ticks between two notes of: positions, beliefs, days. `follow` writes down one brain in full: whose, from which
    /// tick, to which, and ticks between two copies of all its connections.
    #[pyo3(signature = (every, follow = (-1, 0, 0, 0)))]
    fn record(&mut self, every: (i32, i32, i32), follow: (i32, i32, i32, i32)) {
        let ((moments, beliefs, days), (follow, from, until, brains)) = (every, follow);
        self.0.record(self.1, Rhythm { moments, beliefs, days, follow, from, until, brains });
    }

    /// The record so far as the bytes of a file. See recording.rs.
    fn recorded<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let bytes = self.0.recorded().ok_or_else(|| PyValueError::new_err("nothing was being recorded"))?;
        Ok(PyBytes::new(py, &bytes))
    }

    fn genomes<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray2<f32>> {
        rows(py, self.0.foragers.iter().flatten().flat_map(|f| f.genome.0.iter().copied()).collect())
    }
}

/// A network of its own shape for everybody, trained the usual way.
#[pyclass(name = "Ppo")]
pub struct PyPpo(ppo::Trainer<ppo::Net>);

#[pymethods]
impl PyPpo {
    #[new]
    fn new(py: Python, set: SettingsTuple, islands: usize, seed: u64, until: u64, notes: bool) -> PyResult<Self> {
        let set = settings(set)?;
        let net = ppo::Net::founder(&mut Rng::from_seed(seed));
        Ok(PyPpo(py.detach(|| ppo::Trainer::new(net, set, islands.max(1), seed, until, notes))))
    }

    /// Lives and learns for some rounds; returns steps so far and ticks lived per death in the last round.
    fn run(&mut self, py: Python, rounds: usize) -> (u64, f64) {
        let life = py.detach(|| (0..rounds).fold(0.0, |_, _| self.0.round()));
        (self.0.steps, life)
    }

    fn weights<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f32>> {
        PyArray1::from_slice(py, self.0.pupil.genes())
    }
}

/// A genome trained through the brain that grows from it. See learning/school.rs.
#[pyclass(name = "School")]
pub struct PySchool(ppo::Trainer<Schooled>);

#[pymethods]
impl PySchool {
    #[new]
    #[pyo3(signature = (set, islands, seed, until, start=None))]
    fn new(py: Python, set: SettingsTuple, islands: usize, seed: u64, until: u64, start: Option<PyReadonlyArray2<f32>>) -> PyResult<Self> {
        let set = settings(set)?;
        let start = start.map(genomes).transpose()?.and_then(|s| s.into_iter().next());
        let first = start.unwrap_or_else(|| Genome::pupil(&mut Rng::from_seed(seed), ppo::GAMMA));
        Ok(PySchool(py.detach(|| ppo::Trainer::new(Schooled::new(&first), set, islands.max(1), seed, until, true))))
    }

    /// Lives and learns for some rounds; returns steps so far and ticks lived per death in the last round.
    fn run(&mut self, py: Python, rounds: usize) -> (u64, f64) {
        let life = py.detach(|| (0..rounds).fold(0.0, |_, _| self.0.round()));
        (self.0.steps, life)
    }

    fn genome<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f32>> {
        PyArray1::from_slice(py, self.0.pupil.genes())
    }
}

/// Ticks lived and lives ended on each island, for a network trained by Ppo.
#[pyfunction]
fn ppo_test(py: Python, set: SettingsTuple, weights: PyReadonlyArray1<f32>, notes: bool, seeds: Vec<u64>, settle: usize, ticks: usize) -> PyResult<Vec<(u64, u64)>> {
    let (set, weights) = (settings(set)?, weights.as_slice()?);
    let net = ppo::Net::from(weights)
        .ok_or_else(|| PyValueError::new_err(format!("this network has {} weights, not {}", ppo::WEIGHTS, weights.len())))?;
    Ok(py.detach(|| ppo::test(set, &net, notes, &seeds, settle, ticks)))
}

/// One piece of thinking, for isosim/bench.py: what each brain's own first layer makes of its nine places, squared and summed.
#[pyfunction]
fn look_through(py: Python, weights: PyReadonlyArray3<f32>, seen: PyReadonlyArray3<f32>, all_cores: bool) -> PyResult<f64> {
    if weights.shape()[1..] != [PLACE, HIDDEN] || seen.shape()[1..] != [PLACES, PLACE] || weights.shape()[0] != seen.shape()[0] {
        return Err(PyValueError::new_err("need one table of weights and one of places for each brain"));
    }
    let (weights, seen) = (weights.as_slice()?.as_chunks::<HIDDEN>().0, seen.as_slice()?.as_chunks::<PLACE>().0);
    let one = |(w, places): (&[[f32; HIDDEN]], &[[f32; PLACE]])| -> f64 {
        places
            .iter()
            .map(|x| {
                let mut out = [0.0f32; HIDDEN];
                simd::times(x, w, &mut out);
                simd::dot(&out, &out) as f64
            })
            .sum()
    };
    Ok(py.detach(|| {
        if all_cores {
            weights.par_chunks(PLACE).zip(seen.par_chunks(PLACES)).with_min_len(64).map(one).sum()
        } else {
            weights.chunks(PLACE).zip(seen.chunks(PLACES)).map(one).sum()
        }
    }))
}

/// Genomes as a table with one row each.
fn rows(py: Python, all: Vec<f32>) -> Bound<PyArray2<f32>> {
    let n = all.len() / GENOME;
    all.into_pyarray(py).reshape([n, GENOME]).unwrap()
}

#[pyfunction]
fn seed_rng(seed: u64) -> (i64, i64) {
    let r = crate::rng::Rng::from_seed(seed);
    (r.0, r.1)
}

/// Lives, survivors, ticks lived, children and generations; see learning/trial.rs.
#[pyfunction]
fn trial<'py>(
    py: Python<'py>, set: SettingsTuple, seeds: Vec<u64>, minds: Vec<crate::learning::trial::Mind>, founders: Vec<u8>,
    ticks: usize, every: usize,
) -> PyResult<Bound<'py, PyDict>> {
    let set = settings(set)?;
    if founders.len() > set.slots || founders.iter().any(|&t| t as usize >= minds.len()) {
        return Err(PyValueError::new_err("every founder needs a slot and a mind"));
    }
    let o = py.detach(|| crate::learning::trial::run(set, &seeds, &minds, &founders, ticks, every));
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
    m.add_class::<PyWorld>()?;
    m.add_class::<PyNursery>()?;
    m.add_class::<PyColony>()?;
    m.add_class::<PyPpo>()?;
    m.add_class::<PySchool>()?;
    m.add_function(wrap_pyfunction!(look_through, m)?)?;
    let built_for = if cfg!(target_feature = "avx512f") { "AVX-512" } else if cfg!(target_feature = "avx2") { "AVX2" } else { "the plain instructions of its processor" };
    m.add("BUILT_FOR", built_for)?;
    m.add_function(wrap_pyfunction!(ppo_test, m)?)?;
    m.add("GENOME", GENOME)?;
    m.add("BODY", GENOME - N_GENES)?;
    m.add("WEIGHTS", crate::learning::mind::Mind::WEIGHTS)?;
    m.add_function(wrap_pyfunction!(seed_rng, m)?)?;
    m.add_function(wrap_pyfunction!(trial, m)?)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
