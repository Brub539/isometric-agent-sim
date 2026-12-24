"""The Rust engine must follow the Python rules exactly. Not closely: exactly."""
import re
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

from isosim import rng, settings, simulation
from isosim.agent.controllers import EVERYTHING, NATURALIST, PLANNER, REFLEX, WANDER
from isosim.settings import CROSSOVERS, MUTATIONS, N_ACTIONS, PARTS, SELECTIONS, SHAPES, Settings

pytestmark = pytest.mark.skipif(simulation.rust is None, reason="Rust engine not installed")

CHANGING = (*simulation.TILES, *simulation.PLANTS, *simulation.FACTS, *simulation.BEASTS, *simulation.FLOATS, *simulation.WHOLES,
            *simulation.CLOCK, "genes", "unborn")
# Half the time rest or walk, half the time try something with hands, mouth or voice.
DICE = np.array([4] + [1] * 8 + [6, 2, 3, 1, 2, 2, 1, 1, 1, 4, 1, 2, 1, 1, 1], float)
DICE /= DICE.sum()


def same(a, b, names, when):
    for name in names:
        x, y = np.asarray(getattr(a, name)), np.asarray(getattr(b, name))
        if not np.array_equal(x, y):
            at = np.argwhere(x != y)[0]
            raise AssertionError(f"{name}{at.tolist()} differs at {when}: {x[tuple(at)]!r} and {y[tuple(at)]!r}")


@pytest.mark.parametrize("shape", SHAPES)
def test_same_islands(shape):
    for seed, (w, h) in enumerate([(32, 32), (16, 16), (20, 47), (64, 24), (75, 80)]):
        set_ = Settings(width=w, height=h, shape=shape)
        for seed in (seed, 2**64 - 1 - seed):
            a, b = (E(seed, set_) for E in (simulation.PythonWorld, simulation.RustWorld))
            same(a, b, simulation.LAND + CHANGING, f"the birth of world {seed}")


def play(set_, kinds, seed, ticks, founders):
    """Run both engines side by side and count what happened, so that tests can insist on enough of it."""
    a, b = simulation.PythonWorld(seed, set_, founders), simulation.RustWorld(seed, set_, founders)
    seen = dict.fromkeys((*settings.DEATH_NAMES, "born", "sick", "carried", "gave", "hit", "treated", "hearths", "shelter", "planted",
                          "tracks", "cries", "voices", "fires", "piles", "animal births", "drought", "storm", "dry"), 0)
    dice = np.random.default_rng(seed)
    for t in range(ticks):
        acts = np.zeros(set_.slots, np.uint8)
        for i in np.flatnonzero(a.energy > 0):
            kind, told = kinds[int(a.team[i]) % len(kinds)]
            if kind == WANDER and i % 2:
                acts[i] = dice.choice(N_ACTIONS, p=DICE)
                continue
            x, y = a.decide(i, kind, told), b.decide(i, kind, told)
            assert x == y, f"decision of forager {i}, kind {kind}, at tick {t}: {x} and {y}"
            acts[i] = x
        herd = (a.afood > 0).sum()
        a.step(acts)
        b.step(acts)
        same(a, b, CHANGING, f"tick {t}")
        if t % 23 == 0:
            x, y = a.observe(), b.observe()
            if not np.array_equal(x, y):
                raise AssertionError(f"observations at tick {t}: slot, input {np.argwhere(x != y)[:5].tolist()}")
        for cause in a.died[a.died > 0]:
            seen[settings.DEATH_NAMES[cause]] += 1
        for name, value in (("born", (a.born > 0).sum()), ("sick", (a.sick > 0).sum()), ("carried", a.carried.sum()),
                            ("gave", (a.helped >= 0).sum()), ("hit", (a.harmed >= 0).sum()),
                            ("treated", (a.held_quality > 0).sum()), ("hearths", a.hearths), ("shelter", (a.shelter > 0).sum()),
                            ("tracks", (a.track_look >= 0).sum()), ("cries", a.acry.sum()), ("voices", (a.voice > 0).sum()),
                            ("fires", a.fires), ("piles", (a.pile_look >= 0).sum()), ("drought", a.weather[1] > 0),
                            ("storm", a.weather[0] > 0), ("dry", a.dry.sum()), ("animal births", (a.afood > 0).sum() > herd)):
            seen[name] += int(value)
        seen["planted"] = a.planted
        if not (a.energy > 0).any():
            break
    return seen


@pytest.mark.parametrize("seed", range(4))
def test_same_histories_with_births(seed):
    set_ = Settings(width=24 + 8 * seed, shape=SHAPES[seed], selection=SELECTIONS[seed], crossover=CROSSOVERS[seed % 3],
                    mutation=MUTATIONS[seed % 3], slots=28)
    seen = play(set_, [(PLANNER, EVERYTHING), (NATURALIST, 0)], seed, 500, (0,) * 10 + (1,) * 8)
    assert seen["born"] and seen["carried"] and seen["tracks"] and seen["cries"], seen


def test_same_histories_under_random_actions():
    """Chance gets into corners that sensible minds avoid."""
    total = {}
    for seed in range(4):
        off = ("thirst",) if seed % 2 else ()       # or nobody would live long enough to starve
        seen = play(Settings(slots=30, food=300, width=20, height=20, animals=12, without=off), [(WANDER, 0)], 30 + seed, 300, (0, 1) * 15)
        total = {name: total.get(name, 0) + n for name, n in seen.items()}
    for name in ("starved", "thirst", "hit", "gave", "treated", "hearths", "shelter", "planted", "voices", "piles"):
        assert total[name], (name, total)


@pytest.mark.parametrize("off", PARTS)
def test_same_histories_without(off):
    """Every part switched off in turn, in a fixed population of several minds."""
    parts = (off,) if off == "births" else (off, "births")
    kinds = [(PLANNER, EVERYTHING), (REFLEX, 0), (WANDER, 0), (PLANNER, 0), (PLANNER, 21), (NATURALIST, 0)]
    play(Settings(slots=12, food=100, width=24, height=24, without=parts), kinds, 5, 140, tuple(range(6)) * 2)


def test_random_stream():
    for seed in (0, 1, 2**63, 2**64 - 1):
        assert tuple(rng.seed_rng(seed)) == simulation.rust.seed_rng(seed)


def test_both_engines_use_the_same_numbers():
    """constants.rs is written from settings.py; it must not have been left behind or edited by hand."""
    root = Path(__file__).parents[1]
    file = root / "engine/src/constants.rs"
    before = file.read_text()
    subprocess.run([sys.executable, root / "engine/sync_settings.py"], check=True)
    assert file.read_text() == before
    assert len(re.findall("^pub const", before, re.M)) > 250
