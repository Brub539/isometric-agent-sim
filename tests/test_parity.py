"""The Rust engine must follow the Python rules exactly. Not closely: exactly."""
import re
from pathlib import Path

import numpy as np
import pytest

from isosim import rng, settings, simulation
from isosim.agent import controllers
from isosim.settings import CROSSOVERS, MUTATIONS, SELECTIONS, Settings

pytestmark = pytest.mark.skipif(simulation.rust is None, reason="Rust engine not installed")

LAND = simulation.LAND
CHANGING = tuple(n for n in simulation.PLANTS + simulation.BODY + simulation.LIFE + simulation.CLOCK)


def same(a, b, names, when):
    for name in names:
        x, y = getattr(a, name), getattr(b, name)
        if not np.array_equal(x, y):
            at = np.argwhere(np.asarray(x) != np.asarray(y))[0]
            raise AssertionError(f"{name}{at.tolist()} differs at {when}: {x[tuple(at)]!r} and {y[tuple(at)]!r}")


@pytest.mark.parametrize("size", [(32, 32), (12, 12), (20, 47), (64, 24)])
def test_same_islands(size):
    set_ = Settings(width=size[0], height=size[1])
    for seed in [*range(12), 2**60 + 7, 2**62 + 1, 2**64 - 1]:
        a, b = (E(seed, set_) for E in (simulation.PythonWorld, simulation.RustWorld))
        same(a, b, LAND + CHANGING, f"the birth of world {seed}")


def play(set_, kinds, seed, ticks, founders):
    """Run both engines side by side; returns what happened, so tests can insist on enough of it."""
    a, b = simulation.PythonWorld(seed, set_, founders), simulation.RustWorld(seed, set_, founders)
    seen = dict(births=0, starved=0, old=0, generations=0, told=0, warm=0, most=0)
    dice = np.random.default_rng(seed)
    for t in range(ticks):
        acts = np.zeros(set_.slots, np.uint8)
        for i in np.flatnonzero(a.energy > 0):
            kind = kinds[int(a.team[i]) % len(kinds)]
            if kind == "dice":                         # half resting, so that they last a while
                acts[i] = dice.integers(0, 9) * dice.integers(0, 2)
                continue
            x, y = a.decide(i, kind), b.decide(i, kind)
            assert x == y, f"decision of forager {i} at tick {t}"
            acts[i] = x
        a.step(acts)
        b.step(acts)
        same(a, b, CHANGING, f"tick {t}")
        if t % 37 == 0:
            x, y = a.observe(), b.observe()
            if not np.array_equal(x, y):
                raise AssertionError(f"observations at tick {t}: slot, input {np.argwhere(x != y)[:5].tolist()}")
        seen["births"] += int(a.born.sum()) // 2
        seen["starved"] += int((a.died == 1).sum())
        seen["old"] += int((a.died == 2).sum())
        seen["generations"] = max(seen["generations"], int(a.generation.max()))
        seen["told"] += int((a.told >= 0).sum())
        seen["warm"] += int((a.warmth > 0).sum())
        seen["most"] = max(seen["most"], int((a.energy > 0).sum()))
        if not (a.energy > 0).any():
            break
    return seen


@pytest.mark.parametrize("seed", range(3))
def test_same_histories_with_births(seed):
    set_ = Settings(width=24 + 8 * seed, regrow=0.35, selection=SELECTIONS[seed], crossover=CROSSOVERS[seed],
                    mutation=MUTATIONS[seed], slots=20)
    seen = play(set_, [controllers.PLANNER, controllers.GREEDY], seed, 1700, (0,) * 10 + (1,) * 4)
    assert seen["births"] > 5 and seen["starved"] > 5 and seen["told"] and seen["warm"], seen


@pytest.mark.parametrize("off", [{}, dict(sun=False), dict(genes=False), dict(social=False)])
def test_same_histories_with_a_fixed_population(off):
    set_ = Settings(births=False, slots=9, food=70, regrow=0.4, **off)
    seen = play(set_, [controllers.PLANNER, controllers.GREEDY, controllers.WANDER], 5, 1600, (0, 1, 2) * 3)
    assert seen["starved"] > 5 and seen["generations"] > 1, seen
    assert (seen["told"] > 0) == ("social" not in off)


def test_same_histories_under_random_actions():
    play(Settings(slots=12, regrow=0.5), ["dice"], 3, 500, (0, 1) * 6)


def test_random_stream():
    for seed in (0, 1, 2**63, 2**64 - 1):
        assert tuple(rng.seed_rng(seed)) == simulation.rust.seed_rng(seed)


def test_both_engines_use_the_same_numbers():
    """Every constant of settings.rs, compared with settings.py by name."""
    source = (Path(__file__).parents[1] / "engine/src/settings.rs").read_text()
    found = 0
    for name, value in re.findall(r"^pub const (\w+): (?:f64|usize|i32|i64|u8|\[f64; 5\]) = ([^;]+);", source, re.M):
        if hasattr(settings, name) and re.fullmatch(r"[\d.\[\], ]+", value):
            ours = getattr(settings, name)
            theirs = eval(value)
            assert (list(ours) if isinstance(ours, tuple) else ours) == theirs, name
            found += 1
    assert found > 35
    assert simulation.rust.OBS_SIZE == settings.OBS_SIZE
