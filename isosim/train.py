"""Trains the network and keeps snapshots along the way, for the app's learning curve."""
import time

import numpy as np

from . import engine, heuristics, policy

# Chosen on validation islands. See the README for what was tried.
SETTINGS = dict(worlds=256, horizon=32, epochs=2, minibatch=8192, lr=1e-3, gamma=0.998, lam=0.95,
                entropy_coef=0.005, hidden=64, regrow=(0.05, 0.25),
                reward_alive=0.02, reward_food=0.1, reward_starved=1.0)
AGENTS = 12
MARKS = (0, 0.5e6, 1e6, 2e6, 4e6, 8e6, 15e6, 30e6)      # when to keep a snapshot, besides the end


def validation_life(kind, params=None, worlds=64):
    seeds = np.arange(worlds, dtype=np.uint64) + engine.VALIDATION
    return float(engine.rust.evaluate(np.full(AGENTS, kind, np.uint8), seeds, params, regrow=engine.REGROW)[..., 0].mean())


def train(out, steps, seed=0, threads=0, quiet=False):
    say = (lambda *_: None) if quiet else print
    trainer = engine.rust.Trainer(seed, threads=threads, agents=AGENTS, total_steps=steps, **SETTINGS)
    marks = [m for m in MARKS if m < steps]
    snapshots, curve, done, spent = {}, [], 0, 0.0
    say(f"training on {trainer.threads} threads, {steps / 1e6:.0f}M decisions, seed {seed}")
    while True:
        if (marks and done >= marks[0]) or done >= steps:
            if marks:
                marks.pop(0)
            snapshots[done] = trainer.params()
            curve.append((done, round(validation_life(heuristics.LEARNED, snapshots[done]), 1)))
            say(f"{spent:7.1f}s  {done / 1e6:6.1f}M decisions   average life on validation islands {curve[-1][1]:6.0f}")
        if done >= steps:
            break
        start = time.perf_counter()
        done = trainer.iterate()["steps"]
        spent += time.perf_counter() - start
    baselines = {heuristics.NAMES[k]: round(validation_life(k), 1) for k in (heuristics.GREEDY, heuristics.PLANNER)}
    say("for comparison: " + ", ".join(f"{k} {v:.0f}" for k, v in baselines.items()))
    policy.save(out, snapshots, curve=curve, baselines=baselines, training=dict(SETTINGS), seed=seed,
                seconds=round(spent, 1), threads=trainer.threads)
    say(f"saved {out}")
    return curve
