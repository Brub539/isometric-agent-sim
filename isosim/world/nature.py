"""The hidden facts of an island: what there is to learn.

Something is worth learning only if genes cannot know it in advance and it stays true long enough to be
used. So every island deals its own answers. Which look of plant feeds, poisons or heals; when each
kind grows; which waters last through the dry season; which animal hunts, and how it sounds; what
cracking, soaking or cooking does to each food; where a fire will catch. The
answers hold for about two lives and then one of them changes.
"""
from ..rng import rand01, randint
from ..settings import (DRY_BELOW, FACTS_HOLD, FIRE_REACH, FOREST, FRESH, GRASS, LOOKS, MARSH, SAND, SHUFFLED_ANIMALS, SHUFFLED_PLACES,
                        SHUFFLED_PLANTS)
from .climate import wetness
from .terrain import SIDES


def deal(rng, n):
    """The numbers 0 to n - 1 in random order."""
    cards = list(range(n))
    for k in range(n - 1, 0, -1):
        j = randint(rng, k + 1)
        cards[k], cards[j] = cards[j], cards[k]
    return cards


def draw(s):
    """Settle every fact for a new island. Each is drawn even where it is not used, so that switching
    one part off leaves the rest of the world as it was."""
    nature, rhythm = deal(s.rng, LOOKS), deal(s.rng, LOOKS)
    looks, cries = deal(s.rng, 4), deal(s.rng, 4)
    lasting = [1 if rand01(s.rng) < 0.5 else 0 for _ in range(s.bodies)]
    treat, tinder = [k // 2 for k in deal(s.rng, LOOKS)], (SAND, GRASS, FOREST, MARSH)[randint(s.rng, 4)]
    size = [0] * s.bodies
    for b in s.body:
        if b >= 0:
            size[b] += 1
    if not s.parts & SHUFFLED_PLANTS:
        nature, treat, tinder = list(range(LOOKS)), [k // 2 for k in range(LOOKS)], GRASS
    if not s.parts & SHUFFLED_ANIMALS:
        looks, cries = [0, 1, 2, 3], [0, 1, 2, 3]
    if not s.parts & SHUFFLED_PLACES:
        rhythm = list(range(LOOKS))
        lasting = [1 if n >= 5 else 0 for n in size]
    if s.bodies and not any(lasting):
        lasting[size.index(max(size))] = 1
    s.nature, s.rhythm, s.animal_look, s.animal_cry = nature, rhythm, looks, cries
    s.lasting, s.treat, s.tinder = lasting, treat, tinder
    s.dry = [0] * s.bodies
    s.oasis = nearest_lasting(s)


def nearest_lasting(s):
    """For each tile, the closest fresh water that never dries, counted in steps over the map; or -1."""
    near = [-1] * (s.W * s.H)
    ring = [t for t in range(s.W * s.H) if s.kind[t] == FRESH and s.lasting[s.body[t]]]
    for t in ring:
        near[t] = t
    while ring:
        out = []
        for t in ring:
            x, y = t % s.W, t // s.W
            for sx, sy in SIDES:
                nx, ny = x + sx, y + sy
                if 0 <= nx < s.W and 0 <= ny < s.H and near[ny * s.W + nx] < 0:
                    near[ny * s.W + nx] = near[t]
                    out.append(ny * s.W + nx)
        ring = out
    return near


def swap(rng, facts):
    a, b = randint(rng, len(facts)), randint(rng, len(facts))
    facts[a], facts[b] = facts[b], facts[a]


def drift(s, tick):
    """Once in a long while two answers trade places. Fickle waters come and go with the rain."""
    if rand01(s.rng) < 1.0 / FACTS_HOLD:
        which = randint(s.rng, 4)
        if which < 2:
            if s.parts & SHUFFLED_PLANTS:
                swap(s.rng, s.nature if which == 0 else s.treat)
        elif which == 2:
            if s.parts & SHUFFLED_PLACES:
                swap(s.rng, s.rhythm)
                if s.bodies:
                    swap(s.rng, s.lasting)
                    s.oasis = nearest_lasting(s)
        elif s.parts & SHUFFLED_ANIMALS:
            swap(s.rng, s.animal_look)
            swap(s.rng, s.animal_cry)
    if tick % 40 == 0:
        low = wetness(s, tick) < DRY_BELOW
        for b in range(s.bodies):
            s.dry[b] = 1 if low and not s.lasting[b] else 0


def is_wet(s, t):
    """Is there fresh water to drink on tile t now?"""
    return s.kind[t] == FRESH and not s.dry[s.body[t]]


def fire_near(s, px, py):
    """Is a hearth burning within warming distance of a point?"""
    x0, y0, r = int(px), int(py), int(FIRE_REACH) + 1
    for y in range(y0 - r, y0 + r + 1):
        for x in range(x0 - r, x0 + r + 1):
            if 0 <= x < s.W and 0 <= y < s.H and s.hearth[y * s.W + x] > 0:
                ex, ey = x + 0.5 - px, y + 0.5 - py
                if ex * ex + ey * ey <= FIRE_REACH * FIRE_REACH:
                    return True
    return False
