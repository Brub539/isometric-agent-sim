"""Soil that dries, soaks, feeds plants and burns."""
from ..rng import rand01
from ..settings import FIRE_EVERY, FIRE_LASTS, FOREST, FRESH, GRASS, SOIL, SOIL_EVERY, WEATHER
from .climate import WINDS, wetness


def begin(s):
    """Before any history: as wet as the climate, and richest where it is wet and low."""
    for t in range(s.W * s.H):
        s.moist[t] = s.rain[t]
        s.rich[t] = 0.35 + 0.5 * s.rain[t] if s.kind[t] > FRESH else 0.0


def renew(s, tick):
    """Every tile moves towards what the season's rain would make it, and rock slowly turns to soil."""
    if not s.parts & SOIL or tick % SOIL_EVERY:
        return
    w = wetness(s, tick)
    for t in range(s.W * s.H):
        aim = s.rain[t] * w
        s.moist[t] += 0.12 * ((aim if aim < 1.0 else 1.0) - s.moist[t])
        if s.kind[t] > FRESH:
            s.rich[t] += 0.012 * (1.0 - s.rich[t])


def feed(s, t, amount):
    """Enrich tile t: a death, or ash."""
    v = s.rich[t] + amount
    s.rich[t] = v if v < 1.0 else 1.0


def spread_fire(s, tick):
    """Fire runs through dry grass and forest, faster with the wind, and leaves ash that feeds the soil."""
    if s.fires == 0 or not s.parts & WEATHER or tick % FIRE_EVERY:
        return
    # ``burning`` counts up from 1. Tiles lit now start at 1 next time, so the order cannot matter.
    lit = 0
    for t in range(s.W * s.H):
        if s.burning[t] <= 0:
            continue
        x, y = t % s.W, t // s.W
        for k in range(4):
            sx, sy = WINDS[k]
            nx, ny = x + sx, y + sy
            if nx < 0 or ny < 0 or nx >= s.W or ny >= s.H:
                continue
            n = ny * s.W + nx
            if s.burning[n] == 0 and (s.kind[n] == GRASS or s.kind[n] == FOREST) and s.scorched[n] == 0:
                push = 1.6 if k == s.wind else 0.8
                if rand01(s.rng) < 0.34 * push * (1.15 - s.moist[n]):
                    s.burning[n] = -1
    for t in range(s.W * s.H):
        if s.burning[t] == -1:
            s.burning[t] = 1
            lit += 1
        elif s.burning[t] > 0:
            s.burning[t] += 1
            if s.burning[t] > FIRE_LASTS:
                s.burning[t] = 0
                s.scorched[t] = 1
                feed(s, t, 0.15)
            else:
                lit += 1
    s.fires = lit


def heal(s, tick):
    """Burnt ground can burn again once it has had time to grow over."""
    if tick % (SOIL_EVERY * 10) == 0 and s.parts & WEATHER:
        for t in range(s.W * s.H):
            if s.scorched[t] > 0:
                s.scorched[t] = (s.scorched[t] + 1) % 4
