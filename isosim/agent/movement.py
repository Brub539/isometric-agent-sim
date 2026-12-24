"""Walking, climbing, swimming, and what they cost."""
from ..settings import (BASE_SPEED, CURRENT, D, DOWNHILL, DX, DY, EFFORT, FRESH, HANDS, SAND, SLOPES, SPEED, STEP_X, STEP_Y,
                        TIRING, UPHILL, WALK_COST)
from ..world.nature import is_wet
from ..world.terrain import passable
from .genome import climbing, pace


def ground_at(s, t):
    """What one walks on. A river bed without water is sand."""
    return SAND if s.kind[t] == FRESH and s.dry[s.body[t]] else s.kind[t]


def try_move(s, i, nx, ny):
    """Put forager i at (nx, ny) if the tile there can be entered."""
    if nx < 0.0 or ny < 0.0 or nx >= s.W or ny >= s.H:
        return False
    if not passable(s.W, s.H, s.level, int(s.px[i]), int(s.py[i]), int(nx), int(ny)):
        return False
    s.px[i] = nx
    s.py[i] = ny
    return True


def stride(s, i, kind):
    """Tiles this body covers in a tick on such ground."""
    fit = (1.0 - 0.4 * s.tired[i]) * (1.0 - 0.4 * s.hurt[i]) * (1.0 - 0.2 * s.held[i] / HANDS)
    return BASE_SPEED * SPEED[kind] * pace(s, i, kind) * (0.7 + 0.3 * s.mass[i]) * fit


def slope_factor(s, i, t, a):
    """What the hill ahead does to the cost of a step. A gentle way down is cheaper than the flat."""
    if not s.parts & SLOPES:
        return 1.0
    x, y = t % s.W, t // s.W
    nx, ny = x + STEP_X[a], y + STEP_Y[a]
    if not passable(s.W, s.H, s.level, x, y, nx, ny):
        return 1.0
    d = s.level[ny * s.W + nx] - s.level[t]
    return 1.0 + (UPHILL - 1.0) * climbing(s, i) if d > 0 else DOWNHILL if d < 0 else 1.0


def walk(s, i, t, a):
    """Take compass step a. Returns the energy it cost; sets ``blocked`` if nothing gave way."""
    kind = ground_at(s, t)
    v = stride(s, i, kind)
    hill = slope_factor(s, i, t, a)
    nx, ny = s.px[i] + DX[a] * v, s.py[i] + DY[a] * v
    far = v
    if not try_move(s, i, nx, ny):
        slide = STEP_X[a] != 0 and STEP_Y[a] != 0       # along the obstacle
        far = v * D
        if not (slide and (try_move(s, i, nx, s.py[i]) or try_move(s, i, s.px[i], ny))):
            s.blocked[i] = 1
            return 0.0
    s.moved[i] = far
    more = s.tired[i] + TIRING
    s.tired[i] = more if more < 1.0 else 1.0
    return WALK_COST * far * (s.mass[i] + 0.2 * s.held[i]) * EFFORT[kind] * hill


def drift(s, i, t):
    """Rivers carry whoever is in them."""
    if (s.flowx[t] != 0.0 or s.flowy[t] != 0.0) and is_wet(s, t):
        try_move(s, i, s.px[i] + s.flowx[t] * CURRENT, s.py[i] + s.flowy[t] * CURRENT)
