"""Three ways to pick one of a pool of candidates by fitness, and one that ignores it."""
from ..rng import rand01, randint
from ..settings import TOURNAMENT


def fitness(s, i):
    """How well a life has gone so far: time survived and food digested."""
    return 0.2 * s.age[i] + s.eaten[i]


def tournament(s, pool):
    """Best of a few drawn at random."""
    best = pool[randint(s.rng, len(pool))]
    for _ in range(TOURNAMENT - 1):
        other = pool[randint(s.rng, len(pool))]
        if fitness(s, other) > fitness(s, best):
            best = other
    return best


def roulette(s, pool):
    """Chance in proportion to fitness."""
    total = 0.0
    for i in pool:
        total += fitness(s, i)
    mark = rand01(s.rng) * total
    for i in pool:
        mark -= fitness(s, i)
        if mark < 0.0:
            return i
    return pool[-1]


def rank(s, pool):
    """Chance in proportion to place: the best of n is n times as likely as the worst."""
    n = len(pool)
    mark = rand01(s.rng) * (n * (n + 1) // 2)
    for k in range(n):
        place = 1
        for m in range(n):
            a, b = fitness(s, pool[m]), fitness(s, pool[k])
            if a < b or (a == b and m < k):
                place += 1
        mark -= place
        if mark < 0.0:
            return pool[k]
    return pool[-1]


def chance(s, pool):
    """Anyone. What still changes under this is drift."""
    return pool[randint(s.rng, len(pool))]


def select(s, pool):
    return (tournament, roulette, rank, chance)[s.selection](s, pool)
