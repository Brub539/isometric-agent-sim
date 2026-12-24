"""How fast is each way of doing the same work, on this machine?

Everything here compares like with like: the same islands and decisions in both engines, the same numbers through the
same small piece of a brain in four languages, the same brains on one core and on all of them. Each figure is the
best of a few tries, because anything else running can only make it slower.

    python -m isosim bench
"""
import os
import platform
import subprocess
import sys
import time

import numpy as np

from .agent.controllers import EVERYTHING, REFLEX
from .nursery import CHEMISTRY, FIXED, LEARNS, WHOLE, nursery
from .settings import PLACE, PLACES, Settings
from .simulation import PythonWorld, RustWorld, rust, rust_settings

HIDDEN = 32


def best(work, tries=3):
    """Shortest time, in seconds."""
    times = []
    for _ in range(tries):
        began = time.perf_counter()
        work()
        times.append(time.perf_counter() - began)
    return min(times)


def worlds():
    """Forager-steps a second of one world under the hand-written reflexes. Both engines live through the same history."""
    settings, found = Settings(slots=32, without=("births",)), {}
    for name, engine, ticks in (("Python", PythonWorld, 60), ("Rust, called from Python for each decision", RustWorld, 600)):
        w = engine(1, settings, (0,) * 32)

        def live():
            for _ in range(ticks):
                w.step(np.array([w.decide(i, REFLEX, EVERYTHING) for i in range(32)]))
        found[name] = 32 * ticks / best(live)
    seeds = list(range(16))
    found["Rust alone, all cores"] = 16 * 32 * 3000 / best(lambda: rust.trial(rust_settings(settings), seeds, [(REFLEX, EVERYTHING)], [0] * 32, 3000, 3000))
    return found


def in_plain_python(weights, seen):
    total = 0.0
    for w, places in zip(weights, seen):
        for place in places:
            for h in range(HIDDEN):
                v = 0.0
                for k in range(PLACE):
                    v += place[k] * w[k][h]
                total += v * v
    return total


def in_numpy(weights, seen):
    out = np.matmul(seen, weights)
    return float((out * out).sum())


def layers(brains=2048):
    """Brains a second through one piece of thinking: 9 places, 44 numbers each, through that brain's own 44 x 32 connections."""
    dice = np.random.default_rng(0)
    weights, seen = dice.normal(size=(brains, PLACE, HIDDEN)).astype(np.float32), dice.random((brains, PLACES, PLACE)).astype(np.float32)
    few = 12
    w, s = weights[:few].tolist(), seen[:few].tolist()
    found = {"Plain Python": few / best(lambda: in_plain_python(w, s)), "NumPy": brains / best(lambda: in_numpy(weights, seen), 7)}
    answers = [in_numpy(weights, seen)]
    try:
        import numba
    except ImportError:
        print("(Numba is not installed, so it is left out.)")
    else:
        @numba.njit(fastmath=True, parallel=True)
        def compiled(weights, seen):
            total = 0.0
            for b in numba.prange(len(weights)):
                out = np.dot(seen[b], weights[b])       # faster here than three written-out loops
                total += (out * out).sum()
            return total
        answers.append(compiled(weights, seen))
        cores = numba.get_num_threads()
        for name, threads in (("Numba, one core", 1), ("Numba, all cores", cores)):
            numba.set_num_threads(threads)
            found[name] = brains / best(lambda: compiled(weights, seen), 30)
        numba.set_num_threads(cores)
    for name, many in (("Rust, one core", False), ("Rust, all cores", True)):
        answers.append(rust.look_through(weights, seen, many))
        found[name] = brains / best(lambda: rust.look_through(weights, seen, many), 30)
    assert np.allclose(answers, answers[0], rtol=1e-3), "they must all have done the same work"
    return found


def brains(ticks=300):
    """Forager-steps a second with whole brains: 64 islands, everyone sensing, deciding, and learning or not."""
    found = {}
    for name, parts in (("learning", WHOLE), ("thinking only", WHOLE & ~(LEARNS | CHEMISTRY))):
        pens = nursery(1, 64, brain=parts)
        pens.run(100)
        found[name] = 64 * FIXED.slots * ticks / best(lambda: pens.run(ticks))
    trainer = rust.Ppo(rust_settings(FIXED), 64, 1, 10**9, False)
    found["shared network, training with PPO"] = 64 * FIXED.slots * 64 * 4 / best(lambda: trainer.run(4), 2)
    return found


def on_cores(threads):
    code = "from isosim.bench import brains; import json; print(json.dumps(brains()))"
    import json
    out = subprocess.run([sys.executable, "-c", code], env={**os.environ, "RAYON_NUM_THREADS": str(threads)}, check=True, capture_output=True, text=True)
    return json.loads(out.stdout)


def main():
    cores = os.cpu_count()
    found = {"machine": {"processor": processor(), "cores": cores, "python": platform.python_version(), "engine": rust.BUILT_FOR},
             "worlds": worlds(), "layers": layers(), "brains": {}}
    for title, unit in (("worlds", "forager-steps a second, hand-written minds"), ("layers", "brains a second through one layer")):
        slowest = min(found[title].values())
        print(f"\n{unit}")
        for name, rate in found[title].items():
            print(f"  {name:<46}{rate:>14,.0f}{rate / slowest:>10,.0f} x")
    print("\nforager-steps a second, whole brains")
    threads = 1
    while threads <= cores:
        found["brains"][threads] = on_cores(threads)
        print(f"  {threads} core{'s' * (threads > 1):<3}" + "   ".join(f"{name} {rate:,.0f}" for name, rate in found["brains"][threads].items()))
        threads *= 2
    return found


def processor():
    try:
        with open("/proc/cpuinfo") as f:
            return next(line.split(":", 1)[1].strip() for line in f if line.startswith("model name"))
    except (OSError, StopIteration):
        return platform.processor() or platform.machine()
