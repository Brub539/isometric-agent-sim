"""The sun: how bright it is, how low it stands, and which ground its hills leave in shade."""
from ..settings import DAY, DAYLIGHT, SUN, SUN_SLOPE

HORIZON_REACH = 12
MEAN_LIGHT = 0.4                            # of the parabola below, over a whole day


def brightness(tick):
    """0 at night, rising to 1 at noon along a parabola."""
    u = (tick % DAY) / DAY / DAYLIGHT
    return 4.0 * u * (1.0 - u) if u < 1.0 else 0.0


def light(s, tick):
    """Light now, 0 to 1. Clouds take more than half of it."""
    b = brightness(tick) if s.parts & SUN else MEAN_LIGHT
    return 0.45 * b if s.weather[0] > 0 else b


def sun_side(tick):
    """0 while the sun climbs on the right of the map (+x, -y), 1 while it sinks on the left."""
    return 0 if (tick % DAY) / DAY < 0.5 * DAYLIGHT else 1


def horizon(W, H, level):
    """For each tile, how steeply one must look up to see over the hills on either side.

    Returned as one list, right-hand side first. Terrain never moves, so this is done once.
    """
    out = [0.0] * (2 * W * H)
    for side in (0, 1):
        s = 1 if side == 0 else -1
        for y in range(H):
            for x in range(W):
                here = int(level[y * W + x])
                top = 0.0
                for k in range(1, HORIZON_REACH + 1):
                    nx, ny = x + s * k, y - s * k
                    if nx < 0 or ny < 0 or nx >= W or ny >= H:
                        break
                    slope = (int(level[ny * W + nx]) - here) / k
                    if slope > top:
                        top = slope
                out[side * W * H + y * W + x] = top
    return out


def sunlit(s, t, tick):
    """Does direct light reach tile t now?"""
    if not s.parts & SUN:
        return True
    return SUN_SLOPE * brightness(tick) > s.horizon[sun_side(tick) * s.W * s.H + t]
