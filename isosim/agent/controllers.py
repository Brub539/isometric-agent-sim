"""Who decides. The learned mind lives in learning/network.py; these are the rivals it is measured against.

greedy    this project's original rule: walk straight at the nearest food in sight, stumble at random
          when blocked or when nothing is visible
planner   a deliberately strong opponent. Runs Dijkstra over the terrain in sight, priced with its own
          body's true costs, walks to the food that pays best, rests while well fed, listens to its
          friends, seeks partners when ready, and explores with a steady heading when hungry and lost.
          It is told more than the network: exact terrain ten tiles out, where the network gets four.
wander    acts at random and marks the floor
"""
import heapq

from ..rng import rand01, randint
from ..settings import (BASAL_COST, BASE_SPEED, CLIMB_COST, DX, DY, EFFORT, MOVE_COST, SIGHT, SPEED, STEP_TO_ACTION,
                        WATER)
from ..world.food import meal
from ..world.terrain import passable
from .body import capacity
from .genome import climbing, pace
from .vision import look, sees_food, sight

LEARNED, GREEDY, PLANNER, WANDER = 0, 1, 2, 3
NAMES = ("Learned", "Greedy", "Planner", "Random")

# When the planner bothers to get up, as a share of the energy it could hold. Picked by a grid
# search on validation islands.
EAT_BELOW = 0.7
SEARCH_BELOW = 0.3

SPAN = 2 * SIGHT + 1


def sign(v):
    return 1 if v > 0 else -1 if v < 0 else 0


def toward(sx, sy):
    return STEP_TO_ACTION[(sx + 1) * 3 + sy + 1]


def decide(s, i, kind):
    if kind == GREEDY:
        return greedy(s, i)
    if kind == PLANNER:
        return planner(s, i)
    return randint(s.mind, 9)


def greedy(s, i):
    f = look(s, i, sight(s))
    if f < 0:
        return randint(s.mind, 9)
    if s.blocked[i]:
        return 1 + randint(s.mind, 8)
    return toward(sign(int(s.foodx[f]) - int(s.px[i])), sign(int(s.foody[f]) - int(s.py[i])))


def planner(s, i):
    full = s.energy[i] / capacity(int(s.age[i]))
    if s.mate[i] >= 0:
        j = int(s.mate[i])
        return aim(s.px[i], s.py[i], int(s.px[j]), int(s.py[j]))
    if full > EAT_BELOW:
        return 0
    reach = sight(s)
    x0, y0 = int(s.px[i]), int(s.py[i])
    goals = {}
    for f in range(len(s.foodx)):
        if sees_food(s, i, f, reach):
            fx, fy = int(s.foodx[f]), int(s.foody[f])
            goals[(fy - y0 + SIGHT) * SPAN + fx - x0 + SIGHT] = meal(s, i, fy * s.W + fx)
    if goals:
        c = best_route(s, i, x0, y0, goals)
        if c >= 0:
            return aim(s.px[i], s.py[i], x0 + c % SPAN - SIGHT, y0 + c // SPAN - SIGHT)
    if s.told[i] >= 0:
        f = int(s.told[i])
        return aim(s.px[i], s.py[i], int(s.foodx[f]), int(s.foody[f])) if not s.blocked[i] else 1 + randint(s.mind, 8)
    if full > SEARCH_BELOW:
        return 0
    a = int(s.heading[i])
    if a == 0 or s.blocked[i] or rand01(s.mind) < 0.02 or not dry_ahead(s, x0, y0, a):
        for _ in range(8):
            a = 1 + randint(s.mind, 8)
            if dry_ahead(s, x0, y0, a):
                break
        s.heading[i] = a
    return a


def best_route(s, i, x0, y0, goals):
    """First cell on the way to the food with the best balance of meal and journey, or -1."""
    start = SIGHT * SPAN + SIGHT
    dist = [1e18] * (SPAN * SPAN)
    prev = [-1] * (SPAN * SPAN)
    dist[start] = 0.0
    heap = [(0.0, start)]
    best, target, left = -1e18, -1, len(goals)
    while heap and left > 0:
        d, c = heapq.heappop(heap)
        if d > dist[c]:
            continue
        if c in goals:
            left -= 1
            if goals[c] - d > best:
                best, target = goals[c] - d, c
        cx, cy = c % SPAN, c // SPAN
        x, y = x0 + cx - SIGHT, y0 + cy - SIGHT
        kind = int(s.ttype[y * s.W + x])
        per_tile = (BASAL_COST + MOVE_COST * EFFORT[kind]) / (BASE_SPEED * SPEED[kind] * pace(s, i, kind))
        for a in range(1, 9):
            sx, sy = sign(DX[a]), sign(DY[a])
            nx, ny = cx + sx, cy + sy
            if nx < 0 or ny < 0 or nx >= SPAN or ny >= SPAN:
                continue
            if not passable(s.W, s.H, s.level, x, y, x + sx, y + sy):
                continue
            up = int(s.level[(y + sy) * s.W + x + sx]) - int(s.level[y * s.W + x])
            far = 1.4142135623730951 if sx != 0 and sy != 0 else 1.0
            nd = d + per_tile * far + (CLIMB_COST * climbing(s, i) * up if up > 0 else 0.0)
            n = ny * SPAN + nx
            if nd < dist[n]:
                dist[n] = nd
                prev[n] = c
                heapq.heappush(heap, (nd, n))
    if target < 0:
        return -1
    while prev[target] != start and target != start:
        target = prev[target]
    return target


def dry_ahead(s, x0, y0, a):
    x, y = x0 + sign(DX[a]), y0 + sign(DY[a])
    return passable(s.W, s.H, s.level, x0, y0, x, y) and s.ttype[y * s.W + x] != WATER


def aim(px, py, tx, ty):
    """The compass step that heads for the centre of tile (tx, ty)."""
    ex, ey = tx + 0.5 - px, ty + 0.5 - py
    sx = 0 if -0.25 < ex < 0.25 else sign(ex)
    sy = 0 if -0.25 < ey < 0.25 else sign(ey)
    return toward(sx, sy)
