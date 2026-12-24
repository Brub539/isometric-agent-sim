"""The usual way, for comparison: one network for everybody, trained on everybody's experience with PPO.

It sees and may do exactly what the evolved brains can, on the same kind of islands. What differs is the teacher: PPO
pools what 2,048 foragers live through and is given a reward that a programmer wrote. The network is frozen once it is
trained. It can be given the notebook that evolved brains have, of tastes, fears, places and others (``notes``). Without
that it remembers nothing, and can only hold what is true on every island.

    python -m isosim baseline --steps 3e8 --out ppo.npy
"""
import json
import time
from pathlib import Path

import numpy as np

from .nursery import FIXED
from .simulation import rust, rust_settings


def train(out, steps, seed=1, islands=64, notes=False):
    """Trains for this many forager-steps. Saves the weights, and the learning curve beside them."""
    out = Path(out)
    out.parent.mkdir(parents=True, exist_ok=True)
    trainer, history, began, done = rust.Ppo(rust_settings(FIXED), islands, seed, int(steps), notes), [], time.time(), 0
    while done < steps:
        done, life = trainer.run(20)
        history.append({"steps": done, "life": life, "seconds": round(time.time() - began, 1)})
        print(f"steps {done / 1e6:7.1f}M  life {life:6.0f}  {done / (time.time() - began):8.0f} steps/s", flush=True)
        np.save(out, trainer.weights())
        out.with_suffix(".json").write_text(json.dumps(history))


def test(weights, seeds, settle, ticks, notes=False, settings=FIXED):
    """Ticks lived per death on each island."""
    lived, dead = np.array(rust.ppo_test(rust_settings(settings), np.load(weights), notes, seeds, settle, ticks)).T
    return lived / np.maximum(dead, 1)
