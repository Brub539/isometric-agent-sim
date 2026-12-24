"""Plants. Light feeds them, soil suits them or not, and most seeds fall near their parent."""
from ..rng import rand01, randint
from ..settings import BERRY, DAYLIGHT, DIET, FOOD_ENERGY, GRASS, GROWTH, MAX_AGE, ROOT, SEED_SPREAD, SPREAD_REACH
from .sunlight import brightness, sunlit


def kind_of(ttype):
    return BERRY if ttype == GRASS else ROOT


def worth(s, i, t):
    """What the plant on tile t is worth to forager i, as a share of FOOD_ENERGY.

    A specialist (low dietary flexibility) gets the most out of berries and little out of roots; a
    generalist does well on roots and worse on berries.
    """
    d = s.genes[i, DIET]
    return 1.25 - 0.5 * d if s.ttype[t] == GRASS else 0.35 + 0.9 * d


def meal(s, i, t):
    """Energy in the plant on tile t for forager i. Digestion fades with age."""
    youth = 1.0 - s.age[i] / MAX_AGE
    if youth < 0.5:
        youth = 0.5
    return FOOD_ENERGY * worth(s, i, t) * youth


def grow(s, amount, always=False):
    """Sprout ``amount`` plants on average, wherever a slot, the soil and the light allow.

    Photosynthesis sets the pace: over a day the light averages out to one, at night nothing grows.
    ``always`` skips the light, for planting a new world.
    """
    tick = int(s.tick[0])
    if s.sun and not always:
        amount = amount * brightness(tick) / (DAYLIGHT * 2.0 / 3.0)
    n = int(amount)
    if rand01(s.rng) < amount - n:
        n += 1
    slot = 0
    for _ in range(n):
        while slot < len(s.foodx) and s.foodx[slot] >= 0:
            slot += 1
        if slot == len(s.foodx):
            return
        for attempt in range(6):
            t = pick_site(s, attempt)
            if t < 0 or not s.fertile[t] or s.food_at[t] >= 0:
                continue
            if rand01(s.rng) < GROWTH[int(s.ttype[t])] and (always or sunlit(s, t, tick)):
                s.food_at[t] = slot
                s.foodx[slot] = t % s.W
                s.foody[slot] = t // s.W
                break


def pick_site(s, attempt):
    """A tile for a seed: soil enriched by the dead first, then near another plant, then anywhere."""
    if attempt == 0 and s.grave[0] >= 0:
        t = int(s.grave[0])
        s.grave[0] = -1
        return t
    if rand01(s.rng) < SEED_SPREAD and len(s.foodx) > 0:
        f = randint(s.rng, len(s.foodx))
        if s.foodx[f] >= 0:
            x = int(s.foodx[f]) + randint(s.rng, 2 * SPREAD_REACH + 1) - SPREAD_REACH
            y = int(s.foody[f]) + randint(s.rng, 2 * SPREAD_REACH + 1) - SPREAD_REACH
            return y * s.W + x if 0 <= x < s.W and 0 <= y < s.H else -1
    return int(s.land[randint(s.rng, len(s.land))])
