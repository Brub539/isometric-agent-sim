"""Work: treating food, lighting and tending fires, planting, building.

Every step pays a little by itself, so half a skill already helps. Which treatment suits which food,
and on which ground a fire catches, differs from island to island.
"""
from ..rng import rand01
from ..settings import (BUILDING, CATCH, CATCH_RARELY, COOK, CRACK, CRUMBLE, FUEL, FUEL_FULL, GROWTH, MEAT, SEA, SEEDLING, SOAK,
                        SPOIL, SPROUT, WITHERED, WORK, WORK_COST)
from ..world.nature import fire_near, is_wet
from .hands import can_drink


def can_treat(s, i, t, how):
    """Cracking needs only hands, soaking needs water, cooking needs a hearth."""
    if how == SOAK:
        return can_drink(s, t)
    return how == CRACK or (s.hearths > 0 and fire_near(s, s.px[i], s.py[i]))


def answers_to(s, look):
    """The treatment that improves a food: CRACK, SOAK, COOK, or 0. Meat is always better cooked."""
    if look == MEAT:
        return COOK
    k = s.treat[look]
    return CRACK + k - 1 if k > 0 else 0


def treat(s, i, t, how):
    """One tick of work on the food in hand. Returns the energy spent."""
    if s.held[i] <= 0.0 or not can_treat(s, i, t, how):
        return 0.0
    if answers_to(s, s.held_look[i]) == how:
        q = s.held_quality[i] + WORK
        s.held_quality[i] = q if q < 1.0 else 1.0
    else:
        left = s.held[i] - SPOIL
        s.held[i] = left if left >= WITHERED else 0.0
    return WORK_COST


def light_fire(s, i, t):
    """Tend the hearth here, or try to start one."""
    if s.kind[t] == SEA or is_wet(s, t):
        return 0.0
    if s.hearth[t] > 0:
        fuel = s.hearth[t] + FUEL
        s.hearth[t] = fuel if fuel < FUEL_FULL else FUEL_FULL
    elif s.weather[0] == 0 and rand01(s.rng) < (CATCH if s.kind[t] == s.tinder else CATCH_RARELY):
        s.hearth[t] = FUEL
        s.hearths += 1
    return WORK_COST


def plant(s, i, t):
    """Set some of the food in hand into the ground, where it may grow."""
    look = s.held_look[i]
    if s.held[i] < SEEDLING or look == MEAT or not s.fertile[t] or s.plant_at[t] >= 0 or s.burning[t] > 0:
        return 0.0
    left = s.held[i] - SEEDLING
    s.held[i] = left if left >= WITHERED else 0.0
    if rand01(s.rng) < GROWTH[s.kind[t]] * (s.moist[t] + 0.3):
        for f in range(len(s.plantx)):
            if s.plantx[f] < 0:
                s.plant_at[t] = f
                s.plantx[f] = t % s.W
                s.planty[f] = t // s.W
                s.look[f] = look
                s.count[look] += 1
                s.biomass[f] = SPROUT
                s.planted += 1
                break
    return WORK_COST


def build(s, i, t):
    if s.kind[t] == SEA or is_wet(s, t):
        return 0.0
    v = s.shelter[t] + BUILDING * s.mass[i]
    s.shelter[t] = v if v < 1.0 else 1.0
    return WORK_COST


def wear(s, tick):
    """Fires burn down every tick; shelters crumble, a tenth of the map at a time."""
    if s.hearths > 0:
        burning = 0
        for t in range(s.W * s.H):
            if s.hearth[t] > 0:
                s.hearth[t] -= 1
                if s.hearth[t] > 0:
                    burning += 1
        s.hearths = burning
    for t in range(tick % 10, s.W * s.H, 10):
        if s.shelter[t] > 0.0:
            left = s.shelter[t] - 10 * CRUMBLE
            s.shelter[t] = left if left > 0.0 else 0.0
