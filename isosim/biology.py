"""Do these populations behave like real ones? Four checks of a recorded run against published biology.

Nothing here was tuned to come out right. Where a rule was taken from biology, such as Kleiber's law, finding it again
proves nothing, so only what follows from many rules together is compared. The sources are listed in the README.

    python -m isosim biology island.iso
"""
import numpy as np

from .settings import ADULT, DAY, GENE_NAMES, BODY_GENES, LIFE_YEAR

FINE = 64                                   # positions are recorded in steps of 1/64 tile


def years(ticks):
    return ticks / LIFE_YEAR


def hunter_gatherers(age):
    """Share of real hunter-gatherers alive at an age in years: the Siler curve fitted by Gurven and Kaplan (2007), their table 2."""
    a1, b1, a2, a3, b3 = 0.422, 1.131, 0.013, 1.47e-4, 0.086
    return float(np.exp(-a1 / b1 * (1 - np.exp(-b1 * age)) - a2 * age - a3 / b3 * (np.exp(b3 * age) - 1)))


def slope(x, y):
    """Least squares, with its 95% range from resampling the pairs."""
    x, y, dice = np.asarray(x, float), np.asarray(y, float), np.random.default_rng(0)
    if len(x) < 10 or x.std() == 0:
        return None
    draws = []
    for _ in range(1000):
        k = dice.integers(0, len(x), len(x))
        if x[k].std() > 0:
            draws.append(np.polyfit(x[k], y[k], 1)[0])
    return float(np.polyfit(x, y, 1)[0]), float(np.quantile(draws, 0.025)), float(np.quantile(draws, 0.975))


def survival(record):
    """M1. Kaplan-Meier: the share still alive at each age, counting those who outlived the record for as long as they were seen."""
    life = record.lives
    end = int(record.days["tick"][-1])
    born = life["mother"] >= 0
    start = life["born"][born]
    died = life["died"][born]
    age, dead = np.where(died < 0, end, died) - start, died >= 0
    share, curve = 1.0, [(0.0, 1.0)]
    for a in np.unique(age[dead]):
        share *= 1 - (dead & (age == a)).sum() / (age >= a).sum()
        curve.append((years(a), share))
    at = np.array(curve)

    def alive_at(year):
        return float(at[at[:, 0] <= year][-1, 1])
    # How fast the risk of dying grows with age among adults: deaths per year lived, in steps of five years.
    steps, risk = np.arange(20, 65, 5), []
    for a in steps:
        low, high = a * LIFE_YEAR, (a + 5) * LIFE_YEAR
        lived = np.clip(age, low, high) - low
        deaths = (dead & (age >= low) & (age < high)).sum()
        risk.append(deaths / max(years(lived.sum()), 1e-9) if lived.sum() > 0 else np.nan)
    risk = np.array(risk)
    good = np.isfinite(risk) & (risk > 0)
    growth = float(np.polyfit(steps[good] + 2.5, np.log(risk[good]), 1)[0]) if good.sum() >= 4 else None
    grid = np.arange(0, 86)
    return {"born": int(born.sum()), "ages": grid.tolist(), "alive": [alive_at(a) for a in grid], "real": [hunter_gatherers(a) for a in grid], "to_15": alive_at(15), "to_45": alive_at(45), "risk": risk.tolist(), "growth": growth}


def heredity(record):
    """M2. Children against the mean of their parents, for body genes and for the length of a full life."""
    life = record.lives
    row = {int(u): k for k, u in enumerate(life["uid"])}
    pairs = [(k, row[m], row[f]) for k, (m, f) in enumerate(zip(life["mother"].tolist(), life["father"].tolist())) if m in row and f in row]
    if len(pairs) < 10:
        return None
    child, mother, father = np.array(pairs).T
    found = {}
    for g in range(BODY_GENES):
        genes = life["genes"][:, g]
        found[GENE_NAMES[g]] = slope((genes[mother] + genes[father]) / 2, genes[child])
    ended = (life["died"][child] >= 0) & (life["died"][mother] >= 0) & (life["died"][father] >= 0)
    lived = (life["died"] - life["born"] + life["age_at_start"]).astype(float)
    found["length of life"] = slope((lived[mother] + lived[father])[ended] / 2, lived[child][ended])
    return found


def related(record):
    """A function from two uids to how related they are through known parents: 1/2 for parent and child, and so on."""
    life = record.lives
    parents = {int(u): (int(m), int(f)) for u, m, f in zip(life["uid"], life["mother"], life["father"])}
    known = {}

    def r(a, b, depth=0):
        if a < 0 or b < 0 or depth > 8:
            return 0.0
        if a == b:
            return 1.0
        if a > b:                               # the younger one's kin run through its parents
            a, b = b, a
        if (a, b) not in known:
            m, f = parents.get(b, (-1, -1))
            known[a, b] = 0.5 * (r(a, m, depth + 1) + r(a, f, depth + 1))
        return known[a, b]
    return r


def helping(record, reach=3.0):
    """M3. Hamilton's rule says help should go to kin more than chance would send it there. Gifts, against whoever else was near."""
    kinds, e, m = record.about["events"], record.events, record.moments
    r = related(record)
    out = {}
    for kind in ("gift", "hit"):
        rows = np.flatnonzero(e["kind"] == kinds.index(kind))
        got, could = [], []
        for k in rows[:: max(1, len(rows) // 3000)]:
            near = np.flatnonzero(np.abs(m["tick"] - e["tick"][k]) <= record.about["rhythm"]["moments"] // 2 + 1)
            close = near[(np.abs(m["x"][near].astype(float) - e["x"][k]) < reach * FINE) & (np.abs(m["y"][near].astype(float) - e["y"][k]) < reach * FINE)]
            others = [int(u) for u in m["uid"][close] if u not in (e["a"][k], e["b"][k])]
            if others:
                got.append(r(int(e["a"][k]), int(e["b"][k])))
                could.append(np.mean([r(int(e["a"][k]), u) for u in others]))
        out[kind] = {"count": len(rows), "compared": len(got), "to": float(np.mean(got)) if got else None, "around": float(np.mean(could)) if got else None}
    return out


def patches(record):
    """M4. The marginal value theorem says: the longer the way to a patch, the longer one should stay and the more one should take."""
    e = record.events
    rows = np.flatnonzero(e["kind"] == record.about["events"].index("meal"))
    order = rows[np.lexsort((e["tick"][rows], e["a"][rows]))]
    who, tick, amount = e["a"][order], e["tick"][order], e["amount"][order]
    tile = (e["y"][order] // FINE).astype(int) * 100_000 + e["x"][order] // FINE
    visits, last = [], None                     # who, first tick, last tick, eaten
    for w, t, a, p in zip(who.tolist(), tick.tolist(), amount.tolist(), tile.tolist()):
        if last and last[0] == w and last[4] == p and t - last[2] <= 5:
            last[2], last[3] = t, last[3] + a
        else:
            last = [w, t, t, a, p]
            visits.append(last)
    way, took, stay = [], [], []
    for a, b in zip(visits, visits[1:]):
        if a[0] == b[0] and b[1] - a[2] < 150:
            way.append(b[1] - a[2])
            took.append(b[3])
            stay.append(b[2] - b[1] + 1)
    if len(way) < 50:
        return None
    way, took, stay = map(np.array, (way, took, stay))
    edges = np.quantile(way, [0, 0.25, 0.5, 0.75, 1])
    groups = [(way >= lo) & (way <= hi) for lo, hi in zip(edges, edges[1:])]
    return {"visits": len(way), "way": [float(way[g].mean()) for g in groups], "took": [float(took[g].mean()) for g in groups],
            "stay": [float(stay[g].mean()) for g in groups], "slope": slope(way, took)}


def report(record):
    out = {"survival": survival(record), "heredity": heredity(record), "helping": helping(record), "patches": patches(record)}
    d = record.days
    late = d["tick"] > d["tick"][-1] / 4
    area = record.about["width"] * record.about["height"] * 0.01
    out["population"] = {"mean": float(d["population"][late].mean()), "low": int(d["population"][late].min()), "high": int(d["population"][late].max()),
                         "per_km2": float(d["population"][late].mean() / area), "days": int(d["tick"][-1] // DAY)}
    return out


def show(file):
    from .recording import Record
    r = report(Record.load(file))
    s, p = r["survival"], r["population"]
    print(f"Population   {p['mean']:.0f} on average over {p['days']} days, from {p['low']} to {p['high']}; {p['per_km2']:.1f} a square km")
    print(f"Survival     of {s['born']} born there, {s['to_15']:.0%} reach 15 and {s['to_45']:.0%} reach 45. Hunter-gatherers: 57% and 64% of those")
    if s["growth"]:
        print(f"             the risk of dying grows {s['growth']:.1%} a year in adults. Hunter-gatherers: about 8.6%")
    for name, v in (r["heredity"] or {}).items():
        print(f"Heredity     {name:<22}" + (f"{v[0]:+.2f} ({v[1]:+.2f} to {v[2]:+.2f})" if v else "too few"))
    for kind, v in r["helping"].items():
        if v["compared"]:
            print(f"{kind.title():<13}{v['count']}; relatedness of whoever got it {v['to']:.3f}, of others near {v['around']:.3f}")
    if r["patches"]:
        q = r["patches"]
        print(f"Patches      after ways of {', '.join(f'{w:.0f}' for w in q['way'])} ticks they take {', '.join(f'{w:.2f}' for w in q['took'])}; slope {q['slope'][0]:+.4f} ({q['slope'][1]:+.4f} to {q['slope'][2]:+.4f})")
