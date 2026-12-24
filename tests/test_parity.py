"""The Rust engine must follow the Python rules exactly. Not closely: exactly."""
import numpy as np
import pytest

from isosim import engine, heuristics, worldgen

pytestmark = pytest.mark.skipif(engine.rust is None, reason="Rust engine not installed")

STATE = ("px", "py", "energy", "gained", "age", "foodx", "foody", "died", "blocked", "last_action", "rng")
LAND = ("level", "ttype", "flowx", "flowy", "land")


def same(a, b, names, when):
    for name in names:
        x, y = getattr(a, name), getattr(b, name)
        assert np.array_equal(x, y), f"{name} differs at {when}"


@pytest.mark.parametrize("size", [(32, 32), (12, 12), (20, 47), (64, 24)])
def test_same_islands(size):
    for seed in [*range(25), 2**60 + 7, 2**62 + 1, 2**64 - 1]:
        a, b = (E(*size, seed=seed) for E in (engine.PythonWorld, engine.RustWorld))
        same(a, b, LAND + STATE, f"birth of world {seed}")


@pytest.mark.parametrize("kind", [heuristics.GREEDY, heuristics.PLANNER, heuristics.WANDER])
@pytest.mark.parametrize("seed", range(4))
def test_same_histories(kind, seed):
    """Long enough for births, starvation and old age, with observations compared on the way."""
    args = dict(w=24 + 4 * seed, h=32, seed=seed, agents=5, food=20, regrow=0.05 + 0.1 * (seed % 2),
                respawn=seed != 3)
    a, b = engine.PythonWorld(**args), engine.RustWorld(**args)
    deaths = set()
    for t in range(1600):
        acts = []
        for i in range(5):
            x, y = a.heuristic(i, kind), b.heuristic(i, kind)
            assert x == y, f"decision of agent {i} at tick {t}"
            acts.append(x)
        a.step(acts)
        b.step(acts)
        same(a, b, STATE, f"tick {t}")
        deaths |= set(a.died.tolist())
        if t % 40 == 0:
            assert np.array_equal(a.observe(), b.observe()), f"observations at tick {t}"
    assert 1 in deaths, "nobody starved, so the test missed a branch"


def test_random_stream():
    for seed in (0, 1, 2**63, 2**64 - 1):
        assert tuple(worldgen.seed_rng(seed)) == engine.rust.seed_rng(seed)
