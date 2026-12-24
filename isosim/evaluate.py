"""The fair fight.

* Test islands come from a seed range that training and tuning never touch.
* Every policy gets the same islands, the same births and the same food, so scores are paired.
* Only first lives count. The dead are replaced to keep the crowding equal, but replacements are
  not scored, because short lives would otherwise be counted more often than long ones.
* The uncertainty is a bootstrap over islands, not over agents: agents on one island share their fate.
"""
import numpy as np

from . import engine, heuristics, policy

L, G, P, W = heuristics.LEARNED, heuristics.GREEDY, heuristics.PLANNER, heuristics.WANDER
AGENTS = 12

# What the network was trained for, then conditions it was not.
CONDITIONS = {
    "as trained": {},
    "scarce food": dict(regrow=0.05),
    "plenty of food": dict(regrow=0.30),
    "larger islands, 48x48": dict(w=48, h=48, regrow=0.30, food=80),
    "small islands, 20x20": dict(w=20, h=20, regrow=0.10, food=14),
}


def run(minds, seeds, params, **world):
    world.setdefault("regrow", engine.REGROW)
    return engine.rust.evaluate(np.array(minds, np.uint8), seeds, params, **world)


def interval(per_world, rounds=2000):
    """Mean and 95% bootstrap interval over islands."""
    dice = np.random.default_rng(0)
    per_world = np.asarray(per_world)
    picks = dice.integers(0, len(per_world), (rounds, len(per_world)))
    means = per_world[picks].mean(axis=1)
    return float(per_world.mean()), float(np.percentile(means, 2.5)), float(np.percentile(means, 97.5))


def compare(params, seeds, **world):
    """Each policy with an island to itself, then sharing islands with one rival."""
    out = {"alone": {}, "shared": {}}
    for kind in (L, P, G, W):
        r = run([kind] * AGENTS, seeds, params, **world)
        out["alone"][heuristics.NAMES[kind]] = dict(
            life=interval(r[..., 0].mean(axis=1)), old_age=float((r[..., 1] == 2).mean()),
            bite=float(r[..., 2].sum() / max(1, r[..., 3].sum())))
    for a, b in ((L, G), (L, P), (P, G)):
        # Seats alternate, and every island is played both ways round, so nobody owns the better births.
        r1, r2 = run([a, b] * (AGENTS // 2), seeds, params, **world), run([b, a] * (AGENTS // 2), seeds, params, **world)
        life_a = (r1[:, 0::2, 0].mean(axis=1) + r2[:, 1::2, 0].mean(axis=1)) / 2
        life_b = (r1[:, 1::2, 0].mean(axis=1) + r2[:, 0::2, 0].mean(axis=1)) / 2
        out["shared"][f"{heuristics.NAMES[a]} vs {heuristics.NAMES[b]}"] = dict(
            a=interval(life_a), b=interval(life_b), gap=interval(life_a - life_b), wins=float((life_a > life_b).mean()))
    return out


def report(model=None, worlds=512):
    net = policy.load(model)[0][-1]
    seeds = np.arange(worlds, dtype=np.uint64) + engine.TEST
    result = {"worlds": worlds, "agents": AGENTS, "decisions trained on": net.steps, "conditions": {}}
    f = lambda v: f"{v[0]:5.0f} ({v[1]:.0f} to {v[2]:.0f})"
    for name, world in CONDITIONS.items():
        r = result["conditions"][name] = compare(net.params, seeds, **world)
        print(f"\n{name}: average length of a life in ticks, 1500 at most, {worlds} test islands")
        for who, v in r["alone"].items():
            print(f"  alone    {who:<20}{f(v['life'])}   {100 * v['old_age']:3.0f}% reach old age, {v['bite']:.0f} energy a meal")
        for who, v in r["shared"].items():
            print(f"  shared   {who:<20}{f(v['a'])}  against {f(v['b'])}   wins {100 * v['wins']:.0f}% of islands")
    return result
