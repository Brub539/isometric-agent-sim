"""Three ways to mix two genomes into the child in slot c."""
from ..rng import rand01, randint
from ..settings import N_GENES


def uniform(s, a, b, c):
    """Each gene from either parent with equal chance."""
    for g in range(N_GENES):
        s.genes[c, g] = s.genes[a, g] if rand01(s.rng) < 0.5 else s.genes[b, g]


def single_point(s, a, b, c):
    """One parent up to a cut, the other after it."""
    cut = 1 + randint(s.rng, N_GENES - 1)
    for g in range(N_GENES):
        s.genes[c, g] = s.genes[a, g] if g < cut else s.genes[b, g]


def two_point(s, a, b, c):
    """One parent, except for a stretch from the other."""
    i, j = randint(s.rng, N_GENES), randint(s.rng, N_GENES)
    low, high = (i, j) if i < j else (j, i)
    for g in range(N_GENES):
        s.genes[c, g] = s.genes[b, g] if low <= g <= high else s.genes[a, g]


def cross(s, a, b, c):
    if s.crossover == 0:
        uniform(s, a, b, c)
    elif s.crossover == 1:
        single_point(s, a, b, c)
    else:
        two_point(s, a, b, c)
