"""Evolving brains: many islands with a fixed population each, side by side in Rust.

Every ``stay`` ticks everybody moves to new islands with new hidden facts. What was learned is left behind and
what was inherited is not, so instinct can only hold what is true everywhere.

    python -m isosim evolve --ticks 200000 --out founders.npy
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


def nursery(seed, islands, stock=None, settings=Settings(slots=32, without=("births",)), brain=WHOLE, inherit=PARENTS, rate=0.01, size=0.3):
    if stock is None:
        stock = np.zeros((0, rust.GENOME), np.float32)
    return rust.Nursery(rust_settings(settings), seed, islands, settings.slots, np.ascontiguousarray(stock, np.float32), (brain, inherit, rate, size))


def evolve(out, ticks, seed=1, islands=64, stock=None, keep=(), settings=Settings(slots=32, without=("births",)), **ways):
    """Evolves brains and saves everyone alive at the end. ``keep`` lists ticks at which to save a copy on the way."""
    out, keep = Path(out), sorted(keep)
    out.parent.mkdir(parents=True, exist_ok=True)
    pens, history, began = nursery(seed, islands, stock, settings, **ways), [], time.time()
    for turn in range(ticks // STAY):
        report = pens.run(STAY)
        dead = sum(report["deaths"])
        history.append({"tick": report["tick"], "life": report["lived"] / max(1, dead), "born_knowing": report["inborn"], "knows": report["known"],
                        "units": report["units"], "deaths": report["deaths"], "steps": report["lived"], "seconds": round(time.time() - began, 1)})
        print(f"tick {report['tick']:>7}  life {history[-1]['life']:6.0f}  knows {report['known'][0]:.3f}  (born knowing {report['inborn'][0]:+.3f})", flush=True)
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
