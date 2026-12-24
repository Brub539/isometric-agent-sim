"""Three ways to pick one candidate by fitness. ``pool`` holds slots, the first ``n`` of them valid."""
from ..rng import rand01, randint
from ..settings import TOURNAMENT


def fitness(s, i):
    """How well a life has gone so far: time survived and food gathered."""
    return 0.2 * s.age[i] + s.eaten[i]


def tournament(s, pool, n):
    """Best of a few drawn at random."""
    best = int(pool[randint(s.rng, n)])
    for _ in range(TOURNAMENT - 1):
        other = int(pool[randint(s.rng, n)])
        if fitness(s, other) > fitness(s, best):
            best = other
    return best


def roulette(s, pool, n):
    """Chance in proportion to fitness."""
    total = 0.0
    for k in range(n):
        total += fitness(s, int(pool[k]))
    mark = rand01(s.rng) * total
    for k in range(n):
        mark -= fitness(s, int(pool[k]))
        if mark < 0.0:
            return int(pool[k])
    return int(pool[n - 1])


def rank(s, pool, n):
    """Chance in proportion to place: the best of n is n times as likely as the worst."""
    mark = rand01(s.rng) * (n * (n + 1) // 2)
    for k in range(n):
        place = 1
        for m in range(n):
            a, b = fitness(s, int(pool[m])), fitness(s, int(pool[k]))
            if a < b or (a == b and m < k):
                place += 1
        mark -= place
        if mark < 0.0:
            return int(pool[k])
    return int(pool[n - 1])


def select(s, pool, n):
    if s.selection == 0:
        return tournament(s, pool, n)
    if s.selection == 1:
        return roulette(s, pool, n)
    return rank(s, pool, n)
