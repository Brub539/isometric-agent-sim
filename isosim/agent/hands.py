"""What hands and mouth can do: eat, drink, take, drop, give, hit.

Food carries a quality from 0 to 1: how well it has been treated (see craft.py). Growing plants have none.
"""
from ..settings import (ANIMALS, BETTER, BLOW, BOAR, DETOX, DIET, DRINK, FOUGHT, GUT, HANDLING, HANDS, MEAT, MEAT_ON, NATURES, PLANT_ENERGY,
                        REACH, ROOTS, SAFER, SEARCH_RATE, SOCIAL, STRIKE, STRIKE_COST, STRUCK_BACK, TOUGH, WATER_FULL, WITHERED)
from ..world.food import pile_up
from ..world.nature import is_wet
from ..world.terrain import SIDES
from .genome import digests


def nature_of(s, look):
    return MEAT if look == MEAT else s.nature[look]


def leaves(s, f):
    """The part of plant f that can be eaten. The roots stay, so a grazed plant comes back."""
    v = s.biomass[f] - ROOTS
    return v if v > WITHERED else 0.0


def within_reach(s, i, t):
    """What EAT would eat on tile t: (where, look, biomass, quality), with where 1 for a plant, 2 a pile, 3 the hands, 0 nothing."""
    f = s.plant_at[t]
    if f >= 0 and leaves(s, f) > 0.0:
        return 1, s.look[f], leaves(s, f), 0.0
    if s.pile_look[t] >= 0:
        return 2, s.pile_look[t], s.pile[t], s.pile_quality[t]
    if s.held[i] > 0.0:
        return 3, s.held_look[i], s.held[i], s.held_quality[i]
    return 0, -1, 0.0, 0.0


def remove(s, i, t, where, amount):
    """Take biomass away from where ``within_reach`` found it."""
    if where == 1:
        s.biomass[s.plant_at[t]] -= amount
    elif where == 2:
        s.pile[t] -= amount
        if s.pile[t] < WITHERED:
            s.pile_look[t] = -1
            s.pile[t] = 0.0
    else:
        s.held[i] -= amount
        if s.held[i] < WITHERED:
            s.held[i] = 0.0


def swallow(s, i, look, bite, quality):
    """Food passes the tongue at once; what it does to the body shows later."""
    n, d = nature_of(s, look), s.genes[i][DIET]
    energy, poison, bitter, cure, water = NATURES[n]
    energy = energy * (1.0 + BETTER * quality) * digests(d, n)
    poison = poison * (1.0 - SAFER * quality)
    s.gut[i] += bite
    s.broth[i] += bite * PLANT_ENERGY * energy
    s.poison[i] += bite * poison * (1.0 - DETOX * d)
    s.bitter[i] = bitter
    s.sweet[i] = energy if energy < 1.0 else 1.0
    if water > 0.0:
        w = s.water[i] + bite * water
        s.water[i] = w if w < WATER_FULL else WATER_FULL
    if cure > 0.0:
        c = bite * cure
        v = s.poison[i] - 2.0 * c
        s.poison[i] = v if v > 0.0 else 0.0
        v = s.hurt[i] - 0.4 * c
        s.hurt[i] = v if v > 0.0 else 0.0
        if s.sick[i] > 1:
            left = s.sick[i] - int(500.0 * c)
            s.sick[i] = left if left > 1 else 1


def eat(s, i, t):
    where, look, b, quality = within_reach(s, i, t)
    room = GUT * s.mass[i] - s.gut[i]
    if where == 0 or room <= 0.0:
        return
    bite = SEARCH_RATE * b / (1.0 + SEARCH_RATE * HANDLING * b)
    if bite > room:
        bite = room
    remove(s, i, t, where, bite)
    swallow(s, i, look, bite, quality)


def can_drink(s, t):
    """In fresh water, or on a tile beside some."""
    if is_wet(s, t):
        return True
    x, y = t % s.W, t // s.W
    for sx, sy in SIDES:
        nx, ny = x + sx, y + sy
        if 0 <= nx < s.W and 0 <= ny < s.H and is_wet(s, ny * s.W + nx):
            return True
    return False


def drink(s, i, t):
    if can_drink(s, t):
        w = s.water[i] + DRINK
        s.water[i] = w if w < WATER_FULL else WATER_FULL


def take(s, i, t):
    """Pick up some of the food underfoot, if the hands are free or hold the same kind."""
    where, look, b, quality = within_reach(s, i, t)
    room = HANDS * s.mass[i] - s.held[i]
    if where == 0 or where == 3 or room <= 0.0 or (s.held[i] > 0.0 and s.held_look[i] != look):
        return
    amount = 0.2 if b > 0.2 else b
    if amount > room:
        amount = room
    remove(s, i, t, where, amount)
    s.held_quality[i] = (s.held[i] * s.held_quality[i] + amount * quality) / (s.held[i] + amount)
    s.held[i] += amount
    s.held_look[i] = look


def drop(s, i, t):
    if s.held[i] > 0.0:
        pile_up(s, t, s.held_look[i], s.held[i], s.held_quality[i])
        s.held[i] = 0.0


def nearest_forager(s, i):
    best, found = REACH * REACH, -1
    for j in range(len(s.px)):
        if j != i and s.energy[j] > 0.0:
            ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
            d2 = ex * ex + ey * ey
            if d2 < best:
                best, found = d2, j
    return found


def nearest_animal(s, i):
    best, found = REACH * REACH, -1
    for a in range(len(s.ax)):
        if s.afood[a] > 0.0:
            ex, ey = s.ax[a] - s.px[i], s.ay[a] - s.py[i]
            d2 = ex * ex + ey * ey
            if d2 < best:
                best, found = d2, a
    return found


def give(s, i):
    """Put held food into the mouth of whoever is closest."""
    if not s.parts & SOCIAL or s.held[i] <= 0.0:
        return
    j = nearest_forager(s, i)
    if j < 0:
        return
    room = GUT * s.mass[j] - s.gut[j]
    amount = 0.2 if s.held[i] > 0.2 else s.held[i]
    if amount > room:
        amount = room
    if amount <= 0.0:
        return
    swallow(s, j, s.held_look[i], amount, s.held_quality[i])
    s.held[i] -= amount
    if s.held[i] < WITHERED:
        s.held[i] = 0.0
    s.helped[j] = s.uid[i]
    s.gifts[i] += amount


def hit(s, i, tick):
    """Strike the closest animal, or if there is none the closest forager, who drops what it holds.

    A forager strikes back in the same moment. Returns (slot of a forager that this killed or -1, energy spent).
    """
    power = s.mass[i] * (1.0 - 0.5 * s.tired[i])
    a = nearest_animal(s, i) if s.parts & ANIMALS else -1
    if a >= 0:
        kind = s.akind[a]
        s.ahurt[a] += STRIKE * power
        if s.ahurt[a] >= TOUGH[kind]:
            s.afood[a] = 0.0
            if MEAT_ON[kind] > 0.0:
                pile_up(s, int(s.ay[a]) * s.W + int(s.ax[a]), MEAT, MEAT_ON[kind], 0.0)
        elif kind == BOAR and s.amode[a] != 1:
            s.amode[a], s.aprey[a], s.aclock[a] = 1, i, 40
        elif kind != BOAR and s.ahurt[a] > 0.5 * TOUGH[kind]:
            s.amode[a], s.aclock[a] = 2, 60             # driven off
        return -1, STRIKE_COST
    j = nearest_forager(s, i)
    if j < 0:
        return -1, 0.0
    drop(s, j, int(s.py[j]) * s.W + int(s.px[j]))
    s.harmed[j] = s.uid[i]
    s.hurt[j] += BLOW * power
    s.hurt[i] += STRUCK_BACK * BLOW * s.mass[j] * (1.0 - 0.5 * s.tired[j])
    return (j if s.hurt[j] >= 1.0 else -1), STRIKE_COST
