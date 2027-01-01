"""Turns what `isosim judge` wrote into the results on the page: python web/results.py [FOLDER] [--play TRAINING PATH]

FOLDER holds islands.tsv and trainings.json. Every number and every title on the page is worked out here from
those two files. The page tells the brain that it plays by its name, and marks the results if they belong to
another one. --play puts the brains of a training, saved in PATH, on the page.
"""
import csv
import json
import random
import re
import struct
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SCHOOL = ROOT / "web/data/school.bin"
DRAWS = 4000  # of islands and trainings, for each 95% range

# What people can choose, as src/evolution/judge.rs counts it: its name, when it helps, and when it does not.
DEEDS = {
    "drink": ("Drink", "when thirsty", "when not"),
    "eat": ("Eat", "when hungry", "when not"),
    "sleep": ("Sleep", "when tired", "when not"),
    "warm": ("Go to a fire or light one", "in the cold", "when warm"),
    "tool": ("Make a tool", "without a sharp one", "with one"),
    "farm": ("Farm", "in spring and summer", "later"),
    "give": ("Give food", "to the hungry", "to others"),
    "hunt": ("Hunt", "when hungry", "when not"),
    "build": ("Build a home", "in the cold", "when warm"),
    "store": ("Store food", "when well fed before winter", "otherwise"),
    "raid": ("Break into a home", "when hungry, with food inside", "otherwise"),
}
CLEARLY = 1.25  # times as often: as by chance, and as where it does not help
PARTS = {"memory": "Memory", "tastes": "Knowing plants by taste", "places": "Knowing places", "blind": "Praise that fits the deed"}


def mean(values):
    return sum(values) / len(values)


def reward():
    """What is rewarded, in the words that stand beside the rule itself."""
    text = (ROOT / "src/agent/comfort.rs").read_text()
    return re.search(r"^//! In a line: (.*)$", text, re.M)[1]


def name_of(numbers):
    """FNV-1a over a brain as it is stored, as in src/evolution/judge.rs and web/src/school.js."""
    name = 0x811C9DC5
    for byte in numbers:
        name = (name ^ byte) * 0x01000193 & 0xFFFFFFFF
    return f"{name:08x}"


def played():
    data = SCHOOL.read_bytes()
    count = int(struct.unpack("<f", data[:4])[0])
    genes = (len(data) - 4 - 4 * count) // count
    return name_of(data[-genes:])


def play(folder):
    """Puts the brains of a training on the page: how many, after how many million steps, and their genes."""
    files = sorted(Path(folder).glob("m*.stock"), key=lambda f: float(f.stem[1:]))
    steps = [float(f.stem[1:]) for f in files]
    bodies = [f.read_bytes()[:-48] for f in files]  # without the body and the generation
    SCHOOL.write_bytes(struct.pack(f"<{len(files) + 1}f", len(files), *steps) + b"".join(bodies))


class Judged:
    """Everything that was judged: a row for each island."""

    def __init__(self, folder):
        self.told = json.loads((folder / "trainings.json").read_text())
        self.told.pop("world", None)
        with open(folder / "islands.tsv") as file:
            self.rows = [self.number(row) for row in csv.DictReader(file, delimiter="\t")]
        self.dice = random.Random(1)
        self.whole = [n for n, t in self.told.items() if not t["without"]]
        self.end = {n: max(r["millions"] for r in self.rows if r["who"] == n) for n in self.told}

    @staticmethod
    def number(row):
        return {k: v if k in ("who", "brain") else float(v) for k, v in row.items()}

    def of(self, who, at=None, size=None):
        at = self.end.get(who, 0) if at is None else at
        return [r for r in self.rows if r["who"] == who and r["millions"] == at and size in (None, r["size"])]

    def points(self):
        """Millions of steps at which every whole training was looked at, and None for the end if they ended apart."""
        common = set.intersection(*({r["millions"] for r in self.rows if r["who"] == n} for n in self.whole))
        apart = len({self.end[n] for n in self.whole}) > 1
        return [*sorted(common), *([None] if apart else [])]

    def clock(self):
        """When those points came, on average over the trainings: in minutes if they were written down."""
        # A brain is saved under its millions of steps with one place after the point.
        saves = [{round(save[0], 1): save[1] / 60 for save in self.told[n]["saves"]} for n in self.whole]
        timed = all(saves)
        if not timed:
            saves = [{r["millions"]: r["millions"] for r in self.rows if r["who"] == n} for n in self.whole]
        ends = [self.end[n] for n in self.whole]
        when = [mean([s[end if p is None else p] for s, end in zip(saves, ends)]) for p in self.points()]
        return when, "minutes" if timed else "million steps"

    def people(self, rows):
        """People alive for every 100 who landed, all sizes of islands counting the same."""
        sizes = {r["size"] for r in rows}
        return mean([mean([100 * r["people"] / r["landed"] for r in rows if r["size"] == s]) for s in sizes])

    @staticmethod
    def often(rows, deed, when="helps"):
        """How many times as often as by chance a deed was chosen, of the times when it was possible."""
        return sum(r[f"{deed} {when} odds"] for r in rows) / max(1e-9, sum(r[f"{deed} {when} lot"] for r in rows))

    def range(self, groups, what, against=None):
        """95% range of a mean over trainings, drawn over trainings and islands together, as a share of another if asked."""

        def draw(groups):
            some = self.dice.choices(groups, k=len(groups))
            return mean([what(self.again(rows)) for rows in some])

        found = sorted(draw(groups) / (draw(against) if against else 1) for _ in range(DRAWS // (4 if against else 1)))
        return found[int(0.025 * len(found))], found[int(0.975 * len(found))]

    def again(self, rows):
        """As many islands of each size, drawn from those there are."""
        out = []
        for size in {r["size"] for r in rows}:
            some = [r for r in rows if r["size"] == size]
            out += self.dice.choices(some, k=len(some))
        return out


def about(j):
    """Which brain this is and how it was trained. What nobody wrote down is left out."""
    names = {j.of(n)[0]["brain"]: n for n in j.whole}
    brain = played()
    me = names.get(brain, j.whole[0])
    told, end = j.told[me], j.end[me]
    out = {"brain": next(b for b, n in names.items() if n == me), "steps": f"{end:g} million"}
    if told["began"]:
        day = time.gmtime(told["began"])
        out["when"] = f"{day.tm_mday} {time.strftime('%B %Y', day)}"
    if told["saves"]:
        _, seconds, lives, islands = told["saves"][-1]
        out |= {"minutes": f"{seconds / 60:.0f}", "cores": told["cores"], "lives": f"{lives:,.0f}", "islands": f"{islands:,.0f}"}
    out["which"] = f"{j.whole.index(me) + 1} of {len(j.whole)}" if len(j.whole) > 1 else ""
    if brain not in names:
        print("The brain on the page is not among those judged: the page will say so. See --play.")
    return out


def beats(j):
    """The main result: people beside chance, the untrained and written rules, on the same islands."""
    trained = [j.of(n) for n in j.whole]
    rows = []
    before = [("Untrained brains", [j.of(n, 0) for n in j.whole], None)] if all(j.of(n, 0) for n in j.whole) else []
    for name, groups, tone in [
        ("Random choice", [j.of("lot")], None),
        *before,
        ("Written rules", [j.of("rules")], 1),
        ("Trained brains" if len(trained) > 1 else "This brain", trained, 0),
    ]:
        low, high = j.range(groups, j.people)
        dots = [round(j.people(g)) for g in groups]
        row = {"name": name, "value": round(mean([j.people(g) for g in groups])), "low": round(low), "high": round(high)}
        rows.append({**row, **({} if tone is None else {"tone": tone}), "dots": dots if len(dots) > 1 else []})
    ours, rules = rows[-1]["value"], rows[-2]["value"]
    low, high = j.range(trained, j.people, [j.of("rules")])
    more = f"{100 * (ours / rules - 1):.0f}%"
    one = len(trained) == 1
    who = "This brain keeps" if one else "Trained brains keep"
    if low > 1:
        title = f"{who} {more} more people alive than hand-written rules"
    elif high < 1:
        title = f"{who} fewer people alive than hand-written rules"
    else:
        title = f"{who} about as many people alive as hand-written rules"
    islands = len({(r["size"], r["seed"]) for r in j.of("rules")})
    many = f"Each dot is one of {len(trained)} separate trainings. " if not one else "One training so far, so the luck of a training is not in the ranges. "
    note = f"{many}{islands} islands that no brain was trained on, a year of six days each. Thin lines: 95% ranges."
    return {"kind": "dots", "title": title, "note": note, "xName": "People alive for every 100 who landed", "rows": rows}


def learning(j):
    """People over the training, beside the written rules."""
    size = 96
    trainings = j.whole
    points = j.points()
    if len(points) < 2:  # only the finished brains were judged
        return
    x, unit = j.clock()
    each = [[j.people(j.of(n, p, size)) for p in points] for n in trainings]
    middle = [mean(v) for v in zip(*each)]
    rules = j.people(j.of("rules", 0, size))
    over = next((k for k in range(len(x)) if all(v > rules for v in middle[k:])), None)
    if over:
        share = (rules - middle[over - 1]) / (middle[over] - middle[over - 1])
        title = f"They pass the hand-written rules after {span(x[over - 1] + share * (x[over] - x[over - 1]), unit)} of training"
    else:
        title = f"{middle[-1] / max(1, middle[0]):.0f} times as many people as before training"
    lines = [{"y": [round(v, 1) for v in y]} for y in each] if len(each) > 1 else []
    series = [*lines, {"name": "Rules", "tone": 1, "y": [round(rules, 1)] * len(x)}, {"name": "Trained", "tone": 0, "y": [round(v, 1) for v in middle]}]
    thin = "Thin lines are the separate trainings. " if lines else ""
    note = f"{thin}Unseen islands of {size} by {size} tiles."
    yield {"kind": "lines", "title": title, "note": note, "xName": unit.capitalize(), "yName": "People for every 100 who landed", "x": [round(v, 2) for v in x], "series": series}


def sizes(j):
    """The same lead on islands of other sizes?"""
    x = sorted({r["size"] for r in j.of("rules")})
    ours = [mean([j.people(j.of(n, None, s)) for n in j.whole]) for s in x]
    rules = [j.people(j.of("rules", 0, s)) for s in x]
    known = max(j.told[j.whole[0]]["sizes"] or [0])
    beyond = [k for k, s in enumerate(x) if s > known]
    ahead = all(ours[k] > rules[k] for k in beyond)
    title = "The lead holds on islands larger than any it trained on" if ahead else "On some larger islands the rules still do better"
    if not known:
        title = "How it goes on islands of other sizes"
    note = f"Trained on islands of up to {known} tiles across." if known else ""
    series = [{"name": "Rules", "tone": 1, "y": [round(v, 1) for v in rules]}, {"name": "Trained", "tone": 0, "y": [round(v, 1) for v in ours]}]
    return {"kind": "lines", "title": title, "note": note, "xName": "Tiles across the island", "yName": "People for every 100 who landed", "x": x, "series": series, "marks": True}


def times(value):
    return f"{value:.0f}×" if value >= 9.5 else f"{value:.1f}×" if value >= 0.095 else f"{value:.2f}×"


def span(value, unit):
    """About how long, in words."""
    whole = round(value)
    return f"about {value:.1f} {unit}" if 0.95 <= value < 2.95 and abs(value - whole) > 0.15 else f"about {whole} {unit if whole != 1 else unit.removesuffix('s')}" if whole else f"less than one {unit.removesuffix('s')}"


def listed(rows, last):
    names = [r["name"].lower() for r in rows]
    return names[0] if len(names) == 1 else f"{', '.join(names[:-1])} {last} {names[-1]}"


def deeds(j):
    """What every training learned, in the order in which it did; what only some of them learned; what is done often, but not
    by need; and what was not learned. Learned is what they choose clearly more often than by chance where it helps, and less often where it does not."""
    size = 96
    points = j.points()
    x, unit = j.clock()
    finished = [j.of(n) for n in j.whole]
    learned, some, habits, missing = [], [], [], []

    def knows(rows, deed):
        """Did one training learn it? Beyond the chance of which islands it was judged on."""
        often = lambda rows: j.often(rows, deed)
        gap = lambda rows: j.often(rows, deed) - j.often(rows, deed, "else")
        clear = often(rows) >= CLEARLY * max(1, j.often(rows, deed, "else"))
        return clear and j.range([rows], often)[0] >= 1 and j.range([rows], gap)[0] > 0

    for deed, (name, helps, not_) in DEEDS.items():
        often = lambda rows: j.often(rows, deed)
        able = [g for g in finished if knows(g, deed)]
        both = [mean([j.often(g, deed, when) for g in able or finished]) for when in ("helps", "else")]
        middle = [mean([often(j.of(n, p, size)) for n in j.whole]) for p in points]
        says = f"{times(both[0])} {helps}, {times(both[1])} {not_}"
        row = {"name": name, "says": says, "y": [round(v, 3) for v in middle]}
        if len(able) < len(finished):
            if able:
                some.append({**row, "says": f"{len(able)} of {len(finished)}: {says}"})
            else:
                always = min(both) >= CLEARLY and j.range(finished, often)[0] >= 1
                (habits if always else missing).append(row)
            continue
        half = (middle[0] + middle[-1]) / 2
        k = next((k for k in range(1, len(points)) if middle[k] >= half), len(points) - 1)
        share = min(1, max(0, (half - middle[k - 1]) / ((middle[k] - middle[k - 1]) or 1)))
        learned.append({**row, "mark": round(x[k - 1] + share * (x[k] - x[k - 1]), 2)})
    learned.sort(key=lambda r: r["mark"])
    chance = "1× is as often as by chance."
    if learned and len(points) < 2:
        title = f"They have learned when to {listed(learned, 'and')}"
        note = f"Chosen more often than by chance where it helps, and clearly less where it does not. {chance}"
        yield {"kind": "list", "title": title, "note": note, "rows": [{k: r[k] for k in ("name", "says", "y")} for r in learned]}
    elif learned:
        early = sum(r["mark"] <= x[1] for r in learned)
        first, last = learned[0]["name"].lower(), learned[-1]["name"].lower()
        title = f"First they learn to {first}, last to {last}" if len(learned) > 1 else f"They have learned to {first} {next(d[1] for d in DEEDS.values() if d[0].lower() == first)}"
        if early > 2:  # nobody looked in between, so their order is not known
            title = f"{early} of the {len(learned)} things they learned came in the first {x[1]:.1g} {unit}"
        note = "Learned: chosen more often than by chance where it helps, and clearly less where it does not. Grey line: 1×, as often as by chance. Dot: half of it learned."
        yield {"kind": "skills", "title": title, "note": note, "xName": unit.capitalize(), "x": [round(v, 2) for v in x], "rows": learned}
    if some:
        title = f"Not every training learns when to {listed(some, 'or')}" if len(some) < 4 else f"{len(some)} things that not every training learns"
        note = f"The recipe is the same, only the start differs. Counted in those that learned it. {chance}"
        yield {"kind": "list", "title": title, "note": note, "rows": some}
    if habits:
        title = f"They {listed(habits, 'and')} often, whether it helps or not"
        yield {"kind": "list", "title": title, "note": f"A habit, but not learned yet. {chance}", "rows": habits}
    if missing:
        title = f"They have not learned to {listed(missing, 'or')}" if len(missing) < 5 else f"{len(missing)} things they have not learned yet"
        note = f"Chosen no more often than by chance where it helps, or just as often where it does not. {chance}"
        yield {"kind": "list", "title": title, "note": note, "rows": missing}


def parts(j):
    """What a part of the mind is worth: brains trained without it, on the same islands."""
    without = {}
    for name, told in j.told.items():
        for part in told["without"]:
            without.setdefault(part, []).append(j.of(name))
    whole = [j.of(n) for n in j.whole]
    rows = []
    for part, groups in without.items():
        low, high = j.range(whole, j.people, groups)
        value = mean([j.people(g) for g in whole]) / mean([j.people(g) for g in groups])
        rows.append({"name": PARTS.get(part, part.capitalize()), **{k: round(100 * (v - 1)) for k, v in [("value", value), ("low", low), ("high", high)]}})
    if not rows:
        return
    rows.sort(key=lambda r: -r["value"])
    sure = [r for r in rows if r["low"] > 0]
    title = f"{sure[0]['name']} is worth {sure[0]['value']}% more people" if sure else "No single part of the mind has proved its worth yet"
    fewest = min(len(g) for g in without.values())
    note = f"Against {fewest} trainings without each part. Grey: may be chance."
    yield {"kind": "bars", "title": title, "note": note, "percent": True, "xName": "More people with it than without", "rows": rows}


def tree(folder):
    """The family tree of brains, once a tournament has written one: tree.json, see web/src/tree.js."""
    if (folder / "tree.json").exists():
        yield {"kind": "tree", **json.loads((folder / "tree.json").read_text())}


if __name__ == "__main__":
    args = sys.argv[1:]
    if "--play" in args:
        play(args[args.index("--play") + 1])
        del args[args.index("--play") : args.index("--play") + 2]
    folder = Path(args[0]) if args else ROOT / "results/page"
    judged = Judged(folder)
    cards = [beats(judged), *learning(judged), *deeds(judged), sizes(judged), *parts(judged), *tree(folder)]
    (ROOT / "web/data/results.json").write_text(json.dumps({"about": about(judged), "reward": reward(), "cards": cards}))
    for card in cards:
        print(card["title"])
