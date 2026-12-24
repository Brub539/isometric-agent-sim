"""Ray-cast sight, hearing, tracks, touch and inner feelings, written as the numbers a mind receives.

The surroundings are nine places described alike: the ground underfoot and the eight directions. Names
beginning with P_ index the 42 numbers of a place, names with S_ the 48 about oneself (settings.py).
"""
from math import sqrt

from ..settings import (BASE_SPEED, BODY_GENES, BODY_TEMPERATURE, COLD_CORE, COVER_SIGHT, DID, FACES, GUT, HANDS,
                        HEARING, HIDDEN_BODY, MAX_AGE, MAX_STEP, NURSING, P_ANIMAL, P_BLOCKED, P_COVER, P_CRY,
                        P_FACE, P_FAMILY, P_FIRE, P_FORAGER, P_HEARTH, P_MATE, P_OPEN, P_PLANT, P_SHELTER, P_SLOPE,
                        P_SLOW, P_TRACK, P_UNDERFOOT, P_VOICE, P_WATER, PLACE, PLACES, PREGNANCY, REACH, S_AGE, S_AIR,
                        S_BITTER, S_BLOCKED, S_BODY, S_COLD, S_COMPANY, S_DID, S_EFFORT, S_ENERGY, S_FEMALE, S_GUT,
                        S_HELPED, S_HOLDS, S_HOT, S_HURT, S_INFANT, S_LIGHT, S_MOVED, S_PAIN, S_POISON, S_PREGNANT,
                        S_READY, S_SICK, S_STORM, S_STRUCK, S_SWEET, S_SWIMS, S_TIRED, S_WARM_YEAR, S_WATER, S_WORKED,
                        SEA, SELF, SIGHT, SPEED, STALKER, STEP_X, STEP_Y, SUN, TRACKS_LAST, VOICE, WATER_FULL)
from ..world.animals import CHASING, in_cover
from ..world.climate import season
from ..world.nature import is_wet
from ..world.sunlight import brightness, light
from .body import critical, feels
from .genome import likeness
from .hands import can_drink, leaves, within_reach
from .movement import ground_at

EDGE = 0.41421356237309503                  # tangent of 22.5 degrees: where one wedge ends and the next begins


def wedge(dx, dy):
    """The place, 1 to 8, that lies in direction (dx, dy): the same numbers as the eight steps."""
    ax, ay = abs(dx), abs(dy)
    small, big = (ax, ay) if ax < ay else (ay, ax)
    if small > EDGE * big:
        return (2 if dx > 0 else 4) if dy > 0 else (8 if dx > 0 else 6)
    if ax >= ay:
        return 1 if dx >= 0 else 5
    return 3 if dy > 0 else 7


def can_see(W, level, x0, y0, x1, y1):
    """Cast a ray from one level above the ground here to half a level above the ground there.

    Every tile the straight line crosses must stay below it. Heights are doubled and the line is
    multiplied through by n, which keeps the comparison in whole numbers.
    """
    dx, dy = x1 - x0, y1 - y0
    n = max(abs(dx), abs(dy))
    mine = level[y0 * W + x0]
    drop = 2 * (level[y1 * W + x1] - mine) - 1
    for k in range(1, n):
        tx = x0 + (2 * dx * k + n) // (2 * n)
        ty = y0 + (2 * dy * k + n) // (2 * n)
        if 2 * n * (level[ty * W + tx] - mine - 1) > drop * k:
            return False
    return True


def sight(s, tick):
    """How far one can see now: half as far at night, everything from mid-morning on."""
    if not s.parts & SUN:
        return float(SIGHT)
    b = 3.0 * brightness(tick)
    return SIGHT * (0.5 + 0.5 * (b if b < 1.0 else 1.0))


def sees_point(s, i, x, y, reach):
    """Squared distance to the point if i can see the tile it is on, else -1."""
    ex, ey = x - s.px[i], y - s.py[i]
    d2 = ex * ex + ey * ey
    if d2 <= reach * reach and can_see(s.W, s.level, int(s.px[i]), int(s.py[i]), int(x), int(y)):
        return d2
    return -1.0


def sees_animal(s, i, a, reach):
    """Like sees_point, but a stalker waiting in cover stays unseen until one is almost upon it."""
    d2 = sees_point(s, i, s.ax[a], s.ay[a], reach)
    if d2 > COVER_SIGHT * COVER_SIGHT and s.akind[a] == STALKER and s.amode[a] != CHASING:
        if in_cover(s, int(s.ay[a]) * s.W + int(s.ax[a])):
            return -1.0
    return d2


def near(d2, reach):
    """Nearness: 1 when touching, 0 just beyond reach."""
    return 1.0 - sqrt(d2) / (reach + 1.0)


def put(place, k, v):
    if v > place[k]:
        place[k] = v


def sense(s, i):
    """Returns (places, self, who): two sets of numbers, and the slot of the nearest forager in each place."""
    tick = s.tick
    p = [[0.0] * PLACE for _ in range(PLACES)]
    who = [-1] * PLACES
    x0, y0 = int(s.px[i]), int(s.py[i])
    here = y0 * s.W + x0
    reach = sight(s, tick)
    see_surroundings(s, i, p, here, reach, tick)
    see_foragers(s, i, p, who, reach)
    see_animals(s, i, p, reach)
    return p, feel(s, i, here, tick), who


def see_surroundings(s, i, p, here, reach, tick):
    """Everything that belongs to a tile. Distance and direction are taken from the middle of one's own."""
    W, H, x0, y0 = s.W, s.H, here % s.W, here // s.W
    for y in range(max(0, y0 - SIGHT), min(H, y0 + SIGHT + 1)):
        for x in range(max(0, x0 - SIGHT), min(W, x0 + SIGHT + 1)):
            t = y * W + x
            f, wet = s.plant_at[t], is_wet(s, t)
            if t == here or not (f >= 0 or wet or s.pile_look[t] >= 0 or s.burning[t] > 0 or s.hearth[t] > 0
                                 or s.shelter[t] > 0.0):
                continue
            d2 = float((x - x0) * (x - x0) + (y - y0) * (y - y0))
            if d2 > reach * reach or not can_see(W, s.level, x0, y0, x, y):
                continue
            v = near(d2, SIGHT)
            place = p[wedge(x - x0, y - y0)]
            if f >= 0 and leaves(s, f) > 0.0:
                put(place, P_PLANT + s.look[f], v * (0.5 + 0.5 * leaves(s, f)))
            if s.pile_look[t] >= 0:
                put(place, P_PLANT + s.pile_look[t], v)
            if wet:
                put(place, P_WATER, v)
            if s.burning[t] > 0:
                put(place, P_FIRE, v)
            if s.hearth[t] > 0:
                put(place, P_HEARTH, v)
            if s.shelter[t] > 0.0:
                put(place, P_SHELTER, v * s.shelter[t])

    spot = p[0]
    where, look, b, _ = within_reach(s, i, here)
    if where:
        spot[P_PLANT + look] = 0.5 + 0.5 * (b if b < 1.0 else 1.0)
    spot[P_WATER] = 1.0 if can_drink(s, here) else 0.0
    spot[P_FIRE] = 1.0 if s.burning[here] > 0 else 0.0
    spot[P_HEARTH] = 1.0 if s.hearth[here] > 0 else 0.0
    spot[P_SHELTER] = s.shelter[here]
    spot[P_UNDERFOOT] = 1.0
    for a in range(PLACES):
        o = p[a]
        x, y = x0 + STEP_X[a], y0 + STEP_Y[a]
        if x < 0 or y < 0 or x >= W or y >= H:
            o[P_BLOCKED] = 1.0
            continue
        t = y * W + x
        d = s.level[t] - s.level[here]
        o[P_SLOPE] = -1.0 if d < -2 else 1.0 if d > 2 else d * 0.5
        o[P_BLOCKED] = 1.0 if d > MAX_STEP or d < -MAX_STEP else 0.0
        o[P_SLOW] = 1.0 - SPEED[ground_at(s, t)] / 1.05
        o[P_COVER] = 1.0 if in_cover(s, t) else 0.0
        if s.track_look[t] >= 0 and tick - s.track_tick[t] < TRACKS_LAST:
            o[P_TRACK + s.track_look[t]] = 1.0 - (tick - s.track_tick[t]) / TRACKS_LAST
        if a > 0:
            n = 0
            while n < SIGHT and 0 <= x < W and 0 <= y < H and s.level[y * W + x] <= s.level[here] + 1:
                n += 1
                x += STEP_X[a]
                y += STEP_Y[a]
            o[P_OPEN] = n / SIGHT


def see_foragers(s, i, p, who, reach):
    """The others: how near, how alike, whether partner or family. And their voices, which need no line of sight."""
    closest = [1e18] * PLACES
    for j in range(len(s.px)):
        if j == i or s.energy[j] <= 0.0:
            continue
        ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
        d2 = ex * ex + ey * ey
        if d2 > VOICE * VOICE:
            continue
        w = wedge(ex, ey)
        if s.voice[j] > 0:
            put(p[w], P_VOICE + s.voice[j] - 1, near(d2, VOICE))
        if sees_point(s, i, s.px[j], s.py[j], reach) < 0.0:
            continue
        v = near(d2, SIGHT)
        family = s.mother[i] == s.uid[j] or (s.mother[j] == s.uid[i] and s.age[j] < NURSING)
        for q in (w, 0) if d2 <= REACH * REACH else (w,):
            put(p[q], P_FORAGER, v)
            if d2 < closest[q]:
                closest[q] = d2
                who[q] = j
                p[q][P_FACE] = likeness(s, i, j) * v if s.parts & FACES else 0.0
            if s.mate[i] == j:
                put(p[q], P_MATE, v)
            if family:
                put(p[q], P_FAMILY, v)


def see_animals(s, i, p, reach):
    for a in range(len(s.ax)):
        if s.afood[a] <= 0.0:
            continue
        ex, ey = s.ax[a] - s.px[i], s.ay[a] - s.py[i]
        d2 = ex * ex + ey * ey
        if d2 > HEARING * HEARING:
            continue
        w, kind = wedge(ex, ey), s.akind[a]
        if s.acry[a]:
            put(p[w], P_CRY + s.animal_cry[kind], near(d2, HEARING))
        if sees_animal(s, i, a, reach) >= 0.0:
            put(p[w], P_ANIMAL + s.animal_look[kind], near(d2, SIGHT))
            if d2 <= REACH * REACH:
                put(p[0], P_ANIMAL + s.animal_look[kind], near(d2, SIGHT))


def feel(s, i, here, tick):
    """The inside: needs, pains, tastes, effort, and what it just did."""
    o = [0.0] * SELF
    lit = light(s, tick)
    o[S_ENERGY] = s.energy[i] / s.cap[i]
    o[S_GUT] = s.gut[i] / (GUT * s.mass[i])
    o[S_WATER] = s.water[i] / WATER_FULL
    o[S_COLD] = (BODY_TEMPERATURE - s.core[i]) / (BODY_TEMPERATURE - COLD_CORE)
    v = (feels(s, i, here, tick, lit) - critical(s, i)) / 20.0
    o[S_AIR] = -1.0 if v < -1.0 else 1.0 if v > 1.0 else v
    o[S_HOT] = v - 0.4 if v > 0.4 else 0.0
    o[S_HURT] = s.hurt[i]
    o[S_TIRED] = s.tired[i]
    o[S_SICK] = 1.0 if s.sick[i] > 0 else 0.0
    o[S_POISON] = s.poison[i] if s.poison[i] < 1.0 else 1.0
    o[S_AGE] = s.age[i] / MAX_AGE
    o[S_LIGHT] = lit
    o[S_WARM_YEAR] = season(s, tick)
    o[S_STORM] = 1.0 if s.weather[0] > 0 else 0.0
    o[S_BLOCKED] = float(s.blocked[i])
    o[S_EFFORT] = 10.0 * s.effort[i]
    o[S_MOVED] = s.moved[i] / BASE_SPEED
    o[S_BITTER] = s.bitter[i]
    o[S_SWEET] = s.sweet[i]
    o[S_HOLDS] = s.held[i] / (HANDS * s.mass[i])
    o[S_WORKED] = s.held_quality[i] if s.held[i] > 0.0 else 0.0
    o[S_PREGNANT] = s.pregnant[i] / PREGNANCY
    o[S_READY] = float(s.ready[i])
    o[S_FEMALE] = float(s.female[i])
    o[S_INFANT] = 1.0 if s.age[i] < NURSING else 0.0
    o[S_SWIMS] = 1.0 if s.kind[here] == SEA or is_wet(s, here) else 0.0
    pain = s.hurt[i] - s.felt[i]
    o[S_PAIN] = 5.0 * pain if pain > 0.0 else 0.0
    o[S_HELPED] = 1.0 if s.helped[i] >= 0 else 0.0
    o[S_STRUCK] = 1.0 if s.harmed[i] >= 0 else 0.0
    o[S_COMPANY] = s.company[i]
    if not s.parts & HIDDEN_BODY:
        for g in range(BODY_GENES):
            o[S_BODY + g] = s.genes[i][g]
    o[S_DID + DID[s.last_action[i]]] = 1.0
    o[SELF - 1] = 1.0
    return o
