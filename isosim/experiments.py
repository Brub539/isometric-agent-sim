"""Does each part matter? The same brains, on the same islands, with one thing changed.

The measure was fixed before any of these ran: ticks lived per death over MEASURED ticks, after SETTLED ticks to let
the first shock pass, in a fixed population of 32 on each of ISLANDS islands that no brain was evolved on. Newcomers
are unchanged copies from the stock, so evolution stands still. Ranges are 95% bootstrap ranges over islands. Every
comparison is made island by island, since islands differ more than brains do.

    python -m isosim experiments --stock founders.npy
"""
import json
from pathlib import Path

import numpy as np

from . import baseline
from .agent import controllers
from .biology import report
from .nursery import (CHEMISTRY, COSTS, CURIOUS, KNOWS_PEOPLE, KNOWS_PLACES, KNOWS_TASTES, LEARNS, NOTHING, REMEMBERS, STOCK, WANTS, WATCHES,
                      WHOLE, island, nursery, trial)
from .recording import Record
from .settings import DAY, Settings
from .simulation import rust, rust_settings

ISLANDS, SETTLED, MEASURED, SEED = 40, 1500, 6000, 900_001
FIXED = Settings(slots=32, without=("births",))
LEARNING = LEARNS | WATCHES | KNOWS_TASTES | KNOWS_PLACES | KNOWS_PEOPLE | REMEMBERS


def bootstrap(values, statistic=np.mean, times=4000):
    """The range that holds the statistic 95 times in 100 when islands are drawn again and again."""
    dice, n = np.random.default_rng(0), len(values)
    drawn = np.array([statistic(values[dice.integers(0, n, n)]) for _ in range(times)])
    return float(np.quantile(drawn, 0.025)), float(np.quantile(drawn, 0.975))


def change(a, b):
    """How much longer lives are in a than in b, as a share, with its range. Both are lists over the same islands."""
    pairs = np.stack([a, b], 1)

    def ratio(p):
        return p[:, 0].mean() / p[:, 1].mean() - 1.0
    return (float(ratio(pairs)), *bootstrap(pairs, ratio))


def arm(name, values, plain=False):
    low, high = bootstrap(values)
    return {"name": name, "mean": float(values.mean()), "low": low, "high": high, "runs": [round(float(v), 4) for v in values], "plain": plain}


def said(share):
    value, low, high = share
    clear = low > 0 or high < 0
    return f"{value:+.0%} ({low:+.0%} to {high:+.0%})" + ("" if clear else ", which could be chance")


class Bench:
    def __init__(self, stock, islands=ISLANDS, ticks=MEASURED, networks=()):
        self.stock, self.islands, self.ticks, self.networks, self.done = stock, islands, ticks, networks, {}
        self.seeds = [(SEED * 1_000_003 + k) % 2**64 for k in range(islands)]

    def life(self, stock="evolved", brain=WHOLE, settings=FIXED, **ways):
        """Ticks lived per death, one number per island. Remembers what it has already worked out."""
        key = (stock, brain, settings, tuple(sorted(ways.items())))
        if key not in self.done:
            genes = self.stock if stock == "evolved" else None if stock == "random" else np.load(stock)
            ways = {**ways, **({"inherit": NOTHING} if stock == "random" else {})}
            self.done[key] = trial(genes, SEED, self.islands, self.ticks, SETTLED, brain=brain, settings=settings, **ways)
        return self.done[key]

    def by_hand(self, kind, told):
        """The same islands with hand-written agents. They cannot start with a settled population, so they get one here too."""
        total = [rust.trial(rust_settings(FIXED), self.seeds, [(kind, told)], [0] * 32, t, t) for t in (SETTLED, SETTLED + self.ticks)]
        lived = [np.array(o["lived"])[:, 0] for o in total]
        dead = [np.bincount(np.array(o["lives"]).reshape(-1, 4)[:, 0], minlength=self.islands) for o in total]
        return (lived[1] - lived[0]) / np.maximum(1, dead[1] - dead[0])


def both(b):
    """P1: evolution, learning, both, neither."""
    runs = {(e, l): b.life("evolved" if e else "random", WHOLE if l else WHOLE & ~LEARNING)[0] for e in (True, False) for l in (True, False)}
    more = change(runs[True, True], runs[True, False])
    alone = change(runs[False, True], runs[False, False])
    return {
        "question": "Do evolution and learning add up?", "unit": "Ticks lived per death",
        "arms": [arm("Both", runs[True, True]), arm("Evolution only", runs[True, False]), arm("Learning only", runs[False, True]), arm("Neither", runs[False, False], True)],
        "answer": f"For evolved brains, learning changes length of life by {said(more)}. For random brains, by {said(alone)}.",
        "how": "Learning off means nothing is changed or remembered in life: no learning from reward, no copying, no memory of tastes, places, others, or the last moments.",
    }


def named(names):
    return ", ".join(n if n[:2].isupper() else n[0].lower() + n[1:] for n in names)


def against_hand(b):
    """The bar: agents written by hand, told nothing, or told every hidden fact."""
    ours = b.life()[0]
    hand = {"Reflexes, by hand": (controllers.REFLEX, 0), "Planner told nothing": (controllers.PLANNER, 0), "Naturalist, by hand": (controllers.NATURALIST, 0),
            "Planner told every fact": (controllers.PLANNER, controllers.EVERYTHING)}
    runs = {name: b.by_hand(*mind) for name, mind in hand.items()}
    for file, name, notes in zip(b.networks, ("PPO", "PPO with a notebook"), (False, True)):
        if file:
            runs[name] = baseline.test(file, b.seeds, SETTLED, b.ticks, notes)
    beats = [name for name, v in runs.items() if change(ours, v)[1] > 0]
    loses = [name for name, v in runs.items() if change(ours, v)[2] < 0]
    return {
        "question": "How good are they, next to other ways of making an agent?", "unit": "Ticks lived per death",
        "arms": [arm("Evolved, and learning", ours), *(arm(name, v, True) for name, v in runs.items())],
        "answer": " ".join(([f"They outlive: {named(beats)}."] if beats else []) + ([f"They fall short of: {named(loses)}."] if loses else [])),
        "how": "PPO is one network that everybody shares, trained for 60 million steps, as long as the school alone; the living islands came after that. The notebook is the same memory for tastes, places and others that the evolved brains have. The naturalist is written by hand and learns by fixed rules. The planner told every fact knows what no forager can know at birth: which plants kill, which waters last, which animals hunt. It shows what knowing would be worth, not what a brain could find out.",
    }


BRAIN = {"Learning from reward": LEARNS, "Memory for tastes": KNOWS_TASTES, "Copying elders": WATCHES, "Curiosity": CURIOUS, "Working memory": REMEMBERS,
         "Memory for places": KNOWS_PLACES, "Memory for others": KNOWS_PEOPLE, "Choosing when to learn": CHEMISTRY, "Wants that evolved": WANTS, "Thinking costs energy": COSTS}


def without(b, title, question, how, runs, whole):
    """What is lost when each part is switched off, one at a time."""
    rows = []
    for name, values in runs.items():
        share = change(whole, values)
        rows.append({"name": name, "mean": share[0] * 100, "low": share[1] * 100, "high": share[2] * 100, "runs": [round(float(x / y - 1) * 100, 2) for x, y in zip(whole, values)], "plain": share[1] <= 0 <= share[2]})
    rows.sort(key=lambda r: -r["mean"])
    helps, harms = [r["name"].lower() for r in rows if r["low"] > 0], [r["name"].lower() for r in rows if r["high"] < 0]
    return {"question": question, "unit": title, "arms": rows, "how": how,
            "answer": (f"These lengthen life: {', '.join(helps)}." if helps else "None of them clearly lengthens life.") + (f" These shorten it: {', '.join(harms)}." if harms else "")}


def brain_parts(b):
    """P7: each part of the brain, switched off in brains that evolved with it."""
    return without(b, "Life gained by having it, in percent", "Which parts of the brain earn their keep?",
                   "Each part is switched off alone, in brains that evolved with it. Grey bars could be chance.",
                   {name: b.life(brain=WHOLE & ~bit)[0] for name, bit in BRAIN.items()}, b.life()[0])


WORLD = {"sexes": "Two sexes", "ageing": "Ageing", "genes": "Body genes", "social": "Giving and company", "sun": "Day and night", "temperature": "Heat and cold", "thirst": "Thirst", "seasons": "Seasons",
         "weather": "Storms and droughts", "soil": "Soil that tires", "slopes": "Steep slopes", "disease": "Disease", "animals": "Animals", "shuffled_plants": "Plants that differ by island",
         "shuffled_places": "Waters that differ by island", "shuffled_animals": "Animals that differ by island", "faces": "Faces", "hidden_body": "Own body unknown", "calls": "Calls",
         "treatments": "Treating food", "building": "Fire and building"}


def world_parts(b):
    """Every rule of the world, switched off alone. A rule nobody notices is only decoration."""
    return without(b, "Life gained by having it, in percent", "Which rules of the world matter to them?",
                   "Each rule is switched off alone. A negative number is a rule that makes life harder. Grey bars could be chance.",
                   {title: b.life(settings=FIXED.but(without=("births", part)))[0] for part, title in WORLD.items()}, b.life()[0])


def stages(b, brains):
    """P2 and P3: the brains each stage of training left behind, side by side in the same fresh world, learning on and off."""
    if not brains:
        return None
    on, off = [{name: b.life(str(p), part)[0] for name, p in brains} for part in (WHOLE, WHOLE & ~LEARNING)]
    names = list(on)
    return {
        "question": "What did each stage of training add?", "unit": "Ticks lived per death", "arms": [a for n in names for a in (arm(n, on[n]), arm("without learning", off[n], True))],
        "answer": " ".join(f"{b_} against {a_[0].lower() + a_[1:]}: {said(change(on[b_], on[a_]))}." for a_, b_ in zip(names, names[1:])),
        "how": "All are raised on the same fresh islands, so an easier world can't explain the difference. The grey bars are the same brains with learning switched off.",
    }


def knowing(b):
    """Room to learn: what each kind of hidden fact is worth to a planner written by hand, told all but that one."""
    subjects = {"Plants": controllers.KNOWS_PLANTS, "Places and seasons": controllers.KNOWS_PLACES, "Dangerous animals": controllers.KNOWS_DANGER,
                "Other foragers": controllers.KNOWS_OTHERS, "One's own body": controllers.KNOWS_BODY, "What calls mean": controllers.KNOWS_CALLS}
    every = b.by_hand(controllers.PLANNER, controllers.EVERYTHING)
    found = without(b, "Life gained by knowing it, in percent", "What is there worth knowing?", "", {name: b.by_hand(controllers.PLANNER, controllers.EVERYTHING & ~bit) for name, bit in subjects.items()}, every)
    whole = change(every, b.by_hand(controllers.PLANNER, 0))
    return {**found, "answer": f"A planner told every hidden fact lives {said(whole)} longer than the same planner told none.",
            "how": "A planner written by hand, told all facts but one kind. This shows what knowing is worth on these islands. It does not show that a brain could find it out."}


def twins(b, pair):
    """P1, strictly: brains that evolved with learning against brains that evolved without it, for equally long."""
    if not pair:
        return None
    having, never = pair
    runs = {"Evolved with learning": b.life(having)[0], "The same, learning switched off": b.life(having, WHOLE & ~LEARNING)[0], "Evolved without learning": b.life(never, WHOLE & ~LEARNING)[0]}
    first, _, last = runs.values()
    return {
        "question": "Is it worth learning at all, or would instinct alone do?", "unit": "Ticks lived per death", "arms": [arm(name, v, k == 1) for k, (name, v) in enumerate(runs.items())],
        "answer": f"After equally long evolution, brains that could learn live {said(change(first, last))} longer than brains that never could.",
        "how": "Switching learning off in a brain that evolved with it is unfair to it, since it was never selected for doing without. So a twin evolved for just as long with learning off from the start.",
    }


def training(curves):
    """What the training runs wrote down as they went. curves: [(name, [history files, one after the other])]."""
    out = {"curves": []}
    for name, files in curves:
        steps, life, deaths, done = [], [], [], 0
        for file in files:
            rows = json.loads(Path(file).read_text())
            for row in rows:
                # The baseline counts all steps so far; evolution counts those of each turn.
                done = row["steps"] if "deaths" not in row else done + row["steps"]
                steps.append(done)
                life.append(round(row["life"], 1))
                if "deaths" in row:
                    deaths.append(row["deaths"])
        out["curves"].append({"name": name, "steps": steps, "life": life})
        if deaths and "deaths" not in out:
            out["deaths"] = {"steps": steps, "causes": deaths}
    return out


def lasting(b, days=20, islands=24):
    """Nobody is replaced here: a people lasts only if enough children grow up. Genes are inherited, with mutations."""
    runs, end = {}, {}
    for name, stock, brain in (("Learning", b.stock, WHOLE), ("Learning switched off", b.stock, WHOLE & ~LEARNING), ("Random brains", None, WHOLE)):
        pens = nursery(SEED + 2, islands, stock, island(64), brain, rate=0.01, size=0.1)
        pens.run((days - 2) * DAY)
        last = pens.run(2 * DAY)["each"]
        runs[name] = np.array([lived for lived, *_ in last]) / (2 * DAY)
        end[name] = int(sum(v == 0 for v in runs[name]))
    whole, off, _ = runs.values()
    return {
        "question": "Do whole peoples last?", "unit": f"Foragers alive on an island after {days} days", "arms": [arm(name, v, k > 0) for k, (name, v) in enumerate(runs.items())],
        "answer": f"After {days} days, {islands - end['Learning']} of {islands} islands still have people, about {whole.mean():.0f} on each. With learning switched off it is {islands - end['Learning switched off']}, with {off.mean():.0f} on each. Random brains last on {islands - end['Random brains']}.",
        "how": "Islands of 64 by 64 tiles that nobody was trained on, each begun with about 130 founders. Children are born, grow up and have children; nobody is replaced.",
    }


def drift(b, three):
    """P4: the same history with parents drawn by lot. A change that shows up there too is not selection."""
    if not three:
        return None
    runs = dict(zip(("Where both began", "Parents by success", "Parents by lot"), (b.life(f)[0] for f in three)))
    _, bred, lot = runs.values()
    return {
        "question": "Does choosing the parents help?", "unit": "Ticks lived per death", "arms": [arm(name, v, k != 1) for k, (name, v) in enumerate(runs.items())],
        "answer": f"After equally long breeding, choosing parents by success instead of by lot changed length of life by {said(change(bred, lot))}.",
        "how": "Both lines had the same islands, births and mutations. In one, long and well-fed lives had more children. In the other, a lottery among whoever was alive decided, so living long still helped there.",
    }


def upheaval(b, step=250, before=8, after=16):
    """P5: every hidden fact changes under their feet. Who finds out within a life?"""
    lines = []
    for name, brain in (("Learning", WHOLE), ("Learning off", WHOLE & ~LEARNING)):
        pens = nursery(SEED + 1, b.islands, b.stock, FIXED, brain, inherit=STOCK)
        pens.run(SETTLED)
        seen = [pens.run(step)["known"][0] for _ in range(before)]
        pens.upheaval()
        lines.append((name, seen + [pens.run(step)["known"][0] for _ in range(after)]))
    on = lines[0][1]
    calm, hit, end = float(np.mean(on[before - 4:before])), min(on[before:before + 4]), float(np.mean(on[-4:]))
    back = f"and {after * step} ticks later it is back at {end:.2f}" if end > hit + 0.5 * (calm - hit) else f"and {after * step} ticks later it has only come back to {end:.2f}"
    return {
        "question": "What if everything they know turns out wrong?", "unit": "How much likelier they are to eat what feeds than what poisons",
        "answer": f"Their knowledge of plants stands at {calm:.2f}. When every plant trades places it drops to {hit:.2f}, {back}. Without learning it stays at {abs(float(np.mean(lines[1][1]))):.2f}. All of these are small: 1 would be perfect.",
        "how": "A value of 0 means they cannot tell good from bad. Newcomers keep arriving with blank memories, so nobody can know everything for long.",
        "x": [(k + 1 - before) * step for k in range(before + after)], "lines": [{"name": n, "y": [round(float(v), 4) for v in y]} for n, y in lines],
    }


def run(stock, out, trained=(), networks=(), pair=None, three=None, curves=(), living=None, only=None, islands=ISLANDS, ticks=MEASURED):
    """Runs them all and writes what web/ shows."""
    b, found = Bench(np.load(stock), islands, ticks, networks), []
    for test in (against_hand, knowing, both, lambda bench: twins(bench, pair), lasting, upheaval, lambda bench: drift(bench, three), brain_parts, world_parts, lambda bench: stages(bench, trained)):
        if only and test.__name__ not in only:
            continue
        result = test(b)
        if result:
            found.append(result)
            print(f"\n{result['question']}\n  {result['answer']}")
            for a in result.get("arms", ()):
                print(f"  {a['name']:<40}{a['mean']:9.1f}   {a['low']:9.1f} to {a['high']:.1f}")
    about = (f"Each answer compares the same brains on the same {islands} islands, none of which they were evolved on, with one thing changed. "
             "The measure is ticks lived per death, fixed before the first run. Lines show the 95% range over islands.")
    more = {"training": training(curves)} if curves else {}
    if living:
        more["biology"] = report(Record.load(living))
    Path(out).write_text(json.dumps({"about": about, "list": found, **more}))
