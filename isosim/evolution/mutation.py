"""Three ways a child's genome can differ from what it inherited."""
from ..rng import rand01, randint, randnormal
from ..settings import MUTATION_RATE, MUTATION_SIZE, N_GENES


def gaussian(s, c, g):
    """A small step. Most mutations change little."""
    v = s.genes[c, g] + MUTATION_SIZE * randnormal(s.rng)
    s.genes[c, g] = 0.0 if v < 0.0 else 1.0 if v > 1.0 else v


def uniform(s, c, g):
    """Forget the inherited value altogether."""
    s.genes[c, g] = rand01(s.rng)


def bit_flip(s, c, g):
    """Flip one bit of the gene written as an 8-bit number: a tiny change or a huge one."""
    q = int(s.genes[c, g] * 255.0 + 0.5)
    s.genes[c, g] = (q ^ (1 << randint(s.rng, 8))) / 255.0


def mutate(s, c):
    for g in range(N_GENES):
        if rand01(s.rng) < MUTATION_RATE:
            if s.mutation == 0:
                gaussian(s, c, g)
            elif s.mutation == 1:
                uniform(s, c, g)
            else:
                bit_flip(s, c, g)
