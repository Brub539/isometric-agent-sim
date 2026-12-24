"""Births: from two parents who meet and pay for it, or, in the fixed-population mode, to replace the dead."""
from ..agent.body import adult, capacity
from ..agent.genome import founder
from ..rng import randint
from ..settings import BIRTH_COST, BIRTH_FULL, BIRTH_REST, BIRTH_YIELD, MATE_REACH, SIGHT
from .crossover import cross
from .mutation import mutate
from .selection import select


def can_breed(s, i):
    """Grown up, well fed, and recovered from the last child."""
    return bool(s.births and s.energy[i] > 0.0 and adult(s, i) and s.rest[i] == 0
                and s.energy[i] >= BIRTH_FULL * capacity(int(s.age[i])) and s.energy[i] > BIRTH_COST)


def close_kin(s, i, j):
    """Parent and child, or two children of one mother or father. They do not pair up."""
    if s.mother[i] == s.uid[j] or s.father[i] == s.uid[j] or s.mother[j] == s.uid[i] or s.father[j] == s.uid[i]:
        return True
    return bool(s.mother[i] >= 0 and (s.mother[i] == s.mother[j] or s.father[i] == s.father[j]))


def court(s):
    """Note who is ready, and for each of them the nearest possible partner in sight."""
    N = len(s.px)
    for i in range(N):
        s.ready[i] = 1 if can_breed(s, i) else 0
    for i in range(N):
        s.mate[i] = -1
        best = float(SIGHT * SIGHT)
        if not s.ready[i]:
            continue
        for j in range(N):
            if j != i and s.ready[j] and s.team[i] == s.team[j]:
                ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
                d2 = ex * ex + ey * ey
                if d2 < best and not close_kin(s, i, j):
                    best = d2
                    s.mate[i] = j


def newborn(s, c, team, x, y, energy):
    """Reset slot c to the first tick of a life."""
    s.px[c], s.py[c] = x, y
    s.energy[c] = energy
    s.team[c] = team
    s.age[c] = s.last_action[c] = s.blocked[c] = s.children[c] = 0
    s.eaten[c] = 0.0
    s.rest[c] = 0
    s.heading[c] = 0
    s.uid[c] = s.next_uid[0]
    s.next_uid[0] += 1


def settle(s, c, team):
    """A founder: random genome, random place, a family line of its own."""
    t = int(s.land[randint(s.rng, len(s.land))])
    newborn(s, c, team, t % s.W + 0.5, t // s.W + 0.5, capacity(0))
    founder(s, c)
    s.mother[c] = s.father[c] = -1
    s.line[c] = s.uid[c]
    s.generation[c] = 0


def inherit(s, a, b, c):
    """Fill in the genome and the family tree of a child of a (its mother) and b."""
    if s.genetic:
        cross(s, a, b, c)
        mutate(s, c)
    else:
        s.genes[c] = 0.5
    s.mother[c], s.father[c] = s.uid[a], s.uid[b]
    s.line[c] = s.line[a]
    s.generation[c] = 1 + (s.generation[a] if s.generation[a] > s.generation[b] else s.generation[b])
    s.children[a] += 1
    s.children[b] += 1


def breed(s):
    """Every ready adult looks for a partner within reach, and picks one by the selection rule."""
    N = len(s.px)
    t0 = int(s.tick[0])
    for k in range(N):
        a = (k + t0) % N
        if not s.ready[a] or not can_breed(s, a):
            continue
        n = 0
        for j in range(N):
            if j != a and s.ready[j] and s.team[a] == s.team[j] and can_breed(s, j):
                ex, ey = s.px[j] - s.px[a], s.py[j] - s.py[a]
                if ex * ex + ey * ey <= MATE_REACH * MATE_REACH and not close_kin(s, a, j):
                    s.pool[n] = j
                    n += 1
        if n == 0:
            continue
        c = 0
        while c < N and s.energy[c] > 0.0:
            c += 1
        if c == N:
            return                                  # the island is full
        b = select(s, s.pool, n)
        s.energy[a] -= BIRTH_COST
        s.energy[b] -= BIRTH_COST
        s.rest[a] = s.rest[b] = BIRTH_REST
        newborn(s, c, int(s.team[a]), s.px[a], s.py[a], 2.0 * BIRTH_COST * BIRTH_YIELD)
        inherit(s, a, b, c)
        s.born[a] += 1
        s.born[b] += 1


def replace(s, c):
    """Fixed population: whoever dies is followed by a child of two living members of its species."""
    n = 0
    for j in range(len(s.px)):
        if j != c and s.energy[j] > 0.0 and s.team[j] == s.team[c]:
            s.pool[n] = j
            n += 1
    team = int(s.team[c])
    if n < 2:
        settle(s, c, team)
        return
    a, b = select(s, s.pool, n), select(s, s.pool, n)
    t = int(s.land[randint(s.rng, len(s.land))])
    newborn(s, c, team, t % s.W + 0.5, t // s.W + 0.5, capacity(0))
    inherit(s, a, b, c)
