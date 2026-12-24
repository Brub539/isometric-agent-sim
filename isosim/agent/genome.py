"""Four genes between 0 and 1, and what each does to a body. None is free.

hacns1                climbing gets cheap; the limbs that do it raise the resting rate
bipedalism            quick on grass and sand, slow in water, on rock and in snow
dietary_flexibility   roots become good food, berries a little worse
social_bonding        warnings, warmth and help between friends; the giver pays for the help

Real HACNS1 is a stretch of DNA that changed fast on the way to humans and is linked to how limbs
develop. The other three are traits that many genes shape together. Here each is a single number.
"""
from ..rng import rand01
from ..settings import BIPEDALISM, GRASS, HACNS1, LIMB_UPKEEP, N_GENES, SAND


def founder(s, i):
    """A genome from nowhere, for the first generation."""
    for g in range(N_GENES):
        u = rand01(s.rng)
        s.genes[i, g] = u if s.genetic else 0.5


def pace(s, i, kind):
    """Speed multiplier from build and ground."""
    b = s.genes[i, BIPEDALISM]
    return 0.75 + 0.5 * b if kind == GRASS or kind == SAND else 1.25 - 0.5 * b


def climbing(s, i):
    """Multiplier on the cost of going up."""
    return 1.5 - s.genes[i, HACNS1]


def upkeep(s, i):
    return LIMB_UPKEEP * s.genes[i, HACNS1]
