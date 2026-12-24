"""Eleven genes between 0 and 1, and what each does to a body. None is free.

hacns1                climbing gets cheap; the limbs that do it raise the resting rate
bipedalism            quick on open ground, slow in water, forest, on rock and in snow
dietary_flexibility   roots and juicy plants feed well and poisons do less harm; sweet things and staples feed badly
social_bonding        company keeps one warmer
body_size             stronger, faster, deeper reserves; costs more to run and to feed
coat                  keeps the cold out, and the heat in
resistance            infections catch less often and hurt less; keeping watch costs energy
face1 to face4        do nothing at all, except that relatives look alike

Real HACNS1 is a stretch of DNA that changed fast on the way to humans and is linked to how limbs
develop. The others are traits that many genes shape together. Here each is a single number.
"""
from ..rng import rand01
from ..settings import BIPEDALISM, BODY_GENES, FACE, FACES, GENES, GRASS, HACNS1, JUICY, N_GENES, ROOT, SAND, STAPLE, SWEET


def founder_genes(s):
    """A genome from nowhere, for the first generation."""
    drawn = [rand01(s.rng) for _ in range(N_GENES)]
    return drawn if s.parts & GENES else [0.5] * BODY_GENES + drawn[BODY_GENES:]


def pace(s, i, kind):
    """Speed multiplier from build and ground."""
    b = s.genes[i][BIPEDALISM]
    return 0.65 + 0.7 * b if kind == GRASS or kind == SAND else 1.35 - 0.7 * b


def digests(d, nature):
    """The share of a food's energy that a gut with dietary flexibility d gets out of it."""
    if nature == STAPLE or nature == SWEET:
        return 1.35 - 0.9 * d
    return 0.45 + 0.9 * d if nature == ROOT or nature == JUICY else 1.0


def climbing(s, i):
    """Multiplier on what going uphill adds to the cost of a step."""
    return 1.9 - 1.6 * s.genes[i][HACNS1]


def likeness(s, i, j):
    """How alike two faces are, 0 to 1. Relatives share genes, so they share features."""
    if not s.parts & FACES:
        return 0.5
    gap = 0.0
    for g in range(FACE, N_GENES):
        gap += abs(s.genes[i][g] - s.genes[j][g])
    return 1.0 - 0.5 * gap if gap < 2.0 else 0.0


def same_species(s, i, j, gap):
    """Close enough in their body genes to have children?"""
    total = 0.0
    for g in range(BODY_GENES):
        total += abs(s.genes[i][g] - s.genes[j][g])
    return total <= gap * BODY_GENES
