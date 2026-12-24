"""Ray-cast sight, and the numbers a mind receives."""
from ..settings import (CELLS, DAY, MAX_AGE, N_ACTIONS, N_GENES, NEAREST, SEEN_BERRIES, SEEN_BODY, SEEN_FRIENDS, SEEN_GENES,
                        SEEN_GROUP, SEEN_HEIGHT, SEEN_MATE, SEEN_NEAREST, SEEN_RIVALS, SEEN_ROOTS, SEEN_SKY, SEEN_SLOW,
                        SEEN_TOLD, SIDE, SIGHT, SPEED, WATER, WINDOW, GRASS)
from ..world.food import worth
from ..world.sunlight import brightness
from .body import capacity


def can_see(W, level, x0, y0, x1, y1):
    """Cast a ray from one level above the ground here to half a level above the ground there.

    Every tile the straight line crosses must stay below it. Heights are doubled and the line is
    multiplied through by n, which keeps the comparison in whole numbers.
    """
    dx, dy = x1 - x0, y1 - y0
    n = max(abs(dx), abs(dy))
    mine = int(level[y0 * W + x0])
    drop = 2 * (int(level[y1 * W + x1]) - mine) - 1
    for k in range(1, n):
        tx = x0 + (2 * dx * k + n) // (2 * n)
        ty = y0 + (2 * dy * k + n) // (2 * n)
        if 2 * n * (int(level[ty * W + tx]) - mine - 1) > drop * k:
            return False
    return True


def sight(s):
    """How far one can see now: half as far at night, everything from mid-morning on."""
    if not s.sun:
        return float(SIGHT)
    b = 3.0 * brightness(int(s.tick[0]))
    return SIGHT * (0.5 + 0.5 * (b if b < 1.0 else 1.0))


def distance2(s, i, f):
    """Squared distance from forager i to the middle of plant f, or a huge number if the slot is empty."""
    if s.foodx[f] < 0:
        return 1e18
    ex, ey = s.foodx[f] + 0.5 - s.px[i], s.foody[f] + 0.5 - s.py[i]
    return ex * ex + ey * ey


def sees_food(s, i, f, reach):
    return (distance2(s, i, f) <= reach * reach
            and can_see(s.W, s.level, int(s.px[i]), int(s.py[i]), int(s.foodx[f]), int(s.foody[f])))


def look(s, i, reach):
    """The nearest plant forager i can see, or -1."""
    best, found = 1e9, -1
    for f in range(len(s.foodx)):
        if distance2(s, i, f) < best and sees_food(s, i, f, reach):
            best, found = distance2(s, i, f), f
    return found


def observe(s, i, out):
    """Everything the network is told, written into ``out``. See settings.py for the layout."""
    W, H = s.W, s.H
    x0, y0 = int(s.px[i]), int(s.py[i])
    here = y0 * W + x0
    mine = int(s.level[here])
    out[:] = 0.0
    c = 0
    for dy in range(-WINDOW, WINDOW + 1):
        for dx in range(-WINDOW, WINDOW + 1):
            x, y = x0 + dx, y0 + dy
            if x < 0 or y < 0 or x >= W or y >= H:
                out[SEEN_HEIGHT + c] = 1.0
                out[SEEN_SLOW + c] = 1.0
            else:
                t = y * W + x
                h = (int(s.level[t]) - mine) / 4.0
                out[SEEN_HEIGHT + c] = -1.0 if h < -1.0 else 1.0 if h > 1.0 else h
                out[SEEN_SLOW + c] = 1.0 - SPEED[int(s.ttype[t])] / 1.2
            c += 1

    reach = sight(s)
    best = [1e9] * NEAREST
    who = [-1] * NEAREST
    for f in range(len(s.foodx)):
        if not sees_food(s, i, f, reach):
            continue
        d2 = distance2(s, i, f)
        fx, fy = int(s.foodx[f]), int(s.foody[f])
        wx, wy = fx - x0 + WINDOW, fy - y0 + WINDOW
        if 0 <= wx < SIDE and 0 <= wy < SIDE:
            layer = SEEN_BERRIES if s.ttype[fy * W + fx] == GRASS else SEEN_ROOTS
            out[layer + wy * SIDE + wx] = 1.0
        if d2 < best[NEAREST - 1]:
            j = NEAREST - 1
            while j > 0 and d2 < best[j - 1]:
                best[j] = best[j - 1]
                who[j] = who[j - 1]
                j -= 1
            best[j] = d2
            who[j] = f
    for j in range(NEAREST):
        f = who[j]
        if f >= 0:
            t = int(s.foody[f]) * W + int(s.foodx[f])
            o = SEEN_NEAREST + 4 * j
            out[o] = (s.foodx[f] + 0.5 - s.px[i]) / SIGHT
            out[o + 1] = (s.foody[f] + 0.5 - s.py[i]) / SIGHT
            out[o + 2] = (int(s.level[t]) - mine) / 4.0
            out[o + 3] = worth(s, i, t)

    for j in range(len(s.px)):
        if j != i and s.energy[j] > 0.0:
            wx, wy = int(s.px[j]) - x0 + WINDOW, int(s.py[j]) - y0 + WINDOW
            if 0 <= wx < SIDE and 0 <= wy < SIDE:
                layer = SEEN_FRIENDS if s.team[j] == s.team[i] else SEEN_RIVALS
                out[layer + wy * SIDE + wx] = 1.0

    if s.told[i] >= 0:
        f = int(s.told[i])
        out[SEEN_TOLD] = (s.foodx[f] + 0.5 - s.px[i]) / SIGHT
        out[SEEN_TOLD + 1] = (s.foody[f] + 0.5 - s.py[i]) / SIGHT
        out[SEEN_TOLD + 2] = 1.0
    out[SEEN_GROUP] = s.groupx[i] / SIGHT
    out[SEEN_GROUP + 1] = s.groupy[i] / SIGHT
    out[SEEN_GROUP + 2] = s.groupw[i] / 3.0 if s.groupw[i] < 3.0 else 1.0
    out[SEEN_GROUP + 3] = s.warmth[i]
    if s.mate[i] >= 0:
        j = int(s.mate[i])
        out[SEEN_MATE] = (s.px[j] - s.px[i]) / SIGHT
        out[SEEN_MATE + 1] = (s.py[j] - s.py[i]) / SIGHT
        out[SEEN_MATE + 2] = 1.0
    out[SEEN_MATE + 3] = float(s.ready[i])

    tick = int(s.tick[0])
    if s.sun:
        out[SEEN_SKY] = brightness(tick)
        out[SEEN_SKY + 1] = (tick % DAY) / DAY
        out[SEEN_SKY + 2] = reach / SIGHT
    for g in range(N_GENES):
        out[SEEN_GENES + g] = s.genes[i, g]

    b = SEEN_BODY
    cap = capacity(int(s.age[i]))
    out[b] = s.energy[i] / 100.0
    out[b + 1] = cap / 100.0
    out[b + 2] = s.energy[i] / cap
    out[b + 3] = s.age[i] / MAX_AGE
    out[b + 4] = s.px[i] - x0 - 0.5
    out[b + 5] = s.py[i] - y0 - 0.5
    out[b + 6] = 1.0 if s.ttype[here] == WATER else 0.0
    out[b + 7] = s.flowx[here]
    out[b + 8] = s.flowy[here]
    out[b + 9] = float(s.blocked[i])
    for j in range(N_ACTIONS):
        out[b + 10 + j] = 1.0 if j == s.last_action[i] else 0.0
