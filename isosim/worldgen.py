"""Island generation. Same habits as ``rules.py``: exact arithmetic, one seed, ported to Rust.

cones + value noise -> island mask -> blur -> mesas -> sea level -> real terraces -> rivers -> types
"""
import numpy as np

from .rules import DX, DY, GRASS, SAND, SNOW, STONE, WATER, passable, rand01, randint

LEVELS = 9            # land terraces above the sea
MIN_SIZE = 12

MASK64 = (1 << 64) - 1


def seed_rng(seed):
    """Two LCG states from any 64-bit seed. SplitMix64 keeps neighbouring seeds unrelated."""
    out = []
    z = seed & MASK64
    for m in (2147483563, 2147483399):
        z = (z + 0x9E3779B97F4A7C15) & MASK64
        t = z
        t = ((t ^ (t >> 30)) * 0xBF58476D1CE4E5B9) & MASK64
        t = ((t ^ (t >> 27)) * 0x94D049BB133111EB) & MASK64
        t ^= t >> 31
        out.append(1 + t % (m - 1))
    return np.array(out, dtype=np.int64)


def smooth(t):
    return t * t * (3.0 - 2.0 * t)


def heightfield(W, H, rng):
    m = float(min(W, H))
    h = [0.0] * (W * H)

    # Peaks: stacked cones with rounded tips, kept off the coast.
    for _ in range(3 + randint(rng, 4)):
        cx = (0.22 + 0.56 * rand01(rng)) * W
        cy = (0.22 + 0.56 * rand01(rng)) * H
        r = (0.16 + 0.24 * rand01(rng)) * m
        a = 0.45 + 0.55 * rand01(rng)
        for y in range(H):
            for x in range(W):
                ex, ey = x + 0.5 - cx, y + 0.5 - cy
                q = 1.0 - (ex * ex + ey * ey) / (r * r)
                if q > 0.0:
                    h[y * W + x] += a * q * q

    # Two octaves of value noise break the circles up.
    for cell, amp in ((m / 4.0, 0.50), (m / 9.0, 0.22)):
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

    # Fall off to sea at the edge of the map.
    for y in range(H):
        v = (y + 0.5) / H * 2.0 - 1.0
        for x in range(W):
            u = (x + 0.5) / W * 2.0 - 1.0
            e = (1.0 - u * u * u * u) * (1.0 - v * v * v * v)
            h[y * W + x] = (h[y * W + x] + 0.35) * e
    h = blur(W, H, h)

    # Mesas go on after the blur so their walls stay sheer; one side is a ramp.
    for _ in range(1 + randint(rng, 3)):
        cx = (0.2 + 0.6 * rand01(rng)) * W
        cy = (0.2 + 0.6 * rand01(rng)) * H
        r = (0.10 + 0.09 * rand01(rng)) * m
        a = 0.22 + 0.16 * rand01(rng)
        way = 1 + randint(rng, 8)
        for y in range(H):
            for x in range(W):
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


def terrace(h):
    """Sea at the 36th percentile, then whole levels. Lowland is broad, peaks are steep."""
    ranked = sorted(h)
    sea, top = ranked[len(h) * 36 // 100], ranked[-1]
    level = []
    for v in h:
        if v <= sea:
            level.append(0)
            continue
        t = (v - sea) / (top - sea)
        t = t * (0.62 + 0.38 * t)
        level.append(min(LEVELS, 1 + int(t * LEVELS)))
    return level


def rivers(W, H, h, level, rng):
    """Follow the steepest way down from high springs to the sea."""
    flowx, flowy = [0.0] * (W * H), [0.0] * (W * H)
    river = [False] * (W * H)
    for _ in range(1 + randint(rng, 3)):
        src = -1
        for _try in range(60):
            t = randint(rng, W * H)
            if level[t] >= 4 and not river[t]:
                src = t
                break
        if src < 0:
            continue
        path, seen, t = [src], {src}, src
        while level[t] > 0 and not river[t]:
            x, y = t % W, t // W
            nxt = -1
            for sx, sy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
                nx, ny = x + sx, y + sy
                if 0 <= nx < W and 0 <= ny < H:
                    n = ny * W + nx
                    if n not in seen and (nxt < 0 or h[n] < h[nxt]):
                        nxt = n
            if nxt < 0:
                break
            path.append(nxt)
            seen.add(nxt)
            t = nxt
        if level[t] > 0 and not river[t]:
            continue                      # boxed in; no river rather than half of one
        bed = level[src]
        for a, b in zip(path, path[1:]):  # the last tile is sea or an older river
            bed = min(bed, level[a])
            level[a] = bed                # water never runs uphill
            river[a] = True
            flowx[a] = float(b % W - a % W)
            flowy[a] = float(b // W - a // W)
    return river, flowx, flowy


def mainland(W, H, level, ttype):
    """Dry tiles of the largest area that can be walked end to end. Life starts here."""
    label = [-1] * (W * H)
    best = []
    for s in range(W * H):
        if label[s] >= 0 or ttype[s] == WATER:
            continue
        label[s] = s
        stack, dry = [s], []
        while stack:
            t = stack.pop()
            if ttype[t] != WATER:
                dry.append(t)
            x, y = t % W, t // W
            for sx, sy in ((1, 0), (0, 1), (-1, 0), (0, -1)):
                nx, ny = x + sx, y + sy
                if passable(W, H, level, x, y, nx, ny) and label[ny * W + nx] < 0:
                    label[ny * W + nx] = s
                    stack.append(ny * W + nx)
        if len(dry) > len(best):
            best = dry
    return sorted(best)


def generate(W, H, seed):
    """Returns (level, ttype, flowx, flowy, land, rng). ``rng`` carries on into the simulation."""
    if W < MIN_SIZE or H < MIN_SIZE:
        raise ValueError(f"a world needs at least {MIN_SIZE}x{MIN_SIZE} tiles, got {W}x{H}")
    rng = seed_rng(seed)
    h = heightfield(W, H, rng)
    level = terrace(h)
    river, flowx, flowy = rivers(W, H, h, level, rng)
    ttype = []
    for t in range(W * H):
        k = level[t]
        ttype.append(WATER if k == 0 or river[t] else SAND if k == 1 else GRASS if k <= 5
                     else STONE if k <= 7 else SNOW)
    land = mainland(W, H, level, ttype)
    return (np.array(level, np.int64), np.array(ttype, np.int64), np.array(flowx), np.array(flowy),
            np.array(land, np.int64), rng)
