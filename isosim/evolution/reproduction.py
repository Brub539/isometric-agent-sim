"""Births: conceived by two parents who meet and pay for it, or, in the fixed-population mode, to replace the dead."""
from ..agent.body import resize
from ..agent.genome import founder_genes, same_species
from ..rng import rand01, randint
from ..settings import (ADULT, ARRIVE_THIRSTY, BIRTH_FULL, BIRTH_REST, BIRTHS, BODY_TEMPERATURE, FATHER_COST, FATHER_REST, FERTILE_END, GENES,
                        GOMPERTZ_GROWTH, GOMPERTZ_START, MATE_REACH, N_GENES, PREGNANCY, SEXES, SIGHT, SPECIES_GAP, WATER_FULL)
from .crossover import cross
from .mutation import mutate
from .selection import select


def can_breed(s, i):
    """Grown up, well fed, recovered from the last child, and not too old to bear one."""
    if not s.parts & BIRTHS or s.energy[i] <= 0.0 or s.age[i] < ADULT or s.rest[i] > 0 or s.pregnant[i] > 0:
        return False
    if s.female[i] and s.parts & SEXES and s.age[i] >= FERTILE_END:
        return False
    return s.energy[i] >= BIRTH_FULL * s.cap[i]


def close_kin(s, i, j):
    """Parent and child, or two children of one mother or father. They do not pair up."""
    if s.mother[i] == s.uid[j] or s.father[i] == s.uid[j] or s.mother[j] == s.uid[i] or s.father[j] == s.uid[i]:
        return True
    return s.mother[i] >= 0 and (s.mother[i] == s.mother[j] or s.father[i] == s.father[j])


def suited(s, i, j):
    """Could i and j have a child, if both were ready and close?"""
    return (j != i and s.team[i] == s.team[j] and not (s.parts & SEXES and s.female[i] == s.female[j])
            and not close_kin(s, i, j) and same_species(s, i, j, SPECIES_GAP))


def court(s):
    """Note who is ready, and for each of them the nearest suitable partner."""
    N = len(s.px)
    for i in range(N):
        s.ready[i] = 1 if can_breed(s, i) else 0
    for i in range(N):
        s.mate[i] = -1
        if not s.ready[i]:
            continue
        best = float(SIGHT * SIGHT)
        for j in range(N):
            if s.ready[j]:
                ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
                d2 = ex * ex + ey * ey
                if d2 < best and suited(s, i, j):
                    best = d2
                    s.mate[i] = j


def newborn(s, c, team, x, y, age):
    """Reset slot c to the start of a life. Its genes must be in place already."""
    s.px[c], s.py[c] = x, y
    s.team[c] = team
    s.age[c] = age
    s.female[c] = 1 if rand01(s.rng) < 0.5 else 0
    s.uid[c] = s.next_uid
    s.next_uid += 1
    s.frailty[c] = GOMPERTZ_START
    for _ in range(age):
        s.frailty[c] *= GOMPERTZ_GROWTH
    resize(s, c)
    s.energy[c] = 0.8 * s.cap[c]
    s.water[c] = ARRIVE_THIRSTY if age > 0 else WATER_FULL
    s.core[c] = BODY_TEMPERATURE
    for name in ("last_action", "blocked", "children", "rest", "heading", "pregnant", "sick", "immune", "carried"):
        getattr(s, name)[c] = 0
    for name in ("eaten", "gut", "broth", "hurt", "felt", "poison", "tired", "held", "held_quality", "bitter", "sweet", "moved", "effort",
                 "company", "gifts", "thinking"):
        getattr(s, name)[c] = 0.0
    s.held_look[c] = s.mother_slot[c] = s.sire_slot[c] = s.sire[c] = s.helped[c] = s.harmed[c] = -1
    s.voice[c] = 0


def settle(s, c, team):
    """A founder: random genome, random place, a family line of its own, and already grown up."""
    t = s.land[randint(s.rng, len(s.land))]
    s.genes[c] = founder_genes(s)
    newborn(s, c, team, t % s.W + 0.5, t // s.W + 0.5, ADULT)
    s.mother[c] = s.father[c] = -1
    s.line[c] = s.uid[c]
    s.generation[c] = 0


def mix(s, a, b):
    """The genes of a child of the foragers in slots a and b."""
    if not s.parts & GENES:
        return [0.5] * N_GENES
    child = cross(s, s.genes[a], s.genes[b])
    mutate(s, child)
    return child


def conceive(s):
    """Every ready female looks for a partner within reach, and picks one by the selection rule."""
    N = len(s.px)
    for k in range(N):
        a = (k + s.tick) % N
        if not s.ready[a] or not can_breed(s, a) or (s.parts & SEXES and not s.female[a]):
            continue
        pool = []
        for j in range(N):
            if s.ready[j] and can_breed(s, j):
                ex, ey = s.px[j] - s.px[a], s.py[j] - s.py[a]
                if ex * ex + ey * ey <= MATE_REACH * MATE_REACH and suited(s, a, j):
                    pool.append(j)
        if not pool:
            continue
        b = select(s, pool)
        s.unborn[a] = mix(s, a, b)
        s.pregnant[a] = PREGNANCY
        s.rest[a], s.rest[b] = BIRTH_REST, FATHER_REST
        s.energy[b] -= FATHER_COST
        s.sire[a], s.sire_slot[a] = s.uid[b], b
        s.sire_generation[a] = s.generation[b]
        s.conceived[a] = b + 1


def deliver(s):
    """Children whose time has come are born, if the island has a slot left for them."""
    if not s.parts & BIRTHS:
        return
    c = 0
    for a in range(len(s.px)):
        if s.energy[a] <= 0.0 or s.pregnant[a] != 1:
            continue
        while c < len(s.px) and s.energy[c] > 0.0:
            c += 1
        if c == len(s.px):
            return
        s.genes[c] = list(s.unborn[a])
        newborn(s, c, s.team[a], s.px[a], s.py[a], 0)
        s.pregnant[a] = 0
        s.mother[c], s.mother_slot[c], s.father[c] = s.uid[a], a, s.sire[a]
        s.line[c] = s.line[a]
        s.generation[c] = 1 + (s.generation[a] if s.generation[a] > s.sire_generation[a] else s.sire_generation[a])
        s.children[a] += 1
        b = s.sire_slot[a]
        if s.uid[b] == s.sire[a]:
            s.children[b] += 1
        s.born[c] = a + 1


def replace(s, c):
    """Fixed population: whoever dies is followed at once by a grown child of two living members of its team."""
    pool = [j for j in range(len(s.px)) if j != c and s.energy[j] > 0.0 and s.team[j] == s.team[c]]
    if len(pool) < 2:
        settle(s, c, s.team[c])
        s.born[c] = -1
        return
    a, b = select(s, pool), select(s, pool)
    s.genes[c] = mix(s, a, b)
    t = s.land[randint(s.rng, len(s.land))]
    newborn(s, c, s.team[c], t % s.W + 0.5, t // s.W + 0.5, ADULT)
    s.mother[c], s.father[c] = s.uid[a], s.uid[b]
    s.line[c] = s.line[a]
    s.generation[c] = 1 + (s.generation[a] if s.generation[a] > s.generation[b] else s.generation[b])
    s.children[a] += 1
    s.children[b] += 1
    s.born[c], s.conceived[c] = a + 1, b + 1
