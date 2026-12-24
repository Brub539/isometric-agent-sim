"""Brains, evolution, the baseline, recordings and experiments: do they do what they say?"""
import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

from isosim import experiments, nursery, simulation
from isosim.recording import Record
from isosim.settings import LOOKS, NATURES, Settings

rust = simulation.rust
pytestmark = pytest.mark.skipif(rust is None, reason="Rust engine not installed")
ROOT = Path(__file__).resolve().parent.parent
FOUNDERS = ROOT / "web/data/founders.bin"
SMALL = Settings(width=24, height=24, slots=12, food=150, animals=12, without=("births",))


@pytest.fixture(scope="module")
def stock():
    return nursery.read_stock(FOUNDERS)


@pytest.fixture(scope="module")
def record(stock, tmp_path_factory):
    """Fifteen hundred ticks on a small living island, with everything written down."""
    file = tmp_path_factory.mktemp("run") / "small.iso"
    nursery.live(file, stock, 1500, seed=3, size=48, rhythm=(25, 125, 25), follow=(7, 300, 700, 100))
    return Record.load(file)


def in_new_process(code, threads):
    env = {**os.environ, "RAYON_NUM_THREADS": str(threads), "PYTHONPATH": str(ROOT)}
    return subprocess.run([sys.executable, "-c", code], env=env, check=True, capture_output=True, text=True).stdout


def test_the_number_of_cores_changes_nothing():
    code = """
import hashlib, numpy as np
from isosim import nursery
from isosim.settings import Settings
from isosim.simulation import rust, rust_settings
s = Settings(width=24, height=24, slots=12, food=150, animals=12, without=("births",))
pens = nursery.nursery(5, 6, None, s)
for _ in range(2):
    pens.run(300); pens.move_on()
ppo, school = rust.Ppo(rust_settings(s), 6, 1, 100000, True), rust.School(rust_settings(s), 6, 1, 100000)
print(ppo.run(3), school.run(2))
print(hashlib.sha256(pens.genomes().tobytes() + ppo.weights().tobytes() + school.genome().tobytes()).hexdigest())
"""
    assert in_new_process(code, 1) == in_new_process(code, 4)


def test_nothing_is_learned_with_learning_off(stock):
    off = nursery.WHOLE & ~experiments.LEARNING
    _, blind = nursery.trial(stock, 77, 6, 1200, settings=SMALL, brain=off)
    _, open_eyed = nursery.trial(stock, 77, 6, 1200, settings=SMALL)
    assert abs(np.mean(blind)) < 0.06 and np.mean(open_eyed) > np.mean(blind)


def test_every_part_of_the_brain_does_something():
    """Each switch must change history, or it is not wired to anything. This once found curiosity to be always zero.

    Random brains, because they try everything: giving and hitting too, without which there is nobody to remember.
    """
    def run(parts):
        return nursery.trial(None, 78, 6, 1500, settings=SMALL, brain=parts, inherit=nursery.NOTHING)
    whole = run(nursery.WHOLE)
    idle = [name for name, bit in experiments.BRAIN.items() if all(np.array_equal(a, b) for a, b in zip(whole, run(nursery.WHOLE & ~bit)))]
    assert not idle


def test_evolution_changes_genes_only_when_it_may():
    pens = nursery.nursery(5, 4, None, SMALL)
    before = pens.genomes()
    pens.run(500)
    assert pens.genomes().shape == before.shape and not np.array_equal(pens.genomes(), before)
    one = np.repeat(before[:1], 8, 0)
    still = nursery.nursery(5, 4, one, SMALL, inherit=nursery.STOCK)
    still.run(500)
    assert (still.genomes() == one[0]).all(), "newcomers must be true copies of the stock"


def test_school_teaches_and_leaves_bodies_alone(tmp_path):
    """A few seconds of school must already lengthen life, and it hands out founders with bodies of all kinds."""
    nursery.school(tmp_path / "s.npy", 1_300_000, islands=16, kin=40)
    curve = json.loads((tmp_path / "s.json").read_text())
    family = np.load(tmp_path / "s.npy")
    assert family.shape == (40, rust.GENOME) and family[:, rust.BODY:].std() > 0.2 and np.abs(family[1:, :rust.BODY] - family[0, :rust.BODY]).max() < 0.15
    untaught, _ = nursery.trial(None, 9, 8, 1500, inherit=nursery.NOTHING, brain=nursery.WHOLE & ~experiments.LEARNING)
    taught, _ = nursery.trial(family, 9, 8, 1500, brain=nursery.WHOLE & ~experiments.LEARNING)
    assert taught.mean() > 1.1 * untaught.mean() and curve[-1]["steps"] >= 1_300_000


def test_an_upheaval_makes_knowledge_wrong(stock):
    pens = nursery.nursery(5, 12, stock, SMALL, inherit=nursery.STOCK)
    pens.run(900)
    before = pens.run(1)["known"][0]
    pens.upheaval()
    assert pens.run(1)["known"][0] < before


def test_founders_survive_packing(tmp_path):
    genes = np.random.default_rng(0).normal(0, 0.8, (10, rust.GENOME)).astype(np.float32)
    nursery.write_founders(genes, tmp_path / "f.bin")
    back = nursery.read_stock(tmp_path / "f.bin")
    assert back.shape == genes.shape and np.abs(np.sort(back, 0) - np.sort(genes, 0)).max() <= 1 / 8192


def test_wrong_brains_are_refused():
    with pytest.raises(ValueError, match="genes"):
        nursery.nursery(1, 1, np.zeros((3, 7), np.float32), SMALL)
    with pytest.raises(ValueError, match="weights"):
        rust.ppo_test(simulation.rust_settings(SMALL), np.zeros(9, np.float32), False, [1], 1, 1)


def test_a_record_agrees_with_itself(record):
    """Lives, days and events are written by different code. They must tell one story."""
    lives, days = record.lives, record.days
    born, died, uid = lives["born"], lives["died"], lives["uid"]
    assert (np.diff(uid) != 0).all() and ((died < 0) | (died >= born)).all()
    for tick, alive in zip(days["tick"][::7], days["population"][::7]):
        assert abs(int(((born <= tick) & ((died < 0) | (died > tick))).sum()) - int(alive)) <= 1, tick
    children = lives["mother"] >= 0
    assert children.sum() > 5, "some must have been born"
    birth, gone = dict(zip(uid, born)), dict(zip(uid, died))
    for mother, when in zip(lives["mother"][children], born[children]):
        assert birth[mother] < when and (gone[mother] < 0 or gone[mother] >= when - 1), "a mother lives when she gives birth"
    m = record.moments
    assert (m["energy"] <= 255).all() and set(np.unique(m["uid"])) <= set(uid)


def test_a_record_survives_saving(record, tmp_path):
    record.save(tmp_path / "copy.iso")
    again = Record.load(tmp_path / "copy.iso")
    assert np.array_equal(again.lives["born"], record.lives["born"]) and again.about == record.about
    with pytest.raises(ValueError):
        Record(b"something else entirely")


def test_a_followed_brain_is_written_down_whole(record):
    """Every tick of it, with memory handed on from one tick to the next: that is the loop."""
    t, b = record.thoughts, record.brains
    assert len(t["tick"]) > 100 and set(t["uid"]) == {7} and (np.diff(t["tick"]) == 1).all()
    assert np.array_equal(t["memory_in"][1:], t["memory"][:-1]) and np.abs(t["memory"]).max() > 0.01
    # With memory taken away it answers differently; the first row is the brain at birth.
    assert np.abs(b["again"][1:] - b["unaided"][1:]).max() > 1e-3 and b["tick"][0] < 300


def test_ranges_hold_the_truth():
    """The bootstrap range should hold the true value about 95 times in 100."""
    dice = np.random.default_rng(3)
    hits = 0
    for _ in range(200):
        low, high = experiments.bootstrap(dice.normal(10, 3, 40), times=400)
        hits += low <= 10 <= high
    assert 178 <= hits <= 199
    a = dice.normal(100, 5, 40)
    assert experiments.change(a * 1.2, a)[0] == pytest.approx(0.2)


def test_experiments_run_and_write(tmp_path, stock):
    np.save(tmp_path / "s.npy", stock)
    experiments.run(tmp_path / "s.npy", tmp_path / "e.json", only=("both",), islands=3, ticks=300)
    found = json.loads((tmp_path / "e.json").read_text())["list"]
    assert len(found) == 1 and all(len(a["runs"]) == 3 and a["low"] <= a["mean"] <= a["high"] for a in found[0]["arms"])


def test_what_they_know_is_measured_against_the_truth():
    assert len(NATURES) == LOOKS + 1 and NATURES[5][1] > 0
