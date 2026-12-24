"""Animals. Two kinds hunt, two graze, and foragers can be prey, hunter or neither.

stalker   waits in forest and marsh, unseen until close, and strikes from there
chaser    runs prey down over open ground by day; groups are left alone
grazer    harmless; flees, tires, and is good to eat
boar      minds its own business until somebody hits it
"""
from math import sqrt

from ..rng import rand01, randint
from ..settings import (ANIMAL_BIRTH, ANIMAL_COST, ANIMAL_FULL, ANIMALS, BITE, BOAR, CHASER, CRY_ODDS, DX, DY, FOREST,
                        GRASS, GRAZER, GRAZING, HERD, HUDDLE_REACH, KILL_MEAL, KILL_SLEEP, KILLED, MARSH, MOBBING, NOTICE,
                        RECOVER, RETURN_ODDS, ROAM, RUN, SEA, STALKER, STAMINA, STEP_X, STEP_Y)
from .nature import fire_near, is_wet
from .sunlight import light
from .terrain import passable

ROAMING, CHASING, RESTING, FLEEING = range(4)


def in_cover(s, t):
    return s.kind[t] == FOREST or s.kind[t] == MARSH


def appear(s, a, x, y, food):
    s.ax[a], s.ay[a] = x, y
    s.afood[a] = food
    s.amode[a] = s.aclock[a] = s.acry[a] = s.await_[a] = 0
    s.ahurt[a] = 0.0
    s.aheading[a] = 1 + randint(s.rng, 8)
    s.aprey[a] = -1


def populate(s):
    """The first animals, in every slot but one of each six."""
    for a in range(len(s.ax)):
        s.akind[a] = HERD[a % len(HERD)]
        if a % 6 != 5:
            t = s.land[randint(s.rng, len(s.land))]
            appear(s, a, t % s.W + 0.5, t // s.W + 0.5, 80.0)


def advance(s, a, dx, dy, v):
    """Move animal a by v along (dx, dy), sliding along whatever is in the way. Animals do not swim."""
    for fx, fy in ((1.0, 1.0), (1.0, 0.0), (0.0, 1.0)):
        nx, ny = s.ax[a] + dx * v * fx, s.ay[a] + dy * v * fy
        if nx < 0.0 or ny < 0.0 or nx >= s.W or ny >= s.H or (nx == s.ax[a] and ny == s.ay[a]):
            continue
        t = int(ny) * s.W + int(nx)
        if s.kind[t] == SEA or is_wet(s, t):
            continue
        if passable(s.W, s.H, s.level, int(s.ax[a]), int(s.ay[a]), int(nx), int(ny)):
            s.ax[a], s.ay[a] = nx, ny
            return True
    return False


def roam(s, a, kind):
    """Amble along, turning now and then; a stalker keeps to its cover."""
    h = s.aheading[a]
    x, y = int(s.ax[a]) + STEP_X[h], int(s.ay[a]) + STEP_Y[h]
    turn = rand01(s.rng) < 0.03
    if kind == STALKER and 0 <= x < s.W and 0 <= y < s.H:
        here = int(s.ay[a]) * s.W + int(s.ax[a])
        if in_cover(s, here) and not in_cover(s, y * s.W + x):
            turn = True
    if turn or not advance(s, a, DX[h], DY[h], ROAM):
        s.aheading[a] = 1 + randint(s.rng, 8)


def friends_around(s, i):
    """How many foragers stand with i, itself included."""
    n = 0
    for j in range(len(s.px)):
        if s.energy[j] > 0.0:
            ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
            if ex * ex + ey * ey <= HUDDLE_REACH * HUDDLE_REACH:
                n += 1
    return n


def safe(s, i):
    """Hunters keep away from hearths and cannot get into a finished shelter."""
    return (s.hearths > 0 and fire_near(s, s.px[i], s.py[i])) or s.shelter[int(s.py[i]) * s.W + int(s.px[i])] > 0.6


def nearest(s, a, reach, hunting):
    """The closest prey, or for a grazer the closest threat: a forager slot, -2 - animal slot, or -1.

    Hunters pass over groups, and over infants on a mother's back, who go with her.
    """
    best, found = reach * reach, -1
    for i in range(len(s.px)):
        if s.energy[i] > 0.0 and not s.carried[i]:
            ex, ey = s.px[i] - s.ax[a], s.py[i] - s.ay[a]
            d2 = ex * ex + ey * ey
            if d2 < best and not (hunting and (friends_around(s, i) >= MOBBING or safe(s, i))):
                best, found = d2, i
    for b in range(len(s.ax)):
        if s.afood[b] > 0.0 and (s.akind[b] == GRAZER if hunting else s.akind[b] <= CHASER):
            ex, ey = s.ax[b] - s.ax[a], s.ay[b] - s.ay[a]
            d2 = ex * ex + ey * ey
            if d2 < best:
                best, found = d2, -2 - b
    return found


def position(s, who):
    """Where a target is, or None if it is gone."""
    if who >= 0:
        return (s.px[who], s.py[who]) if s.energy[who] > 0.0 else None
    b = -2 - who
    return (s.ax[b], s.ay[b]) if s.afood[b] > 0.0 else None


def run(s, a, where, away, v):
    """Head for a point, or away from it. Returns the squared distance before the move."""
    ex, ey = where[0] - s.ax[a], where[1] - s.ay[a]
    d2 = ex * ex + ey * ey
    if d2 > 0.0:
        length = sqrt(d2)
        if v > length and not away:
            v = length
        k = -1.0 if away else 1.0
        if not advance(s, a, k * ex / length, k * ey / length, v) and away:
            h = 1 + randint(s.rng, 8)
            advance(s, a, DX[h], DY[h], v)
    return d2


def hunt(s, a, kind, tick, lit, die):
    """One tick of a hunter's life."""
    s.afood[a] -= ANIMAL_COST
    if s.afood[a] <= 0.0:
        s.afood[a] = 0.0
        return
    here = int(s.ay[a]) * s.W + int(s.ax[a])
    awake = in_cover(s, here) or lit < 0.25 if kind == STALKER else lit > 0.15
    if s.amode[a] == ROAMING:
        if awake and s.afood[a] < ANIMAL_BIRTH:
            who = nearest(s, a, NOTICE[kind], True)
            if who != -1:
                s.amode[a], s.aprey[a], s.aclock[a] = CHASING, who, STAMINA[kind]
        if s.amode[a] == ROAMING and awake:
            roam(s, a, kind)
    if s.amode[a] == CHASING:
        chase(s, a, kind, die)


def chase(s, a, kind, die):
    where = position(s, s.aprey[a])
    if where is None or s.aclock[a] == 0:
        s.amode[a], s.aclock[a] = RESTING, RECOVER[kind]
        return
    d2 = run(s, a, where, False, RUN[kind])
    if d2 > 0.64 or s.await_[a] > 0:
        return
    s.await_[a] = 5
    who = s.aprey[a]
    if who >= 0:
        s.hurt[who] += BITE[kind] / (0.4 + 0.6 * s.mass[who])
        if s.hurt[who] < 1.0:
            return
        die(s, who, KILLED)
    else:
        s.ahurt[-2 - who] += BITE[kind]
        if s.ahurt[-2 - who] < 0.8:
            return
        s.afood[-2 - who] = 0.0
    if kind != BOAR:
        full = s.afood[a] + KILL_MEAL
        s.afood[a] = full if full < ANIMAL_FULL else ANIMAL_FULL
    s.amode[a], s.aclock[a] = RESTING, KILL_SLEEP


def graze(s, a, kind, die):
    """One tick for a grazer or a boar."""
    here = int(s.ay[a]) * s.W + int(s.ax[a])
    if s.kind[here] == GRASS or s.kind[here] == FOREST:
        s.afood[a] += GRAZING * (s.moist[here] if s.moist[here] < s.rich[here] else s.rich[here])
    else:
        s.afood[a] -= 0.02
        if s.afood[a] <= 0.0:
            s.afood[a] = 0.0
            return
    if s.amode[a] == CHASING:
        chase(s, a, kind, die)
        return
    if s.amode[a] == ROAMING and kind == GRAZER:
        who = nearest(s, a, NOTICE[GRAZER], False)
        if who != -1:
            s.amode[a], s.aprey[a], s.aclock[a] = FLEEING, who, STAMINA[GRAZER]
    if s.amode[a] == FLEEING:
        where = position(s, s.aprey[a])
        if where is None or s.aclock[a] == 0:
            s.amode[a], s.aclock[a] = RESTING, RECOVER[GRAZER]
        else:
            run(s, a, where, True, RUN[GRAZER])
    elif s.amode[a] == ROAMING:
        roam(s, a, kind)


def leave_tracks(s, a, tick):
    t = int(s.ay[a]) * s.W + int(s.ax[a])
    s.track_look[t] = s.animal_look[s.akind[a]]
    s.track_tick[t] = tick


def multiply(s, a):
    """A well-fed animal shares its reserves with a young one, if its kind has a slot free."""
    if s.afood[a] < ANIMAL_BIRTH:
        return
    for b in range(len(s.ax)):
        if s.akind[b] == s.akind[a] and s.afood[b] <= 0.0:
            half = 0.5 * s.afood[a]
            s.afood[a] = half
            appear(s, b, s.ax[a], s.ay[a], half)
            return
    if s.akind[a] >= GRAZER:
        s.afood[a] = ANIMAL_BIRTH


def move_animals(s, tick, die):
    """One tick for every animal. ``die`` is called with (state, forager slot, cause) for each kill."""
    if not s.parts & ANIMALS:
        return
    lit = light(s, tick)
    for a in range(len(s.ax)):
        s.acry[a] = 0
        if s.afood[a] <= 0.0:
            continue
        if rand01(s.rng) < CRY_ODDS:
            s.acry[a] = 1
        if s.aclock[a] > 0:
            s.aclock[a] -= 1
        if s.await_[a] > 0:
            s.await_[a] -= 1
        if s.amode[a] == RESTING and s.aclock[a] == 0:
            s.amode[a] = ROAMING
        kind = s.akind[a]
        if kind <= CHASER:
            hunt(s, a, kind, tick, lit, die)
        else:
            graze(s, a, kind, die)
        if s.afood[a] > 0.0:
            left = s.ahurt[a] - 0.003
            s.ahurt[a] = left if left > 0.0 else 0.0
            leave_tracks(s, a, tick)
            multiply(s, a)
    if len(s.ax) and rand01(s.rng) < RETURN_ODDS:       # one may swim over, of a kind that has died out
        a = randint(s.rng, len(s.ax))
        for b in range(len(s.ax)):
            if s.akind[b] == s.akind[a] and s.afood[b] > 0.0:
                return
        t = s.land[randint(s.rng, len(s.land))]
        appear(s, a, t % s.W + 0.5, t // s.W + 0.5, 80.0)
