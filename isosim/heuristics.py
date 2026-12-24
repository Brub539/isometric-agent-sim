"""Hand-written foragers to measure the learned ones against.

``greedy`` is this project's original rule: walk straight at the nearest food in
sight, stumble at random when blocked or when nothing is visible.

``planner`` is a deliberately strong opponent. It runs Dijkstra over the terrain
within sight, priced with the world's true energy costs, walks the cheapest path
to a food, rests while it is well fed, and explores with a steady heading when hungry and lost. It is told more
than the network is: exact terrain ten tiles out, where the network gets four.

``wander`` acts at random and marks the floor.
"""
import heapq

from .rules import (BASAL_COST, BASE_SPEED, CLIMB_COST, DX, DY, EFFORT, MOVE_COST, SIGHT,
                    SPEED, STEP_TO_ACTION, WATER, can_see, capacity, passable, randint, rand01)

LEARNED, GREEDY, PLANNER, WANDER = 0, 1, 2, 3
NAMES = ("Learned", "Greedy", "Planner", "Random")

# When the planner bothers to get up, as a share of the energy it could hold. Picked by a grid
# search on validation worlds; without them it wears itself out and lives half as long.
EAT_BELOW = 0.7
SEARCH_BELOW = 0.3

SPAN = 2 * SIGHT + 1


def sign(v):
    return 1 if v > 0 else -1 if v < 0 else 0


def wander(rng):
    return randint(rng, 9)


def greedy(W, level, foodx, foody, px, py, blocked, rng, i):
    x0, y0 = int(px[i]), int(py[i])
    best, target = 1e9, -1
    for f in range(len(foodx)):
        fx, fy = int(foodx[f]), int(foody[f])
        if fx < 0:
            continue
        ex, ey = fx + 0.5 - px[i], fy + 0.5 - py[i]
        d2 = ex * ex + ey * ey
        if d2 <= SIGHT * SIGHT and d2 < best and can_see(W, level, x0, y0, fx, fy):
            best, target = d2, f
    if target < 0:
        return randint(rng, 9)
    if blocked[i]:
        return 1 + randint(rng, 8)
    sx = sign(int(foodx[target]) - x0)
    sy = sign(int(foody[target]) - y0)
    return STEP_TO_ACTION[(sx + 1) * 3 + sy + 1]


def planner(W, H, level, ttype, foodx, foody, px, py, energy, age, blocked, heading, rng, i):
    full = energy[i] / capacity(int(age[i]))
    if full > EAT_BELOW:
        return 0
    x0, y0 = int(px[i]), int(py[i])
    goals = set()
    for f in range(len(foodx)):
        fx, fy = int(foodx[f]), int(foody[f])
        if fx < 0:
            continue
        ex, ey = fx + 0.5 - px[i], fy + 0.5 - py[i]
        if ex * ex + ey * ey <= SIGHT * SIGHT and can_see(W, level, x0, y0, fx, fy):
            goals.add((fy - y0 + SIGHT) * SPAN + fx - x0 + SIGHT)

    if goals:
        start = SIGHT * SPAN + SIGHT
        dist = [1e18] * (SPAN * SPAN)
        prev = [-1] * (SPAN * SPAN)
        dist[start] = 0.0
        heap = [(0.0, start)]
        while heap:
            d, c = heapq.heappop(heap)
            if d > dist[c]:
                continue
            if c in goals:
                while prev[c] != start and c != start:
                    c = prev[c]
                return aim(px[i], py[i], x0 + c % SPAN - SIGHT, y0 + c // SPAN - SIGHT)
            cx, cy = c % SPAN, c // SPAN
            x, y = x0 + cx - SIGHT, y0 + cy - SIGHT
            kind = int(ttype[y * W + x])
            per_tile = (BASAL_COST + MOVE_COST * EFFORT[kind]) / (BASE_SPEED * SPEED[kind])
            for a in range(1, 9):
                sx, sy = sign(DX[a]), sign(DY[a])
                nx, ny = cx + sx, cy + sy
                if nx < 0 or ny < 0 or nx >= SPAN or ny >= SPAN:
                    continue
                if not passable(W, H, level, x, y, x + sx, y + sy):
                    continue
                up = int(level[(y + sy) * W + x + sx]) - int(level[y * W + x])
                far = 1.4142135623730951 if sx != 0 and sy != 0 else 1.0
                nd = d + per_tile * far + (CLIMB_COST * up if up > 0 else 0.0)
                n = ny * SPAN + nx
                if nd < dist[n]:
                    dist[n] = nd
                    prev[n] = c
                    heapq.heappush(heap, (nd, n))

    # Nothing worth walking to: keep a heading, change it at walls, coasts and now and then.
    if full > SEARCH_BELOW:
        return 0
    a = int(heading[i])
    if a == 0 or blocked[i] or rand01(rng) < 0.02 or not dry_ahead(W, H, level, ttype, x0, y0, a):
        for _ in range(8):
            a = 1 + randint(rng, 8)
            if dry_ahead(W, H, level, ttype, x0, y0, a):
                break
        heading[i] = a
    return a


def dry_ahead(W, H, level, ttype, x0, y0, a):
    x, y = x0 + sign(DX[a]), y0 + sign(DY[a])
    return passable(W, H, level, x0, y0, x, y) and ttype[y * W + x] != WATER


def aim(px, py, tx, ty):
    """The compass step that heads for the centre of tile (tx, ty)."""
    ex, ey = tx + 0.5 - px, ty + 0.5 - py
    sx = 0 if -0.25 < ex < 0.25 else sign(ex)
    sy = 0 if -0.25 < ey < 0.25 else sign(ey)
    return STEP_TO_ACTION[(sx + 1) * 3 + sy + 1]
