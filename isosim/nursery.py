"""Evolving brains: many islands with a fixed population each, side by side in Rust.

Every ``stay`` ticks everybody moves to new islands with new hidden facts. What was learned is left behind and
what was inherited is not, so instinct can only hold what is true everywhere.

Three stages. School trains one genome by gradient, through the brain that grows from it: that finds the instincts
that help on every island, many times faster than selection does. Then a fixed population evolves from it, with brains
that learn as they live: whoever dies is replaced by a grown child of two parents chosen for long lives and full
stomachs. In the last stage nobody is replaced or chosen. Islands live with births and deaths, and when everybody moves
on, those who are still alive anywhere are the ones who can. Growing up, courting and raising children only count there.

    python -m isosim school --out school.npy
    python -m isosim evolve --stock school.npy --out settled.npy
    python -m isosim evolve --living --stock settled.npy --out founders.npy
"""
import json
import time
from pathlib import Path

import numpy as np

from .settings import Settings
from .simulation import rust, rust_settings

# The parts of a brain, as bits. engine/src/learning/mind.rs explains each.
LEARNS, WANTS, CHEMISTRY, CURIOUS, WATCHES, COSTS, REMEMBERS, KNOWS_PLACES, KNOWS_PEOPLE, KNOWS_TASTES = (1 << k for k in range(10))
WHOLE = 1023
NOTHING, PARENTS, STOCK = range(3)          # where a newcomer's genes come from
STAY = 3000


FIXED = Settings(slots=32, without=("births",))


def nursery(seed, islands, stock=None, settings=FIXED, brain=WHOLE, inherit=PARENTS, rate=0.01, size=0.1):
    if stock is None:
        stock = np.zeros((0, rust.GENOME), np.float32)
    founders = settings.slots if "births" in settings.without else round(settings.slots * 0.7)
    return rust.Nursery(rust_settings(settings), seed, islands, founders, np.ascontiguousarray(stock, np.float32), (brain, inherit, rate, size))


def school(out, steps, seed=1, islands=64, kin=256, stock=None, settings=FIXED):
    """Trains a genome with PPO, and saves a family of founders: that genome with small differences, in bodies of all kinds.

    Goes on from the first genome of ``stock`` if there is one. On ``island(48)`` it also teaches growing up, courting and
    raising children, since those only count where children are born.
    """
    from .baseline import watch
    pupils, dice = rust.School(rust_settings(settings), islands, seed, int(steps), None if stock is None else stock[:1]), np.random.default_rng(seed)

    def family():
        many = np.repeat(pupils.genome()[None], kin, 0)
        many[1:, :rust.BODY] += dice.normal(0, 0.02, (kin - 1, rust.BODY))
        many[:, rust.BODY:] = dice.random((kin, rust.GENOME - rust.BODY))
        return many.astype(np.float32)
    watch(pupils, steps, out, family)


def evolve(out, ticks, seed=1, islands=64, stock=None, keep=(), settings=FIXED, **ways):
    """Evolves brains and saves everyone alive at the end. ``keep`` lists ticks at which to save a copy on the way."""
    out, keep = Path(out), sorted(keep)
    out.parent.mkdir(parents=True, exist_ok=True)
    pens, history, began = nursery(seed, islands, stock, settings, **ways), [], time.time()
    for turn in range(ticks // STAY):
        report = pens.run(STAY)
        dead = sum(report["deaths"])
        history.append({"tick": report["tick"], "life": report["lived"] / max(1, dead), "alive": report["alive"], "children": report["children"], "born_knowing": report["inborn"], "knows": report["known"],
                        "units": report["units"], "deaths": report["deaths"], "steps": report["lived"], "seconds": round(time.time() - began, 1)})
        print(f"tick {report['tick']:>7}  life {history[-1]['life']:6.0f}  alive {report['alive']:5}  children {report['children']:5}  knows {report['known'][0]:.3f}  (born knowing {report['inborn'][0]:+.3f})", flush=True)
        if keep and report["tick"] >= keep[0]:
            np.save(out.with_name(f"{out.stem}_{keep.pop(0)}.npy"), pens.genomes())
        if (turn + 1) % 10 == 0:
            np.save(out, pens.genomes())
            out.with_suffix(".json").write_text(json.dumps(history))
        if turn + 1 < ticks // STAY:
            pens.move_on()
    np.save(out, pens.genomes())
    out.with_suffix(".json").write_text(json.dumps(history))


def trial(stock, seed, islands=24, ticks=6000, settle=0, **ways):
    """How a stock of brains does on islands it has never seen, with evolution standing still.

    Returns one row per island: ticks lived per death, and what they learned of plants. The same seed gives the same
    islands, so two trials can be compared island by island.
    """
    pens = nursery(seed, islands, stock, **{"inherit": STOCK, **ways})
    if settle:
        pens.run(settle)
    lived, dead, learned = np.array(pens.run(ticks)["each"]).T
    return lived / np.maximum(dead, 1), learned


def read_stock(path):
    """Genomes from a file written by ``evolve``, or from the packed founders of the page. None gives None."""
    if path is None:
        return None
    if Path(path).suffix == ".npy":
        return np.load(path)
    return (np.fromfile(path, "<i2") / 8192).astype(np.float32).reshape(-1, rust.GENOME)


def write_founders(stock, path, most=96, seed=0):
    """Packs a sample of genomes for the page: 8192 to one, in 16 bits, which is finer than one mutation by far."""
    rows = np.random.default_rng(seed).permutation(len(stock))[:most]
    np.clip(np.round(stock[rows] * 8192), -32768, 32767).astype("<i2").tofile(path)


def island(size=96, shape="island"):
    """Settings for a living island of about this many tiles across: room, food and animals grow with its area."""
    area = size * size / 96**2
    return Settings(width=size, height=size, shape=shape, slots=max(48, round(420 * area)), food=round(2700 * area), animals=round(108 * area))


def live(out, stock, ticks, seed=1, size=96, shape="island", rhythm=(25, 125, 25), follow=(-1, 0, 0, 0), brain=WHOLE, **changes):
    """A living island: nobody is replaced, so there are only as many foragers as are born. Returns how many are left."""
    settings = island(size, shape).but(**changes)
    c = rust.Colony(rust_settings(settings), seed, round(settings.slots * 0.7), np.ascontiguousarray(stock, np.float32), (brain, PARENTS, 0.01, 0.1))
    c.record(rhythm, follow)
    alive = 0
    for _ in range(0, ticks, 1000):
        alive = c.run(1000)
        print(alive, end=" ", flush=True)
        if not alive:
            break
    print()
    Path(out).write_bytes(c.recorded())
    return alive
