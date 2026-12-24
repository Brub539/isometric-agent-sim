//! isosim_engine: the simulation and the training loop, compiled.

mod eval;
mod heuristics;
mod net;
mod ppo;
mod rng;
mod world;
mod worldgen;

use numpy::{PyArray1, PyArray2, PyArray3, PyArrayMethods, PyReadonlyArray1, PyReadonlyArray2, IntoPyArray};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use rayon::prelude::*;

use net::{Batch, LossCfg, Scratch, Shape};
use world::{Bits, Settings, World, DENSE, OBS};

/// Bits to numbers, for callers that want the whole observation in one array.
fn unpack(bits: &Bits, out: &mut [f32]) {
    out.iter_mut().enumerate().for_each(|(j, o)| *o = (bits[j / 64] >> (j % 64) & 1) as f32);
}

fn pack(row: &[f32]) -> Bits {
    let mut bits = Bits::default();
    row.iter().enumerate().filter(|(_, &v)| v != 0.0).for_each(|(j, _)| bits[j / 64] |= 1 << (j % 64));
    bits
}

fn settings(w: usize, h: usize, agents: usize, food: usize, regrow: f64, respawn: bool) -> PyResult<Settings> {
    if w < worldgen::MIN_SIZE || h < worldgen::MIN_SIZE {
        return Err(PyValueError::new_err(format!("a world needs at least {0}x{0} tiles, got {w}x{h}", worldgen::MIN_SIZE)));
    }
    if food > i16::MAX as usize {
        return Err(PyValueError::new_err("at most 32767 food slots"));
    }
    if agents == 0 {
        return Err(PyValueError::new_err("a world needs at least one agent"));
    }
    if !(regrow >= 0.0 && regrow.is_finite()) {
        return Err(PyValueError::new_err("regrow must be a finite number, zero or more"));
    }
    Ok(Settings { w, h, agents, food, regrow, respawn })
}

fn shape_of(params: &[f32]) -> PyResult<Shape> {
    Shape::from_len(params.len()).ok_or_else(|| PyValueError::new_err(format!("{} parameters fit no network of this shape", params.len())))
}

/// One world, for the app and for the parity tests.
#[pyclass(name = "World")]
struct PyWorld(World);

#[pymethods]
impl PyWorld {
    #[new]
    #[pyo3(signature = (w, h, seed, agents, food, regrow, respawn=true))]
    fn new(w: usize, h: usize, seed: u64, agents: usize, food: usize, regrow: f64, respawn: bool) -> PyResult<Self> {
        Ok(PyWorld(World::new(settings(w, h, agents, food, regrow, respawn)?, seed)))
    }

    fn step(&mut self, actions: PyReadonlyArray1<u8>) -> PyResult<()> {
        let a = actions.as_slice()?;
        if a.len() != self.0.px.len() || a.iter().any(|&a| a as usize >= world::N_ACTIONS) {
            return Err(PyValueError::new_err("need one action from 0 to 8 per agent"));
        }
        self.0.step(a);
        Ok(())
    }

    fn observe<'py>(&mut self, py: Python<'py>) -> Bound<'py, PyArray2<f32>> {
        let n = self.0.px.len();
        let mut out = vec![0.0f32; n * OBS];
        let (mut found, mut bits) = (vec![], Bits::default());
        for (i, row) in out.chunks_exact_mut(OBS).enumerate() {
            let (dense, sparse) = row.split_at_mut(DENSE);
            self.0.observe(i, dense, &mut bits, &mut found);
            unpack(&bits, sparse);
        }
        out.into_pyarray(py).reshape([n, OBS]).unwrap()
    }

    /// The action a hand-written policy takes for agent i.
    fn heuristic(&mut self, i: usize, kind: u8) -> PyResult<u8> {
        if i >= self.0.px.len() {
            return Err(PyValueError::new_err("no such agent"));
        }
        Ok(heuristics::act(&mut self.0, i, kind))
    }

    fn set_regrow(&mut self, regrow: f64) {
        self.0.set.regrow = regrow.max(0.0);
    }

    /// The parts that never change.
    fn land<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let (d, m) = (PyDict::new(py), &self.0.map);
        d.set_item("level", m.level.iter().map(|&v| v as i64).collect::<Vec<_>>().into_pyarray(py))?;
        d.set_item("ttype", m.ttype.iter().map(|&v| v as i64).collect::<Vec<_>>().into_pyarray(py))?;
        d.set_item("flowx", m.flowx.clone().into_pyarray(py))?;
        d.set_item("flowy", m.flowy.clone().into_pyarray(py))?;
        d.set_item("land", m.land.iter().map(|&v| v as i64).collect::<Vec<_>>().into_pyarray(py))?;
        Ok(d)
    }

    /// The parts that do.
    fn state<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let (d, w) = (PyDict::new(py), &self.0);
        let ints = |v: &[i32]| v.iter().map(|&v| v as i64).collect::<Vec<_>>();
        d.set_item("px", w.px.clone().into_pyarray(py))?;
        d.set_item("py", w.py.clone().into_pyarray(py))?;
        d.set_item("energy", w.energy.clone().into_pyarray(py))?;
        d.set_item("gained", w.gained.clone().into_pyarray(py))?;
        d.set_item("age", ints(&w.age).into_pyarray(py))?;
        d.set_item("foodx", ints(&w.foodx).into_pyarray(py))?;
        d.set_item("foody", ints(&w.foody).into_pyarray(py))?;
        d.set_item("died", w.died.iter().map(|&v| v as i64).collect::<Vec<_>>().into_pyarray(py))?;
        d.set_item("blocked", w.blocked.iter().map(|&v| v as i64).collect::<Vec<_>>().into_pyarray(py))?;
        d.set_item("last_action", w.last_action.iter().map(|&v| v as i64).collect::<Vec<_>>().into_pyarray(py))?;
        d.set_item("rng", vec![w.rng.0, w.rng.1, w.mind.0, w.mind.1].into_pyarray(py))?;
        d.set_item("tick", w.tick)?;
        Ok(d)
    }
}

/// Trains one shared network by self-play over many worlds.
#[pyclass(name = "Trainer")]
struct PyTrainer {
    inner: ppo::Trainer,
    pool: rayon::ThreadPool,
}

#[pymethods]
impl PyTrainer {
    #[new]
    #[pyo3(signature = (seed, worlds=256, agents=12, size=32, food=36, regrow=(0.05, 0.25), hidden=64, horizon=32,
        epochs=3, minibatch=16384, lr=1e-3, gamma=0.995, lam=0.95, clip=0.2, value_coef=0.5, entropy_coef=0.01,
        max_grad=0.5, world_life=4096, total_steps=0, reward_alive=0.02, reward_food=0.5, reward_starved=1.0, share=0.0, threads=0))]
    #[allow(clippy::too_many_arguments)]
    fn new(
        py: Python, seed: u64, worlds: usize, agents: usize, size: usize, food: usize, regrow: (f64, f64), hidden: usize,
        horizon: usize, epochs: usize, minibatch: usize, lr: f32, gamma: f32, lam: f32, clip: f32, value_coef: f32,
        entropy_coef: f32, max_grad: f32, world_life: i64, total_steps: u64, reward_alive: f32, reward_food: f32,
        reward_starved: f32, share: f32, threads: usize,
    ) -> PyResult<Self> {
        if [worlds, horizon, epochs, minibatch, hidden].contains(&0) || world_life < 1 {
            return Err(PyValueError::new_err("worlds, horizon, epochs, minibatch, hidden and world_life must be positive"));
        }
        if hidden > 1024 {
            return Err(PyValueError::new_err("hidden goes up to 1024"));
        }
        let set = settings(size, size, agents, food, regrow.0, true)?;
        let cfg = ppo::Cfg {
            worlds, horizon, epochs, minibatch, lr, gamma, lambda: lam,
            loss: LossCfg { clip, value: value_coef, entropy: entropy_coef },
            max_grad, world_life, regrow, total_steps, reward_alive, reward_food, reward_starved, share,
        };
        let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().map_err(|e| PyValueError::new_err(e.to_string()))?;
        let inner = py.detach(|| pool.install(|| ppo::Trainer::new(cfg, set, hidden, seed)));
        Ok(PyTrainer { inner, pool })
    }

    /// One rollout and one round of updates. Releases the GIL, so an app can draw meanwhile.
    fn iterate<'py>(&mut self, py: Python<'py>) -> PyResult<Bound<'py, PyDict>> {
        let (inner, pool) = (&mut self.inner, &self.pool);
        let s = py.detach(|| pool.install(|| inner.iterate()));
        let d = PyDict::new(py);
        d.set_item("steps", s.steps)?;
        d.set_item("reward", s.reward)?;
        d.set_item("lifespan", s.lifespan)?;
        d.set_item("lives", s.lives)?;
        d.set_item("starved", s.starved)?;
        d.set_item("policy_loss", s.policy_loss)?;
        d.set_item("value_loss", s.value_loss)?;
        d.set_item("entropy", s.entropy)?;
        d.set_item("kl", s.kl)?;
        d.set_item("clipped", s.clipped)?;
        d.set_item("explained", s.explained)?;
        d.set_item("seconds_playing", s.seconds_playing)?;
        d.set_item("seconds_learning", s.seconds_learning)?;
        Ok(d)
    }

    fn params<'py>(&self, py: Python<'py>) -> Bound<'py, PyArray1<f32>> {
        self.inner.params.clone().into_pyarray(py)
    }

    #[getter]
    fn threads(&self) -> usize {
        self.pool.current_num_threads()
    }
}

/// Scores first lives. Returns [seed, agent, (lifespan, cause, energy eaten, meals, ticks blocked)].
#[pyfunction]
#[pyo3(signature = (minds, seeds, params=None, w=32, h=32, food=36, regrow=0.15, argmax=false))]
#[allow(clippy::too_many_arguments)]
fn evaluate<'py>(
    py: Python<'py>, minds: PyReadonlyArray1<u8>, seeds: PyReadonlyArray1<u64>, params: Option<PyReadonlyArray1<f32>>,
    w: usize, h: usize, food: usize, regrow: f64, argmax: bool,
) -> PyResult<Bound<'py, PyArray3<f64>>> {
    let (minds, seeds) = (minds.as_slice()?.to_vec(), seeds.as_slice()?.to_vec());
    let set = settings(w, h, minds.len(), food, regrow, true)?;
    let params = params.map(|p| p.as_slice().map(<[f32]>::to_vec)).transpose()?;
    if params.is_none() && minds.contains(&heuristics::LEARNED) {
        return Err(PyValueError::new_err("learned agents need params"));
    }
    let shape = params.as_deref().map(shape_of).transpose()?;
    let out = py.detach(|| eval::evaluate(params.as_deref().zip(shape), &minds, set, &seeds, argmax));
    out.into_pyarray(py).reshape([seeds.len(), minds.len(), eval::METRICS])
}

/// Loss sums and gradient on a given batch, exposed so that tests can check the calculus.
#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn loss_and_grad<'py>(
    py: Python<'py>, params: PyReadonlyArray1<f32>, obs: PyReadonlyArray2<f32>, action: PyReadonlyArray1<u8>,
    old_logp: PyReadonlyArray1<f32>, advantage: PyReadonlyArray1<f32>, target: PyReadonlyArray1<f32>, clip: f32,
    value_coef: f32, entropy_coef: f32,
) -> PyResult<([f64; 5], Bound<'py, PyArray1<f32>>)> {
    let p = params.as_slice()?;
    let full = obs.as_slice()?;
    if full.len() != OBS * action.as_slice()?.len() {
        return Err(PyValueError::new_err(format!("need {OBS} numbers per observation")));
    }
    let dense: Vec<f32> = full.chunks_exact(OBS).flat_map(|r| r[..DENSE].iter().copied()).collect();
    let bits: Vec<Bits> = full.chunks_exact(OBS).map(|r| pack(&r[DENSE..])).collect();
    let b = Batch {
        obs: &dense, bits: &bits, action: action.as_slice()?, old_logp: old_logp.as_slice()?,
        advantage: advantage.as_slice()?, target: target.as_slice()?,
    };
    let mut grad = vec![0.0; p.len()];
    let cfg = LossCfg { clip, value: value_coef, entropy: entropy_coef };
    let sums = net::backward(shape_of(p)?, p, &b, cfg, 1.0 / b.action.len() as f32, &mut Scratch::default(), &mut grad);
    Ok((sums, grad.into_pyarray(py)))
}

/// Pure simulation speed: `ticks` over `worlds` worlds with random actions, optionally with
/// observations. Returns (agent steps, seconds). Building the worlds is not timed.
#[pyfunction]
#[pyo3(signature = (worlds, ticks, agents=12, threads=1, observe=true, size=32))]
fn bench_sim(py: Python, worlds: usize, ticks: usize, agents: usize, threads: usize, observe: bool, size: usize) -> PyResult<(u64, f64)> {
    let set = settings(size, size, agents, 36, 0.15, true)?;
    let pool = rayon::ThreadPoolBuilder::new().num_threads(threads).build().map_err(|e| PyValueError::new_err(e.to_string()))?;
    Ok(py.detach(|| {
        pool.install(|| {
            let mut all: Vec<World> = (0..worlds).into_par_iter().map(|i| World::new(set, i as u64)).collect();
            let start = std::time::Instant::now();
            all.par_iter_mut().for_each_init(
                || (vec![0u8; agents], vec![0.0f32; DENSE], Bits::default(), vec![]),
                |(actions, obs, bits, found), w| {
                    for _ in 0..ticks {
                        if observe {
                            (0..agents).for_each(|i| w.observe(i, std::hint::black_box(obs), std::hint::black_box(bits), found));
                        }
                        actions.iter_mut().for_each(|a| *a = w.mind.below(9) as u8);
                        w.step(actions);
                    }
                },
            );
            ((worlds * ticks * agents) as u64, start.elapsed().as_secs_f64())
        })
    }))
}

#[pyfunction]
fn seed_rng(seed: u64) -> (i64, i64) {
    let r = rng::Rng::from_seed(seed);
    (r.0, r.1)
}

#[pymodule]
fn isosim_engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<PyWorld>()?;
    m.add_class::<PyTrainer>()?;
    m.add_function(wrap_pyfunction!(evaluate, m)?)?;
    m.add_function(wrap_pyfunction!(loss_and_grad, m)?)?;
    m.add_function(wrap_pyfunction!(bench_sim, m)?)?;
    m.add_function(wrap_pyfunction!(seed_rng, m)?)?;
    m.add("OBS_SIZE", OBS)?;
    m.add("TRAIN_SEEDS", ppo::TRAIN_SEEDS)?;
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}
