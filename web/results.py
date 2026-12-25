"""Turns what isosim printed, kept in results/, into the charts of the page: python web/results.py"""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SURE = 1.96  # standard errors on each side of 95%
NAMES = {"tastes": "Taste", "hidden_facts": "Unknown plants", "thirst": "Thirst"}
NEEDS = ["ageing", "night", "temperature", "thirst", "weather", "soil"]  # without them the world is easier, not poorer
RULE = "Rewarded: being fed, warm and well, having children, and children who stay well, with a small hint for tools, a home and a store. Never: giving, robbing, farming or making fire."


def read(name):
    return (ROOT / "results" / f"{name}.txt").read_text().splitlines()


def there(*names):
    return [name for name in names if (ROOT / "results" / f"{name}.txt").exists()]


def exam(run):
    """What a brain did after each stage of its training: { millions of steps: { measure: value } }."""
    head, *lines = read(run)
    names = ["life", "", "people", "", "lasting", "of", *re.split(r"\s{2,}", head.split("lasting")[1].strip())]
    out = {}
    for line in lines:
        steps = re.search(r"m(\d+\.\d)\.stock", line)
        out[float(steps[1])] = dict(zip(names, map(float, re.findall(r"[\d.]+", line[steps.end():]))))
    return out


def over_training(title, key, what, series, runs, **more):
    return {"kind": "lines", "title": title, "key": key, "xName": "Million steps", "yName": what, "x": sorted(runs[0]), "series": series, **more}


def mean(runs, measure, scale=1):
    return [round(scale * sum(r[s][measure] for r in runs) / len(runs), 3) for s in sorted(runs[0])]


def learning():
    """What comes of training: life, winters, what is picked up, and what people do to each other."""
    runs = [exam(r) for r in there("run1", "run2", "run3")]
    unhinted = [exam(r) for r in there("plain1", "plain2", "plain3")]
    each = lambda measure, scale=1: [{"y": [scale * r[s][measure] for s in sorted(r)]} for r in runs]

    def compare(measure):
        yield from each(measure)
        yield {"name": "Trained", "tone": 0, "y": mean(runs, measure)}
        if unhinted:
            yield {"name": "No hints", "tone": 1, "y": mean(unhinted, measure)}
        yield {"name": "Random praise", "y": mean([exam("blind")], measure)}

    life, people = mean(runs, "life"), mean(runs, "people")
    yield over_training("Training", f"{life[-1] / life[0]:.1f}× longer lives", "Ticks lived", [*compare("life")], runs)
    yield over_training("How many live", f"{people[0]:.0f} to {people[-1]:.0f}", "People on an island", [*compare("people")], runs)
    toll = mean(runs, "winters", 100)
    lost = [*each("winters", 100), {"name": "Mean", "tone": 0, "y": toll}]
    yield over_training("What a winter takes", f"{toll[0]:.0f}% to {toll[-1]:.0f}%", "Of all people, %", lost, runs, top=100)
    skills = [("Tools", "tools"), ("Fire", "fire"), ("Farming", "farming"), ("Homes", "homes")]
    share = [{"name": name, "tone": k, "y": mean(runs, measure, 100)} for k, (name, measure) in enumerate(skills)]
    yield over_training("What they pick up", f"Homes {share[3]['y'][-1]:.0f}%", "In use, %", share, runs, top=100)
    if unhinted:
        pair = [("With a hint", runs), ("Without", unhinted)]
        homes = [{"name": name, "tone": k, "y": mean(some, "homes", 100)} for k, (name, some) in enumerate(pair)]
        yield over_training("Homes need a hint", f"{homes[1]['y'][-1]:.0f}% without", "In use when cold, %", homes, runs)
    killed = mean(runs, "killed", 100)
    deaths = [*each("killed", 100), {"name": "Trained", "tone": 0, "y": killed}]
    if unhinted:
        deaths.append({"name": "No hints", "tone": 1, "y": mean(unhinted, "killed", 100)})
    yield over_training("Killed by others", f"{killed[0]:.0f}%, {min(killed):.0f}%, {killed[-1]:.0f}%", "Of all deaths, %", deaths, runs)
    deeds = [("Gifts", "gifts"), ("Robberies", "robbery"), ("Thefts", "thefts")]
    done = [{"name": name, "tone": k, "y": mean(runs, measure)} for k, (name, measure) in enumerate(deeds)]
    yield over_training("To each other", f"{done[0]['y'][-1]:.1f} gifts a life", "In a life", done, runs)


def worth():
    """What each part adds to a people, on the same islands with and without it: the mean of the runs that tell."""
    told = {}
    for name in there("parts1", "parts2", "parts3"):
        for line in read(name)[1:]:
            part, value, error = re.match(r"(\w+) .*\) +([+-]\d+) \( *(\d+)\)", line).groups()
            told.setdefault(part, []).append((int(value), int(error)))
    rows = []
    for part, runs in told.items():
        value = sum(v for v, _ in runs) / len(runs)
        reach = SURE * sum(e * e for _, e in runs) ** 0.5 / len(runs)
        if part not in NEEDS and abs(value) > reach:
            label = NAMES.get(part, part.replace("_", " ").capitalize())
            rows.append({"name": label, "value": value, "low": value - reach, "high": value + reach})
    rows.sort(key=lambda r: -r["value"])
    key = f"{rows[0]['name']} {rows[0]['value']:+.0f}%"
    return {"kind": "bars", "title": "What is it worth?", "key": key, "percent": True, "xName": "More people", "rows": rows}


def lasting():
    """How many people live on each island over a thousand days."""
    rows = [line.split() for line in read("breed")[1:]]
    days = [int(row[0]) for row in rows]
    islands = zip(*([int(n) for n in row[-1].split(",")] for row in rows))
    series = [{"y": people} for people in islands] + [{"name": "Mean", "tone": 0, "y": [int(row[2]) for row in rows]}]
    key = f"{rows[-1][1]} of {len(series) - 1} islands"
    return {"kind": "lines", "title": "Does life last?", "key": key, "xName": "Days", "yName": "People", "x": days, "series": series}


if __name__ == "__main__":
    cards = [*learning()]
    if there("parts1"):
        cards.append(worth())
    if there("breed"):
        cards.append(lasting())
    (ROOT / "web/data/results.json").write_text(json.dumps({"note": RULE, "cards": cards}))
    for card in cards:
        print(f"{card['title']}: {card['key']}")
