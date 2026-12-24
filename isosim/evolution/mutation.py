"""Three ways a child's genome can differ from what it inherited."""
from ..rng import rand01, randint, randnormal
from ..settings import MUTATION_RATE, MUTATION_SIZE, N_GENES


def gaussian(s, v):
    """A small step. Most mutations change little."""
    v = v + MUTATION_SIZE * randnormal(s.rng)
    return 0.0 if v < 0.0 else 1.0 if v > 1.0 else v


def uniform(s, v):
    """Forget the inherited value altogether."""
    return rand01(s.rng)


def bit_flip(s, v):
    """Flip one bit of the gene written as an 8-bit number: a tiny change or a huge one."""
    q = int(v * 255.0 + 0.5)
    return (q ^ (1 << randint(s.rng, 8))) / 255.0


def mutate(s, genes):
    for g in range(N_GENES):
        if rand01(s.rng) < MUTATION_RATE:
            genes[g] = (gaussian, uniform, bit_flip)[s.mutation](s, genes[g])
