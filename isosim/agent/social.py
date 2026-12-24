"""Living together: warmth, and catching what the neighbours have."""
from ..rng import rand01
from ..settings import (BOND, CONTACT_REACH, DISEASE, HUDDLE_REACH, INFECTION, RESISTANCE, SICK_FOR, SOCIAL, SPILLOVER)
from .genome import likeness


def affinity(s, i, j):
    """How close two foragers are, 0 to 1: both must care, and those who look alike care more."""
    return (s.genes[i][BOND] + s.genes[j][BOND]) * 0.5 * (0.5 + 0.5 * likeness(s, i, j))


def apart2(s, i, j):
    ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
    return ex * ex + ey * ey


def mingle(s):
    """Work out how much company everyone has. Runs once per tick."""
    for i in range(len(s.px)):
        total = 0.0
        if s.energy[i] > 0.0 and s.parts & SOCIAL:
            for j in range(len(s.px)):
                if j != i and s.energy[j] > 0.0 and apart2(s, i, j) <= HUDDLE_REACH * HUDDLE_REACH:
                    total += affinity(s, i, j)
        s.company[i] = total if total < 1.0 else 1.0


def contagion(s):
    """The sick infect whoever is near and not immune. Now and then an illness comes in from the wild."""
    if not s.parts & DISEASE:
        return
    for i in range(len(s.px)):
        if s.energy[i] <= 0.0 or s.sick[i] > 0 or s.immune[i] > 0:
            continue
        caught = rand01(s.rng) < SPILLOVER
        odds = INFECTION * (1.0 - 0.7 * s.genes[i][RESISTANCE])
        for j in range(len(s.px)):
            if s.sick[j] > 0 and s.energy[j] > 0.0 and apart2(s, i, j) <= CONTACT_REACH * CONTACT_REACH:
                if rand01(s.rng) < odds:
                    caught = True
        if caught:
            s.sick[i] = SICK_FOR + 1
