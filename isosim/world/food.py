"""Plants of eight looks. Light, water and soil feed them; foragers, fire and age take them."""
from ..rng import rand01, randint
from ..settings import (CROWDING, GROWTH, HARVEST_NUTRIENT, IN_SEASON, LOOKS, OUT_OF_SEASON, PLANT_EVERY, PLANT_LIFE, PLANT_RATE,
                        ROT, SEASONS, SEED_SPREAD, SOIL, SPREAD_REACH, SPROUT, WITHERED, YEAR)
from .sunlight import MEAN_LIGHT, light, sunlit


def limit(s, t, lit, tick):
    """Liebig's law of the minimum: growth goes at the pace of whatever is scarcest."""
    b = lit / MEAN_LIGHT if sunlit(s, t, tick) else 0.3 * lit / MEAN_LIGHT
    if not s.parts & SOIL:
        return 0.6 * b
    low = s.moist[t] if s.moist[t] < s.rich[t] else s.rich[t]
    return low * b


def seasonal(s, look, tick):
    """Every kind has its own quarter of the year in which it does well."""
    if not s.parts & SEASONS:
        return 1.0
    return IN_SEASON if tick % YEAR * 4 // YEAR == s.rhythm[look] % 4 else OUT_OF_SEASON


def tend(s, tick):
    """Grow a tenth of the plants, all of them in turn, and clear away the dead."""
    lit = light(s, tick)
    for f in range(tick % PLANT_EVERY, len(s.plantx), PLANT_EVERY):
        if s.plantx[f] < 0:
            continue
        t = s.planty[f] * s.W + s.plantx[f]
        if s.burning[t] > 0 or rand01(s.rng) < PLANT_EVERY / PLANT_LIFE:
            uproot(s, f, t)
            continue
        b = s.biomass[f]
        more = PLANT_RATE * PLANT_EVERY * limit(s, t, lit, tick) * seasonal(s, s.look[f], tick) * b * (1.0 - b)
        s.biomass[f] = b + more
        if s.parts & SOIL:
            left = s.rich[t] - HARVEST_NUTRIENT * more
            s.rich[t] = left if left > 0.0 else 0.0


def uproot(s, f, t):
    s.plant_at[t] = -1
    s.plantx[f] = -1
    s.biomass[f] = 0.0
    s.count[s.look[f]] -= 1


def sow(s, amount, tick, grown=False):
    """Sprout ``amount`` plants on average, wherever a slot, the ground and the light allow.

    ``grown`` plants a new world at once: any size, whatever the light.
    """
    F = len(s.plantx)
    if not grown:
        amount = amount * light(s, tick) / MEAN_LIGHT
    n = int(amount)
    if rand01(s.rng) < amount - n:
        n += 1
    slot = 0
    for _ in range(n):
        while slot < F and s.plantx[slot] >= 0:
            slot += 1
        if slot == F:
            return
        for _try in range(6):
            t, look = pick_site(s)
            if t < 0 or not s.fertile[t] or s.plant_at[t] >= 0 or s.burning[t] > 0:
                continue
            odds = GROWTH[s.kind[t]] * (1.0 - CROWDING * s.count[look] / F)
            if s.parts & SOIL and not grown:
                odds *= s.moist[t] + 0.3
            if rand01(s.rng) < odds:
                s.plant_at[t] = slot
                s.plantx[slot] = t % s.W
                s.planty[slot] = t // s.W
                s.look[slot] = look
                s.count[look] += 1
                s.biomass[slot] = SPROUT + (1.0 - SPROUT) * rand01(s.rng) if grown else SPROUT
                break


def pick_site(s):
    """Where a seed falls and what it is: mostly near a living plant and of its kind, so food comes in patches."""
    if rand01(s.rng) < SEED_SPREAD:
        f = randint(s.rng, len(s.plantx))
        if s.plantx[f] >= 0:
            x = s.plantx[f] + randint(s.rng, 2 * SPREAD_REACH + 1) - SPREAD_REACH
            y = s.planty[f] + randint(s.rng, 2 * SPREAD_REACH + 1) - SPREAD_REACH
            return (y * s.W + x if 0 <= x < s.W and 0 <= y < s.H else -1), s.look[f]
    return s.land[randint(s.rng, len(s.land))], randint(s.rng, LOOKS)


def pile_up(s, t, look, amount, quality):
    """Leave food on the ground. What is there already is buried if it is of another kind."""
    if s.pile_look[t] == look:
        s.pile_quality[t] = (s.pile[t] * s.pile_quality[t] + amount * quality) / (s.pile[t] + amount)
        s.pile[t] += amount
    else:
        s.pile_look[t] = look
        s.pile[t] = amount
        s.pile_quality[t] = quality


def rot(s, tick):
    """Piles shrink away, a tenth of the map at a time. A shelter keeps them."""
    for t in range(tick % 10, s.W * s.H, 10):
        if s.pile_look[t] >= 0:
            s.pile[t] -= 10 * ROT * (1.0 - s.shelter[t])
            if s.pile[t] < WITHERED:
                s.pile_look[t] = -1
                s.pile[t] = 0.0
