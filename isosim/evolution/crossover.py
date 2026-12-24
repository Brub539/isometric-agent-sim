"""Three ways to mix two genomes. Each takes two lists of genes and returns the child's."""
from ..rng import rand01, randint
from ..settings import N_GENES


def uniform(s, a, b):
    """Each gene from either parent with equal chance."""
    return [a[g] if rand01(s.rng) < 0.5 else b[g] for g in range(N_GENES)]


def single_point(s, a, b):
    """One parent up to a cut, the other after it."""
    cut = 1 + randint(s.rng, N_GENES - 1)
    return a[:cut] + b[cut:]


def two_point(s, a, b):
    """One parent, except for a stretch from the other."""
    i, j = randint(s.rng, N_GENES), randint(s.rng, N_GENES)
    low, high = (i, j) if i < j else (j, i)
    return a[:low] + b[low:high + 1] + a[high + 1:]


def cross(s, a, b):
    return (uniform, single_point, two_point)[s.crossover](s, a, b)
