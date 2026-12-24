"""Islands: height, water, climate and ground. Built once from a seed; only the soil changes later.

peaks and noise -> outline -> mesas -> two rounds of erosion -> lakes and rivers where rain gathers
-> terraces -> temperature -> kind of ground from warmth and rain
"""
import heapq
from math import sqrt

from ..rng import rand01, randint
from ..settings import (DX, DY, FOREST, FRESH, GRASS, LAPSE, LEVELS, MARSH, MAX_STEP, ROCK, SAND, SEA, SEA_TEMPERATURE,
                        SHAPES, SNOW)
from .climate import rainfall

SIDES = ((1, 0), (0, 1), (-1, 0), (0, -1))
SEA_SHARE = (0.42, 0.62, 0.46, 0.50)        # of the map, by shape
BASE = (0.30, 0.10, 0.18, 0.12)             # height of the plain between the hills


def passable(W, H, level, x0, y0, x1, y1):
    """Can one walk from a tile to its neighbour? Not off the map, and not up or down a cliff."""
    if x1 < 0 or y1 < 0 or x1 >= W or y1 >= H:
        return False
    d = level[y1 * W + x1] - level[y0 * W + x0]
    return -MAX_STEP <= d <= MAX_STEP


def smooth(t):
    return t * t * (3.0 - 2.0 * t)


def cone(W, H, h, cx, cy, r, a):
    """Add a round hill of height a and radius r."""
    for y in range(max(0, int(cy - r)), min(H, int(cy + r) + 2)):
        for x in range(max(0, int(cx - r)), min(W, int(cx + r) + 2)):
            ex, ey = x + 0.5 - cx, y + 0.5 - cy
            q = 1.0 - (ex * ex + ey * ey) / (r * r)
            if q > 0.0:
                h[y * W + x] += a * q * q


def noise(W, H, h, rng, cell, amp):
    """Add smooth random bumps about ``cell`` tiles apart."""
    gw, gh = int(W / cell) + 2, int(H / cell) + 2
    grid = [rand01(rng) for _ in range(gw * gh)]
    for y in range(H):
        gy = y / cell
        iy = int(gy)
        fy = smooth(gy - iy)
        for x in range(W):
            gx = x / cell
            ix = int(gx)
            fx = smooth(gx - ix)
            a, b = grid[iy * gw + ix], grid[iy * gw + ix + 1]
            c, d = grid[(iy + 1) * gw + ix], grid[(iy + 1) * gw + ix + 1]
            top = a + (b - a) * fx
            bot = c + (d - c) * fx
            h[y * W + x] += amp * (top + (bot - top) * fy)


def heightfield(W, H, shape, rng):
    """Raw height. The shape decides where the high ground is and how it meets the sea."""
    m = float(min(W, H))
    crowd = int(W * H / 1024.0)             # how many times a 32x32 island fits
    h = [0.0] * (W * H)
    if shape == 0:                          # one broad island
        for _ in range(4 + randint(rng, 4) + crowd // 2):
            cone(W, H, h, (0.2 + 0.6 * rand01(rng)) * W, (0.2 + 0.6 * rand01(rng)) * H,
                 (0.13 + 0.25 * rand01(rng)) * m, 0.4 + 0.6 * rand01(rng))
    elif shape == 1:                        # many small ones
        for _ in range(7 + crowd):
            cone(W, H, h, (0.1 + 0.8 * rand01(rng)) * W, (0.1 + 0.8 * rand01(rng)) * H,
                 (0.10 + 0.13 * rand01(rng)) * m, 0.4 + 0.6 * rand01(rng))
    elif shape == 2:                        # a sheltered basin inside a ring of hills
        for k in range(16):
            a, b = DX[1 + k // 2], DY[1 + k // 2]
            if k % 2:
                a, b = (a + DX[1 + (k // 2 + 1) % 8]) * 0.54, (b + DY[1 + (k // 2 + 1) % 8]) * 0.54
            r = 0.30 + 0.04 * rand01(rng)
            cone(W, H, h, (0.5 + r * a) * W, (0.5 + r * b) * H, (0.13 + 0.05 * rand01(rng)) * m, 0.5 + 0.5 * rand01(rng))
    else:                                   # a mountain chain across the map
        lean = 0.6 * rand01(rng) - 0.3
        for k in range(7 + crowd // 3):
            t = 0.12 + 0.76 * rand01(rng)
            off = 0.5 + lean * (t - 0.5) * 2.0 + 0.10 * (rand01(rng) - 0.5)
            cone(W, H, h, t * W, off * H, (0.12 + 0.14 * rand01(rng)) * m, 0.5 + 0.6 * rand01(rng))
    noise(W, H, h, rng, m / 3.7, 0.55)
    noise(W, H, h, rng, m / 9.0 if m < 72.0 else 8.0, 0.20)

    for y in range(H):                      # fall off to sea at the edge of the map
        v = (y + 0.5) / H * 2.0 - 1.0
        for x in range(W):
            u = (x + 0.5) / W * 2.0 - 1.0
            q = u * u + v * v - 0.6 * u * u * v * v         # between a circle and a square
            h[y * W + x] = (h[y * W + x] + BASE[shape]) * (1.0 - q * q if q < 1.0 else 0.0)
    h = blur(W, H, h)

    # Mesas go on after the blur so their walls stay sheer; one side is a ramp.
    for _ in range(1 + randint(rng, 3) + crowd):
        cx, cy = (0.15 + 0.7 * rand01(rng)) * W, (0.15 + 0.7 * rand01(rng)) * H
        r = 3.0 + 3.0 * rand01(rng)
        a = 0.20 + 0.16 * rand01(rng)
        way = 1 + randint(rng, 8)
        for y in range(max(0, int(cy - r)), min(H, int(cy + r) + 2)):
            for x in range(max(0, int(cx - r)), min(W, int(cx + r) + 2)):
                ex, ey = x + 0.5 - cx, y + 0.5 - cy
                d2 = ex * ex + ey * ey
                if d2 >= r * r:
                    continue
                q = 1.0 - d2 / (r * r)
                along = ex * DX[way] + ey * DY[way]
                edge = 1.0 if along > 0.0 and along * along > 0.4 * d2 else 0.12
                h[y * W + x] += a * (q / edge if q < edge else 1.0)
    return h


def blur(W, H, h):
    out = [0.0] * (W * H)
    for y in range(H):
        for x in range(W):
            total, count = 0.0, 0
            for ny in range(max(0, y - 1), min(H, y + 2)):
                for nx in range(max(0, x - 1), min(W, x + 2)):
                    total += h[ny * W + nx]
                    count += 1
            out[y * W + x] = total / count
    return out


def drain(W, H, h, sea):
    """Let water find its way. Returns (filled, down, order).

    Priority-flood: starting from the sea, always continue from the lowest shore reached so far.
    ``filled`` is the ground with every hollow brimful, ``down`` the tile each one drains to, and
    ``order`` lists the land so that every tile comes after the one it drains to.
    """
    filled, down, order = list(h), [-1] * (W * H), []
    seen, heap = [False] * (W * H), []
    for t in range(W * H):
        if h[t] <= sea:
            seen[t] = True
            heap.append((h[t], t))
    heapq.heapify(heap)
    while heap:
        z, t = heapq.heappop(heap)
        x, y = t % W, t // W
        for sx, sy in SIDES:
            nx, ny = x + sx, y + sy
            if 0 <= nx < W and 0 <= ny < H and not seen[ny * W + nx]:
                n = ny * W + nx
                seen[n] = True
                down[n] = t
                filled[n] = z if h[n] < z else h[n]
                order.append(n)
                heapq.heappush(heap, (filled[n], n))
    return filled, down, order


def gather(W, H, rain, down, order):
    """Water passing through each tile: its own rain and everything from uphill."""
    flow = list(rain)
    for t in reversed(order):
        flow[down[t]] += flow[t]
    return flow


def erode(W, H, h, sea, rain):
    """One round of stream power: running water cuts down in proportion to slope and the root of flow."""
    filled, down, order = drain(W, H, h, sea)
    flow = gather(W, H, rain, down, order)
    out = list(h)
    for t in order:
        fall = filled[t] - filled[down[t]]
        cut = 0.10 * sqrt(flow[t]) * fall
        out[t] = h[t] - (cut if cut < 0.6 * fall else 0.6 * fall)
    return out


def rivers(W, H, h, sea, rain, level):
    """Mark lakes and rivers, give rivers a current, and keep every bed running downhill."""
    filled, down, order = drain(W, H, h, sea)
    flow = gather(W, H, rain, down, order)
    fresh = [False] * (W * H)
    flowx, flowy = [0.0] * (W * H), [0.0] * (W * H)
    enough = 9.0 + W * H / 1500.0
    most = 0.0
    for t in order:
        if h[t] > sea and flow[t] > most:
            most = flow[t]
    if 0.6 * most < enough:                 # a small island still gets its best stream
        enough = 0.6 * most
    for t in order:
        d = down[t]
        if filled[t] > h[t] + 0.012:        # under the brim of a hollow
            fresh[t] = True
        elif flow[t] >= enough and h[t] > sea:
            fresh[t] = True
            flowx[t] = float(d % W - t % W)
            flowy[t] = float(d // W - t // W)
    for t in order:                         # downstream first, so a bed never ends below its outlet
        if fresh[t] and level[t] < level[down[t]]:
            level[t] = level[down[t]]
    for t in reversed(order):               # then upstream first: water never runs uphill
        d = down[t]
        if fresh[t] and fresh[d] and level[d] > level[t]:
            level[d] = level[t]
    return fresh, flowx, flowy


def mainland(W, H, level, kind):
    """Dry tiles of the largest area that can be walked or swum end to end. Life starts here."""
    label = [False] * (W * H)
    best = []
    for s in range(W * H):
        if label[s] or kind[s] <= FRESH:
            continue
        label[s] = True
        stack, dry = [s], []
        while stack:
            t = stack.pop()
            if kind[t] > FRESH:
                dry.append(t)
            x, y = t % W, t // W
            for sx, sy in SIDES:
                nx, ny = x + sx, y + sy
                if passable(W, H, level, x, y, nx, ny) and not label[ny * W + nx]:
                    label[ny * W + nx] = True
                    stack.append(ny * W + nx)
        if len(dry) > len(best):
            best = dry
    return sorted(best)


def ground(level, warmth, rain, fresh, wet_beside, coast):
    """What grows where, after Whittaker: warmth and rain decide, bare rock and beaches aside."""
    if level == 0:
        return SEA
    if fresh:
        return FRESH
    if warmth < 13.5:
        return SNOW
    if level >= LEVELS - 2 or (level >= LEVELS - 4 and rain < 0.45):
        return ROCK
    if coast and level == 1:
        return SAND
    if wet_beside and rain > 0.62:
        return MARSH
    if rain < 0.26:
        return SAND
    return FOREST if rain > 0.58 else GRASS


def water_bodies(W, H, kind):
    """Split fresh water into reaches: connected tiles within the same 8x8 block. Returns (body, count)."""
    body, count = [-1] * (W * H), 0
    for s in range(W * H):
        if kind[s] != FRESH or body[s] >= 0:
            continue
        body[s] = count
        stack = [s]
        while stack:
            t = stack.pop()
            x, y = t % W, t // W
            for sx, sy in SIDES:
                nx, ny = x + sx, y + sy
                if 0 <= nx < W and 0 <= ny < H and nx // 8 == x // 8 and ny // 8 == y // 8:
                    n = ny * W + nx
                    if kind[n] == FRESH and body[n] < 0:
                        body[n] = count
                        stack.append(n)
        count += 1
    return body, count


def generate(W, H, shape, rng):
    """Everything about an island that never changes, as a dictionary."""
    shape = SHAPES.index(shape)
    h = heightfield(W, H, shape, rng)
    sea = sorted(h)[int(len(h) * SEA_SHARE[shape])]
    wind = randint(rng, 4)
    rain = rainfall(W, H, h, sea, wind)
    for _ in range(2):
        h = erode(W, H, h, sea, rain)
    top = max(h)
    level = []
    for v in h:
        if v <= sea:
            level.append(0)
            continue
        t = (v - sea) / (top - sea)
        level.append(min(LEVELS, 1 + int(t * (0.80 + 0.20 * t) * LEVELS)))
    fresh, flowx, flowy = rivers(W, H, h, sea, rain, level)
    warmth = [SEA_TEMPERATURE - LAPSE * k for k in level]
    kind = []
    for t in range(W * H):
        x, y = t % W, t // W
        beside = any(0 <= x + sx < W and 0 <= y + sy < H and fresh[(y + sy) * W + x + sx]
                     and level[(y + sy) * W + x + sx] == level[t] for sx, sy in SIDES)
        coast = any(level[ny * W + nx] == 0 for ny in range(max(0, y - 1), min(H, y + 2))
                    for nx in range(max(0, x - 1), min(W, x + 2)))
        kind.append(ground(level[t], warmth[t], rain[t], fresh[t], beside, coast))
    land = mainland(W, H, level, kind)
    fertile = [0] * (W * H)
    for t in land:
        fertile[t] = 1
    body, bodies = water_bodies(W, H, kind)
    return dict(level=level, kind=kind, flowx=flowx, flowy=flowy, land=land, fertile=fertile, rain=rain, warmth=warmth,
                wind=wind, body=body, bodies=bodies)
