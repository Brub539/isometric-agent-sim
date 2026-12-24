"""Walking, climbing, swimming, and what they cost."""
from ..settings import BASE_SPEED, CLIMB_COST, CURRENT, DX, DY, EFFORT, MOVE_COST, SPEED, WATER
from ..world.terrain import passable
from .genome import climbing, pace


def try_move(s, i, nx, ny):
    """Put forager i at (nx, ny) if the tile there can be entered. Returns levels climbed, or -1."""
    if nx < 0.0 or ny < 0.0 or nx >= s.W or ny >= s.H:
        return -1
    x0, y0, x1, y1 = int(s.px[i]), int(s.py[i]), int(nx), int(ny)
    if not passable(s.W, s.H, s.level, x0, y0, x1, y1):
        return -1
    s.px[i] = nx
    s.py[i] = ny
    d = int(s.level[y1 * s.W + x1]) - int(s.level[y0 * s.W + x0])
    return d if d > 0 else 0


def walk(s, i, a):
    """Take compass step a. Returns the energy it cost; sets ``blocked`` if nothing gave way."""
    kind = int(s.ttype[int(s.py[i]) * s.W + int(s.px[i])])
    v = BASE_SPEED * SPEED[kind] * pace(s, i, kind)
    nx = s.px[i] + DX[a] * v
    ny = s.py[i] + DY[a] * v
    up = try_move(s, i, nx, ny)
    if up < 0 and DX[a] != 0.0 and DY[a] != 0.0:        # slide along the obstacle
        up = try_move(s, i, nx, s.py[i])
        if up < 0:
            up = try_move(s, i, s.px[i], ny)
    if up < 0:
        s.blocked[i] = 1
        return 0.0
    return MOVE_COST * EFFORT[kind] + CLIMB_COST * climbing(s, i) * up


def drift(s, i):
    """Rivers carry whoever is in them."""
    here = int(s.py[i]) * s.W + int(s.px[i])
    if s.ttype[here] == WATER and (s.flowx[here] != 0.0 or s.flowy[here] != 0.0):
        try_move(s, i, s.px[i] + s.flowx[here] * CURRENT, s.py[i] + s.flowy[here] * CURRENT)
