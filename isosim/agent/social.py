"""Living together: who counts as a friend, and what friends do for each other."""
from ..settings import BOND, GIVE_REACH, GIVE_SHARE, HACNS1, HUDDLE_REACH, SIGHT, STRANGER, VOICE_REACH
from .body import capacity
from .vision import distance2, look, sees_food, sight


def affinity(s, i, j):
    """0 to 1. Both must care, family counts double, other species not at all."""
    if not s.social or s.team[i] != s.team[j]:
        return 0.0
    a = (s.genes[i, BOND] + s.genes[j, BOND]) / 2.0
    return a if s.line[i] == s.line[j] else a * STRANGER


def apart2(s, i, j):
    ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
    return ex * ex + ey * ey


def mingle(s):
    """Work out warmth, the way to one's friends, and the news they share. Runs once per tick."""
    N = len(s.px)
    reach = sight(s)
    for j in range(N):
        s.spotted[j] = look(s, j, reach) if s.energy[j] > 0.0 and s.social else -1
    for i in range(N):
        s.warmth[i] = s.groupx[i] = s.groupy[i] = s.groupw[i] = 0.0
        s.told[i] = -1
        if s.energy[i] <= 0.0 or not s.social:
            continue
        near = 1e9
        for j in range(N):
            if j == i or s.energy[j] <= 0.0:
                continue
            a = affinity(s, i, j)
            d2 = apart2(s, i, j)
            if a <= 0.0 or d2 > VOICE_REACH * VOICE_REACH * 1.5:
                continue
            if d2 <= HUDDLE_REACH * HUDDLE_REACH:
                s.warmth[i] += a
            if d2 <= SIGHT * SIGHT:
                s.groupx[i] += a * (s.px[j] - s.px[i])
                s.groupy[i] += a * (s.py[j] - s.py[i])
                s.groupw[i] += a
            # A friend calls out what it sees; hands that can point (hacns1) carry the message further.
            f = int(s.spotted[j])
            if f >= 0 and d2 <= VOICE_REACH * VOICE_REACH * a * (0.5 + s.genes[j, HACNS1]):
                e2 = distance2(s, i, f)
                if e2 < near and not sees_food(s, i, f, reach):
                    near = e2
                    s.told[i] = f
        if s.groupw[i] > 0.0:
            s.groupx[i] = s.groupx[i] / s.groupw[i]
            s.groupy[i] = s.groupy[i] / s.groupw[i]
        if s.warmth[i] > 1.0:
            s.warmth[i] = 1.0


def share_meal(s, i, eaten):
    """Pass part of a meal to the hungriest friend at hand, if it is worse off. Returns the amount."""
    if not s.social:
        return 0.0
    mine = s.energy[i] / capacity(int(s.age[i]))
    needy, low = -1, mine
    for j in range(len(s.px)):
        if j != i and s.energy[j] > 0.0 and apart2(s, i, j) <= GIVE_REACH * GIVE_REACH and affinity(s, i, j) > 0.0:
            full = s.energy[j] / capacity(int(s.age[j]))
            if full < low:
                needy, low = j, full
    if needy < 0:
        return 0.0
    gift = GIVE_SHARE * s.genes[i, BOND] * eaten
    if s.line[i] != s.line[needy]:
        gift = gift * STRANGER
    room = capacity(int(s.age[needy])) - s.energy[needy]
    if gift > room:
        gift = room
    s.energy[needy] += gift
    s.energy[i] -= gift
    return gift
