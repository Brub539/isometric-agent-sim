"""How fast is each way of running the same rules?

    python -m isosim bench

Every engine below plays the same worlds by the same rules: observe all twelve agents, pick random
actions, step. The Python, Numba and Rust engines are checked against each other elsewhere
(tests/test_parity.py) or here (Numba, before it is timed). NumPy is timed on ``observe`` alone,
the part arrays are good at; ``step`` cannot be written with whole arrays, because agents act one
after another and the first to reach a bush gets it.
"""
import os
import platform
import statistics
import time
import types
from pathlib import Path

import numpy as np

from . import engine, rules

AGENTS = 12


def measure(run, seconds=1.5, repeats=5):
    """Median rate over several timed stretches. ``run(n)`` does n units and returns agent steps."""
    n = 1
    while True:
        start = time.perf_counter()
        run(n)
        spent = time.perf_counter() - start
        if spent > 0.05:
            break
        n *= 2
    n = max(1, int(n * seconds / repeats / spent))
    rates = []
    for _ in range(repeats):
        start = time.perf_counter()
        done = run(n)
        rates.append(done / (time.perf_counter() - start))
    return statistics.median(rates)


# --- plain Python ---------------------------------------------------------------
def python_rate():
    world = engine.PythonWorld(seed=1, agents=AGENTS)
    dice = np.random.default_rng(0)

    def run(n):
        for _ in range(n):
            world.observe()
            world.step(dice.integers(0, 9, AGENTS))
        return n * AGENTS
    return measure(run)


# --- Numba: rules.py itself, compiled --------------------------------------------
DRIVER = """
def drive(ticks, observing, W, H, level, ttype, flowx, flowy, land, n_land, food_at, foodx, foody,
          px, py, energy, age, last, blocked, rng, mind, tick, regrow, gained, died, out):
    for w in prange(len(level)):
        acts = np.zeros(px.shape[1], np.int64)
        for _ in range(ticks):
            if observing:
                for i in range(px.shape[1]):
                    observe(W, H, level[w], ttype[w], flowx[w], flowy[w], foodx[w], foody[w], px[w], py[w],
                            energy[w], age[w], last[w], blocked[w], i, out[w, i])
            for i in range(px.shape[1]):
                acts[i] = randint(mind[w], 9)
            step(W, H, level[w], ttype[w], flowx[w], flowy[w], land[w, :n_land[w]], food_at[w], foodx[w], foody[w],
                 px[w], py[w], energy[w], age[w], last[w], blocked[w], rng[w], tick[w], regrow, True,
                 acts, gained[w], died[w])
"""


def numba_engine(parallel):
    import numba
    module = types.ModuleType("rules_numba")
    exec(compile(Path(rules.__file__).read_text(), rules.__file__, "exec"), module.__dict__)
    for name in ("rand01", "randint", "capacity", "passable", "can_see", "try_move", "spawn", "grow", "step", "observe"):
        module.__dict__[name] = numba.njit(module.__dict__[name])
    module.__dict__.update(np=np, prange=numba.prange)
    exec(DRIVER, module.__dict__)
    return numba.njit(parallel=parallel)(module.__dict__["drive"])


def stacked(worlds):
    """Many PythonWorlds as one set of arrays with a leading world axis."""
    get = lambda name: np.stack([getattr(w, name) for w in worlds])
    tiles = worlds[0].w * worlds[0].h
    land = np.zeros((len(worlds), tiles), np.int64)
    for k, w in enumerate(worlds):
        land[k, :len(w.land)] = w.land
    return [get("level"), get("ttype"), get("flowx"), get("flowy"), land, np.array([len(w.land) for w in worlds]),
            get("_food_at"), get("foodx"), get("foody"), get("px"), get("py"), get("energy"), get("age"), get("last_action"),
            get("blocked"), get("_rng"), get("_mind"), get("_tick"), worlds[0].regrow, get("gained"), get("died"),
            np.zeros((len(worlds), AGENTS, rules.OBS_SIZE), np.float32)]


def numba_rate(threads, observing=True):
    import numba
    numba.set_num_threads(threads)
    drive = numba_engine(parallel=threads > 1)
    state = stacked([engine.PythonWorld(seed=s, agents=AGENTS) for s in range(64)])
    drive(1, observing, 32, 32, *state)            # compile outside the clock

    # The compiled source must still be the same simulation.
    a, b = engine.PythonWorld(seed=5, agents=AGENTS), engine.PythonWorld(seed=5, agents=AGENTS)
    one = stacked([b])
    for _ in range(200):
        a.step([rules.randint(a._mind, 9) for _ in range(AGENTS)])
    drive(200, observing, 32, 32, *one)
    assert np.array_equal(a.px, one[9][0]) and np.array_equal(a.energy, one[11][0]), "Numba left the rules"

    def run(n):
        drive(n, observing, 32, 32, *state)
        return n * 64 * AGENTS
    return measure(run)


# --- NumPy: observe for many worlds at once ----------------------------------------
def observe_arrays(s, W=32, H=32):
    level, ttype, flowx, flowy, _, _, _, foodx, foody, px, py, energy, age, last, blocked = s[:15]
    R, S, C, K = rules.WINDOW, rules.SIDE, rules.CELLS, rules.NEAREST
    B, N = px.shape
    out = np.zeros((B, N, rules.OBS_SIZE), np.float32)
    b = np.arange(B)[:, None]
    x0, y0 = px.astype(np.int64), py.astype(np.int64)
    here = y0 * W + x0
    mine = level[b, here]
    wide = np.full((B, H + 2 * R, W + 2 * R), 1000, np.int64)
    wide[:, R:-R, R:-R] = level.reshape(B, H, W)
    slow = np.ones((B, H + 2 * R, W + 2 * R))
    slow[:, R:-R, R:-R] = (1.0 - np.array(rules.SPEED) / 1.2)[ttype].reshape(B, H, W)
    oy, ox = np.divmod(np.arange(C), S)
    ys, xs = y0[..., None] + oy, x0[..., None] + ox
    out[..., :C] = np.clip((wide[b[..., None], ys, xs] - mine[..., None]) / 4.0, -1, 1)
    out[..., C:2 * C] = slow[b[..., None], ys, xs]
    fx, fy = foodx[:, None, :], foody[:, None, :]
    ex, ey = fx + 0.5 - px[..., None], fy + 0.5 - py[..., None]
    d2 = np.where(fx >= 0, ex * ex + ey * ey, np.inf)
    near = d2 <= rules.SIGHT ** 2
    wi, ai, fi = np.nonzero(near)
    dx, dy = foodx[wi, fi] - x0[wi, ai], foody[wi, fi] - y0[wi, ai]
    n = np.maximum(abs(dx), abs(dy))
    drop = 2 * (level[wi, foody[wi, fi] * W + foodx[wi, fi]] - mine[wi, ai]) - 1
    clear = np.ones(len(wi), bool)
    for k in range(1, rules.SIGHT):
        on = np.nonzero(clear & (k < n))[0]
        m = n[on]
        tx = x0[wi[on], ai[on]] + (2 * dx[on] * k + m) // (2 * m)
        ty = y0[wi[on], ai[on]] + (2 * dy[on] * k + m) // (2 * m)
        clear[on] = 2 * m * (level[wi[on], ty * W + tx] - mine[wi[on], ai[on]] - 1) <= drop[on] * k
    near[wi, ai, fi] = clear
    d2 = np.where(near, d2, np.inf)
    wi, ai, fi = wi[clear], ai[clear], fi[clear]
    cx, cy = foodx[wi, fi] - x0[wi, ai] + R, foody[wi, fi] - y0[wi, ai] + R
    ok = (cx >= 0) & (cx < S) & (cy >= 0) & (cy < S)
    out[wi[ok], ai[ok], rules.SEEN_FOOD + cy[ok] * S + cx[ok]] = 1
    order = np.argsort(d2, axis=2, kind="stable")[..., :K]
    has = np.take_along_axis(near, order, 2)
    gx, gy = foodx[b[..., None], order], foody[b[..., None], order]
    q = rules.SEEN_NEAREST
    out[..., q:q + 4 * K:4] = np.where(has, (gx + 0.5 - px[..., None]) / rules.SIGHT, 0)
    out[..., q + 1:q + 4 * K:4] = np.where(has, (gy + 0.5 - py[..., None]) / rules.SIGHT, 0)
    out[..., q + 2:q + 4 * K:4] = np.where(has, (level[b[..., None], gy * W + np.maximum(gx, 0)] - mine[..., None]) / 4.0, 0)
    out[..., q + 3:q + 4 * K:4] = has
    ax, ay = x0[:, None, :] - x0[..., None] + R, y0[:, None, :] - y0[..., None] + R
    ok = (ax >= 0) & (ax < S) & (ay >= 0) & (ay < S) & (energy[:, None, :] > 0) & ~np.eye(N, dtype=bool)
    wi, ai, oi = np.nonzero(ok)
    out[wi, ai, rules.SEEN_AGENTS + ay[wi, ai, oi] * S + ax[wi, ai, oi]] = 1
    q = rules.SEEN_BODY
    cap = rules.capacity(age)
    for j, v in enumerate((energy / 100.0, cap / 100.0, energy / cap, age / rules.MAX_AGE, px - x0 - 0.5, py - y0 - 0.5,
                           ttype[b, here] == rules.WATER, flowx[b, here], flowy[b, here], blocked)):
        out[..., q + j] = v
    np.put_along_axis(out, q + 10 + last[..., None], 1, 2)
    return out


def numpy_observe_rate():
    worlds = [engine.PythonWorld(seed=s, agents=AGENTS) for s in range(256)]
    state = stacked(worlds)
    assert np.array_equal(observe_arrays(state)[:4], np.stack([w.observe() for w in worlds[:4]])), "NumPy sees something else"

    def run(n):
        for _ in range(n):
            observe_arrays(state)
        return n * 256 * AGENTS
    return measure(run)


def python_observe_rate():
    world = engine.PythonWorld(seed=1, agents=AGENTS)

    def run(n):
        for _ in range(n):
            world.observe()
        return n * AGENTS
    return measure(run)


# --- Rust ---------------------------------------------------------------------------
def rust_rate(threads, observing=True):
    rates = []
    for _ in range(5):
        done, spent = engine.rust.bench_sim(256, 250 if observing else 2500, AGENTS, threads, observing)
        rates.append(done / spent)
    return statistics.median(rates)


def rust_training_rate(threads):
    trainer = engine.rust.Trainer(0, threads=threads)
    trainer.iterate()
    steps, start = trainer.iterate()["steps"], time.perf_counter()
    while time.perf_counter() - start < 4:
        done = trainer.iterate()["steps"]
    return (done - steps) / (time.perf_counter() - start)


def machine():
    name = platform.processor() or platform.machine()
    try:
        name = next(line.split(":")[1].strip() for line in open("/proc/cpuinfo") if line.startswith("model name"))
    except (OSError, StopIteration):
        pass
    return f"{name}, {os.cpu_count()} logical cores, Python {platform.python_version()}, {platform.system()}"


def main():
    cores = os.cpu_count() or 1
    counts = sorted({1, 2, cores // 2 or 1, cores})
    result = {"machine": machine(), "unit": "agent steps per second"}

    def show(name, rate):
        result[name] = round(rate)
        print(f"  {name:<44}{rate:>14,.0f}")

    print(result["machine"])
    print("\nObserve and step, same rules, agent steps per second")
    show("python", python_rate())
    try:
        import numba  # noqa: F401
        for k in counts:
            show(f"numba, {k} thread{'s' * (k > 1)}", numba_rate(k))
    except ImportError:
        print("  numba is not installed, skipped")
    if engine.rust:
        for k in counts:
            show(f"rust, {k} thread{'s' * (k > 1)}", rust_rate(k))
    print("\nObserve only")
    show("python, observe", python_observe_rate())
    show("numpy arrays, observe", numpy_observe_rate())
    if engine.rust:
        print("\nTraining: play, observe, network, three passes of updates")
        for k in counts:
            show(f"rust training, {k} thread{'s' * (k > 1)}", rust_training_rate(k))
    return result
