"""Metabolism and the stages of a life."""
from ..settings import BASAL_COST, CHILL_COST, HUDDLE_WARMTH, MATURE, MAX_AGE
from ..world.sunlight import brightness
from .genome import upkeep


def capacity(age):
    """Energy a body can hold: a Beta(2,5) curve over life, scaled to 45-100. Growth, prime, decline."""
    x = age / MAX_AGE
    q = 1.0 - x
    return 45.0 + 55.0 * (x * q * q * q * q / 0.08192)


def resting_cost(s, i):
    """Energy per tick just to stay alive. Nights are cold; company keeps some of the cold out."""
    dark = 1.0 - brightness(int(s.tick[0])) if s.sun else 0.6
    return BASAL_COST + upkeep(s, i) + CHILL_COST * dark * (1.0 - HUDDLE_WARMTH * s.warmth[i])


def adult(s, i):
    return s.age[i] >= MATURE
