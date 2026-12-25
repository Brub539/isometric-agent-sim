"""Turns what isosim printed, kept in results/, into the charts of the page: python web/results.py"""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RUNS = ["run1", "run2", "run3"]
SURE = 1.96  # standard errors on each side of 95%
NAMES = {"tastes": "Taste", "hidden_facts": "Unknown plants"}


def read(name):
    return (ROOT / "results" / f"{name}.txt").read_text().splitlines()


def exam(run):
    """What a brain did after each stage of its training: { millions of steps: { measure: value } }."""
    head, *lines = read(run)
    names = ["life", "", "people", "", "lasting", "of", *re.split(r"\s{2,}", head.split("lasting")[1].strip())]
    out = {}
    for line in lines:
        steps = re.search(r"m(\d+\.\d)\.stock", line)
        out[float(steps[1])] = dict(zip(names, map(float, re.findall(r"[\d.]+", line[steps.end():]))))
    return out


def lines(title, key, what, series, **more):
    return {"kind": "lines", "title": title, "key": key, "xName": "Million steps", "yName": what, "series": series, **more}


def learning(runs, blind):
    """Life, what is picked up, and what people do to each other, as training goes on."""
    steps = sorted(runs[0])
    mean = lambda measure, scale=1: [round(scale * sum(r[s][measure] for r in runs) / len(runs), 3) for s in steps]
    life = [{"y": [r[s]["life"] for s in steps]} for r in runs]
    life += [{"name": "Trained", "tone": 0, "y": mean("life")}, {"name": "Blind", "y": [blind[s]["life"] for s in steps]}]
    gain = mean("life")[-1] / mean("life")[0]
    yield lines("Training", f"{gain:.1f}× longer lives", "Ticks lived", life, x=steps)
    skills = [("Tools", "tools"), ("Fire", "fire"), ("Farming", "farming"), ("Homes", "homes")]
    share = [{"name": name, "tone": k, "y": mean(measure, 100)} for k, (name, measure) in enumerate(skills)]
    yield lines("What they pick up", f"Homes {share[3]['y'][-1]:.0f}%", "In use, %", share, x=steps, top=100)
    deeds = [("Gifts", "gifts"), ("Robberies", "robbery"), ("Thefts", "thefts")]
    each = [{"name": name, "tone": k, "y": mean(measure)} for k, (name, measure) in enumerate(deeds)]
    killed = [{"y": [100 * r[s]["killed"] for s in steps]} for r in runs] + [{"name": "Mean", "tone": 0, "y": mean("killed", 100)}]
    calm = min(killed[-1]["y"])
    yield lines("Killed by others", f"{killed[-1]['y'][0]:.0f}%, {calm:.0f}%, {killed[-1]['y'][-1]:.0f}%", "Of all deaths, %", killed, x=steps)
    yield lines("To each other", f"{each[2]['y'][-1]:.1f} thefts a life", "In a life", each, x=steps)


def worth():
    """What each part adds to a life, on the same islands with and without it."""
    rows = []
    for line in read("parts")[1:]:
        name, value, error = re.match(r"(\w+)\s+([+-]\d+) \(\s*(\d+)\)", line).groups()
        value, reach = int(value), SURE * int(error)
        rows.append({"name": NAMES.get(name, name.replace("_", " ").capitalize()), "value": value, "low": value - reach, "high": value + reach})
    rows.sort(key=lambda r: -r["value"])
    sure = [r for r in rows if r["low"] > 0 or r["high"] < 0]
    return {"kind": "bars", "title": "What is it worth?", "key": f"{rows[0]['name']} {rows[0]['value']:+}%", "percent": True, "xName": "Longer life", "rows": sure}


def lasting():
    """How many people live on an island over a thousand days."""
    rows = [list(map(float, line.split())) for line in read("breed")[1:]]
    days, there, alive, least, most = zip(*(r[:5] for r in rows))
    series = [{"name": "Most", "tone": 1, "y": most}, {"name": "Mean", "tone": 0, "y": alive}, {"name": "Least", "tone": 2, "y": least}]
    return {"kind": "lines", "title": "Does life last?", "key": f"{there[-1]:.0f} of {there[0]:.0f} islands", "xName": "Days", "yName": "People", "x": days, "series": series}


if __name__ == "__main__":
    cards = [*learning([exam(r) for r in RUNS], exam("blind")), worth(), lasting()]
    (ROOT / "web/data/results.json").write_text(json.dumps(cards))
    for card in cards:
        print(f"{card['title']}: {card['key']}")
