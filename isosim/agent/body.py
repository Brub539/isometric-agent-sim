"""One tick of being alive: growing, ageing, digesting, keeping warm, losing water, healing."""
from math import sqrt

from ..rng import rand01
from ..settings import (ADULT, AGEING, BARE_CRITICAL, BASAL_COST, BODY_TEMPERATURE, COAT, COAT_GAIN, COLD_CORE, COMFORT, DIGEST,
                        EXPOSURE, FEVER, FIRE_WARMTH, GOMPERTZ_GROWTH, HACNS1, HEALING, HUDDLE_WARMTH, ILLNESS, IMMUNE_FOR,
                        IMMUNE_UPKEEP, LIMB_UPKEEP, MAX_AGE, MILK, MOTHER_COST, MOTHER_REACH, NURSING, OLD, PARCHED,
                        POISON_COST, POISON_HARM, POISON_OUT, POISONED, PREGNANCY, RESISTANCE, SEA, SHELTER_WARMTH, SHIVER, SICK_HARM, SIZE,
                        SWEAT, TEMPERATURE, THIRST, THIRSTY, WATER_FULL, WATER_LOSS, WET_CHILL)
from ..world.climate import air
from ..world.nature import fire_near, is_wet


def resize(s, i):
    """Work out the body that goes with age and genes: its mass, as a multiple of 60 kg, and its reserves.

    The reserves follow the Beta(2, 5) curve of the first version of this project: growth, prime, decline.
    """
    age = s.age[i]
    m = 0.6 + 0.8 * s.genes[i][SIZE]
    if age < ADULT:
        m = m * (0.25 + 0.75 * age / ADULT)
    x = age / MAX_AGE
    q = 1.0 - x
    s.mass[i] = m
    s.cap[i] = m * (45.0 + 55.0 * (x * q * q * q * q / 0.08192))


def basal(s, i):
    """Kleiber's law: a body at rest burns energy in proportion to its mass to the power 3/4."""
    r = sqrt(s.mass[i])
    rate = 1.0 + LIMB_UPKEEP * s.genes[i][HACNS1] + IMMUNE_UPKEEP * s.genes[i][RESISTANCE] + s.thinking[i]
    if s.sick[i] > 0:
        rate += FEVER
    return BASAL_COST * r * sqrt(r) * rate


def feels(s, i, t, tick, lit):
    """How warm the air is to a body on tile t, in C."""
    v = air(s, t, tick, lit)
    if s.hearths > 0 and fire_near(s, s.px[i], s.py[i]):
        v += FIRE_WARMTH
    return v - WET_CHILL if s.kind[t] == SEA or is_wet(s, t) else v


def critical(s, i):
    """The air temperature below which this body must burn extra to stay warm."""
    return BARE_CRITICAL - COAT_GAIN * s.genes[i][COAT]


def keep_warm(s, i, t, tick, lit, rate):
    """Scholander and Irving's model. Returns the extra energy burned; sweating costs water instead."""
    if not s.parts & TEMPERATURE:
        return 0.0
    v, low = feels(s, i, t, tick, lit), critical(s, i)
    core = s.core[i]
    extra = 0.0
    if v < low:
        need = (low - v) / (BODY_TEMPERATURE - low) * (1.0 - HUDDLE_WARMTH * s.company[i]) * (1.0 - SHELTER_WARMTH * s.shelter[t])
        extra = need if need < SHIVER else SHIVER
        core -= 0.03 * (need - extra)
    elif v > low + COMFORT and s.parts & THIRSTY:
        s.water[i] -= SWEAT * (v - low - COMFORT) * (1.0 - SHELTER_WARMTH * s.shelter[t])
    if core < BODY_TEMPERATURE:
        core += 0.02
    s.core[i] = core if core < BODY_TEMPERATURE else BODY_TEMPERATURE
    return rate * extra


def mother_near(s, i):
    """Slot of the living mother of i, or -1."""
    m = s.mother_slot[i]
    return m if m >= 0 and s.energy[m] > 0.0 and s.uid[m] == s.mother[i] else -1


def nurse(s, i):
    """The young live on their mother's reserves while she is close and has any to spare."""
    m = mother_near(s, i)
    if m < 0 or s.age[i] >= NURSING or s.energy[m] < 0.2 * s.cap[m]:
        return
    ex, ey = s.px[m] - s.px[i], s.py[m] - s.py[i]
    if ex * ex + ey * ey > MOTHER_REACH * MOTHER_REACH:
        return
    if s.energy[i] < s.cap[i]:
        e = s.energy[i] + MILK
        s.energy[i] = e if e < s.cap[i] else s.cap[i]
        s.energy[m] -= 1.2 * MILK
    if s.water[i] < WATER_FULL and s.water[m] > 0.3:
        w = s.water[i] + 0.3
        s.water[i] = w if w < WATER_FULL else WATER_FULL
        s.water[m] -= 0.3


def live(s, i, t, tick, lit):
    """Everything a body does on its own in one tick. Returns why it died, or 0."""
    s.age[i] += 1
    if s.rest[i] > 0:
        s.rest[i] -= 1
    resize(s, i)
    s.frailty[i] *= GOMPERTZ_GROWTH
    if (s.parts & AGEING and rand01(s.rng) < s.frailty[i]) or s.age[i] >= MAX_AGE:
        return OLD
    rate = basal(s, i)
    cost = rate + keep_warm(s, i, t, tick, lit, rate)
    if s.pregnant[i] > 0:
        cost += MOTHER_COST / PREGNANCY
        if s.pregnant[i] > 1:
            s.pregnant[i] -= 1

    if s.gut[i] > 0.0:                          # digestion
        part = DIGEST * s.mass[i]
        if part >= s.gut[i]:
            e = s.broth[i]
            s.gut[i] = s.broth[i] = 0.0
        else:
            e = s.broth[i] * (part / s.gut[i])
            s.gut[i] -= part
            s.broth[i] -= e
        s.gained[i] = e
        s.eaten[i] += e
        cost -= e
    e = s.energy[i] - cost
    s.energy[i] = s.cap[i] if e > s.cap[i] else e
    nurse(s, i)

    harm, why = 0.0, 0
    if s.parts & THIRSTY:
        s.water[i] -= WATER_LOSS
        if s.water[i] < 0.0:
            s.water[i] = 0.0
            harm, why = harm + PARCHED, THIRST
    if s.core[i] < COLD_CORE:
        harm, why = harm + 0.004 * (COLD_CORE - s.core[i]), EXPOSURE
    if s.poison[i] > 0.0:
        harm, why = harm + POISON_HARM * s.poison[i], POISONED
        s.energy[i] -= POISON_COST * s.poison[i]
        left = s.poison[i] - POISON_OUT
        s.poison[i] = left if left > 0.0 else 0.0
    if s.sick[i] > 0:
        harm, why = harm + SICK_HARM * (1.0 - 0.8 * s.genes[i][RESISTANCE]), ILLNESS
        s.sick[i] -= 1
        if s.sick[i] == 0:
            s.immune[i] = IMMUNE_FOR
    elif s.immune[i] > 0:
        s.immune[i] -= 1
    if harm > 0.0:
        s.hurt[i] += harm
        if s.hurt[i] >= 1.0:
            return why
    elif s.hurt[i] > 0.0 and s.energy[i] > 0.2 * s.cap[i]:
        left = s.hurt[i] - HEALING
        s.hurt[i] = left if left > 0.0 else 0.0
    return 0
