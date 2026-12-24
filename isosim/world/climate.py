"""Rain, seasons, weather, and the temperature of the air."""
from ..rng import rand01, randint
from ..settings import (DAY_SWING, DROUGHT_ODDS, FOREST, GRASS, LIGHTNING_ODDS, SEASON_SWING, SEASONS, STORM_COOLING, STORM_ODDS,
                        WEATHER, YEAR)

WINDS = ((1, 0), (0, 1), (-1, 0), (0, -1))


def rainfall(W, H, h, sea, wind):
    """How wet each tile is, 0 to 1.

    Air blows in from one side. Over water it fills up; over land it loses a little rain everywhere
    and much more where the ground forces it up. What passes the crest is dry: a rain shadow.
    """
    sx, sy = WINDS[wind]
    rain = [0.0] * (W * H)
    lines, length = (H, W) if sx else (W, H)
    way = 32.0 / length                       # a bigger map is a longer way, not a drier one
    for k in range(lines):
        damp, before = 1.0, sea
        for j in range(length):
            x = (j if sx > 0 else W - 1 - j) if sx else k
            y = (j if sy > 0 else H - 1 - j) if sy else k
            t = y * W + x
            if h[t] <= sea:
                damp += 0.20 * way * (1.0 - damp)
                rain[t] = damp
                before = sea
                continue
            climb = h[t] - before
            before = h[t]
            fall = damp * (0.022 * way + (0.8 * climb if climb > 0.0 else 0.0))
            if fall > 0.5 * damp:
                fall = 0.5 * damp
            damp += 0.012 * way - fall              # plants breathe some of it back
            wet = 5.0 * fall + 0.62 * damp
            rain[t] = wet if wet < 1.0 else 1.0
    for _ in range(2):                        # no rain front is a straight line
        out = list(rain)
        for y in range(H):
            for x in range(W):
                total, count = 0.0, 0
                for ny in range(max(0, y - 1), min(H, y + 2)):
                    for nx in range(max(0, x - 1), min(W, x + 2)):
                        total += rain[ny * W + nx]
                        count += 1
                out[y * W + x] = total / count
        rain = out
    return rain


def swing(phase):
    """A smooth wave through 0, 1, 0, -1 over one turn, made of two parabolas."""
    p = 2.0 * phase
    return 4.0 * p * (1.0 - p) if p < 1.0 else -4.0 * (p - 1.0) * (2.0 - p)


def season(s, tick):
    """1 in high summer, -1 in deep winter. The world begins in spring."""
    return swing((tick % YEAR) / YEAR) if s.parts & SEASONS else 0.0


def air(s, t, tick, light):
    """Air temperature over tile t, in degrees Celsius."""
    v = s.warmth[t] + SEASON_SWING * season(s, tick) + DAY_SWING * (light - 0.45)
    return v - STORM_COOLING if s.weather[0] > 0 else v


def wetness(s, tick):
    """Multiplier on rain: springs are wet, late summers dry, storms pour, droughts withhold."""
    w = 1.0
    if s.parts & SEASONS:
        w += 0.35 * swing(((tick + YEAR // 4) % YEAR) / YEAR)
    if s.weather[0] > 0:
        w += 0.8
    if s.weather[1] > 0:
        w *= 0.3
    return w


def change_weather(s, tick):
    """``weather`` holds the ticks left of a storm and of a drought. Storms bring lightning."""
    if not s.parts & WEATHER:
        return
    for k in (0, 1):
        if s.weather[k] > 0:
            s.weather[k] -= 1
    if s.weather[0] == 0 and s.weather[1] == 0 and rand01(s.rng) < STORM_ODDS:
        s.weather[0] = 60 + randint(s.rng, 100)
    if s.weather[1] == 0 and s.weather[0] == 0 and rand01(s.rng) < DROUGHT_ODDS:
        s.weather[1] = 500 + randint(s.rng, 500)
    if s.weather[0] > 0 and rand01(s.rng) < LIGHTNING_ODDS:
        t = s.land[randint(s.rng, len(s.land))]
        if (s.kind[t] == GRASS or s.kind[t] == FOREST) and rand01(s.rng) > 0.4 + s.moist[t]:
            s.burning[t] = 1
            s.fires = 1
