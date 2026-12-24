"""The rules of the world, written once, plainly.

This file is the *reference* implementation. The Rust engine in ``engine/`` is a
port of it, and ``tests/test_parity.py`` steps both side by side and requires
every number to be identical, bit for bit.

Three habits keep that possible, and they explain why the code looks the way it
does:

* only ``+ - * /`` and comparisons touch the state. Those are exact under
  IEEE-754 on every machine; ``sin`` or ``exp`` are not.
* randomness comes from a small integer generator (``rand01``) whose state
  belongs to one world, so worlds never influence each other and can be stepped
  in any order, on any number of threads.
* the functions take flat arrays and scalars, so the very same source also runs
  under Numba. ``isosim.bench`` uses that to compare engines on equal terms.

Coordinates: ``x`` runs right-down on screen, ``y`` left-down. A tile is
``y * W + x``. An agent's position is continuous; its tile is the floor of it.
"""

# --- terrain -----------------------------------------------------------------
WATER, SAND, GRASS, STONE, SNOW = 0, 1, 2, 3, 4
TERRAIN_NAMES = ("Water", "Sand", "Grass", "Stone", "Snow")

SPEED = (0.40, 0.80, 1.20, 0.70, 0.50)    # multiplier on BASE_SPEED
EFFORT = (1.60, 0.60, 0.30, 0.80, 1.00)   # multiplier on MOVE_COST
GROWTH = (0.0, 0.20, 1.0, 0.10, 0.02)     # how readily food grows here

MAX_STEP = 1          # an agent climbs or drops one level at a time; 2+ is a cliff

# --- bodies ------------------------------------------------------------------
BASE_SPEED = 0.25     # tiles per tick
BASAL_COST = 0.22     # energy per tick for being alive
MOVE_COST = 0.15      # energy per tick of walking, times EFFORT
CLIMB_COST = 0.80     # energy per level climbed
CURRENT = 0.10        # tiles per tick that a river pushes a swimmer
FOOD_ENERGY = 30.0
MAX_AGE = 1500        # ticks

# --- senses ------------------------------------------------------------------
SIGHT = 10            # tiles
WINDOW = 4            # the close-up is (2 * WINDOW + 1) squared
SIDE = 2 * WINDOW + 1
CELLS = SIDE * SIDE
NEAREST = 4           # how many visible foods are reported exactly
N_ACTIONS = 9
# Layout of an observation: height, slowness, nearest food, body, then the two close-ups that are
# almost all zeros. The engine stores those last two as bits, which nearly halves the arithmetic.
SEEN_HEIGHT, SEEN_SLOW = 0, CELLS
SEEN_NEAREST = 2 * CELLS
SEEN_BODY = SEEN_NEAREST + 4 * NEAREST
SEEN_FOOD = SEEN_BODY + 10 + N_ACTIONS                # 197 dense numbers before this
SEEN_AGENTS = SEEN_FOOD + CELLS
OBS_SIZE = SEEN_AGENTS + CELLS                        # 359

# --- actions: rest, then the eight compass steps -----------------------------
D = 0.7071067811865476
DX = (0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D)
DY = (0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D)
ACTION_NAMES = ("rest", "+x", "+x+y", "+y", "-x+y", "-x", "-x-y", "-y", "+x-y")
# (sign x + 1) * 3 + (sign y + 1) -> action
STEP_TO_ACTION = (6, 5, 4, 7, 0, 3, 8, 1, 2)

ALIVE, STARVED, OLD_AGE = 0, 1, 2


def rand01(rng):
    """L'Ecuyer's combined generator: two small LCGs, all inside 64-bit ints."""
    a = 40014 * int(rng[0]) % 2147483563
    b = 40692 * int(rng[1]) % 2147483399
    rng[0] = a
    rng[1] = b
    z = a - b
    if z < 1:
        z += 2147483562
    return z / 2147483563.0


def randint(rng, n):
    return int(rand01(rng) * n)


def capacity(age):
    """Energy an agent can hold: a Beta(2,5) bump over its life, scaled to 45-100."""
    x = age / MAX_AGE
    q = 1.0 - x
    return 45.0 + 55.0 * (x * q * q * q * q / 0.08192)


def passable(W, H, level, x0, y0, x1, y1):
    if x1 < 0 or y1 < 0 or x1 >= W or y1 >= H:
        return False
    d = int(level[y1 * W + x1]) - int(level[y0 * W + x0])
    return -MAX_STEP <= d <= MAX_STEP


def can_see(W, level, x0, y0, x1, y1):
    """Line of sight from one level above the agent to half a level above the food.

    Every tile the straight line crosses must stay below it. Heights are doubled and the line is
    multiplied through by n, which keeps the comparison in whole numbers.
    """
    dx, dy = x1 - x0, y1 - y0
    n = max(abs(dx), abs(dy))
    mine = int(level[y0 * W + x0])
    drop = 2 * (int(level[y1 * W + x1]) - mine) - 1
    for s in range(1, n):
        tx = x0 + (2 * dx * s + n) // (2 * n)
        ty = y0 + (2 * dy * s + n) // (2 * n)
        if 2 * n * (int(level[ty * W + tx]) - mine - 1) > drop * s:
            return False
    return True


def try_move(W, H, level, px, py, i, nx, ny):
    """Move agent i to (nx, ny) if the tile there can be entered. Returns levels climbed, or -1."""
    if nx < 0.0 or ny < 0.0 or nx >= W or ny >= H:
        return -1
    x0, y0, x1, y1 = int(px[i]), int(py[i]), int(nx), int(ny)
    if not passable(W, H, level, x0, y0, x1, y1):
        return -1
    px[i] = nx
    py[i] = ny
    d = int(level[y1 * W + x1]) - int(level[y0 * W + x0])
    return d if d > 0 else 0


def step(W, H, level, ttype, flowx, flowy, land, food_at, foodx, foody,
         px, py, energy, age, last_action, blocked, rng, tick, regrow, respawn,
         actions, gained, died):
    """Advance one world by one tick, in place.

    ``gained`` receives the energy each agent actually absorbed, ``died`` why it
    died this tick, if it did. With ``respawn`` a newborn takes the place of the
    dead; otherwise the agent stays down.
    """
    N = len(px)
    t0 = int(tick[0])
    for k in range(N):
        # Whoever acts first wins a contested bush, so the order rotates.
        i = (k + t0) % N
        gained[i] = 0.0
        died[i] = ALIVE
        if energy[i] <= 0.0:
            continue
        a = int(actions[i])
        kind = int(ttype[int(py[i]) * W + int(px[i])])
        cost = BASAL_COST
        blocked[i] = 0
        if a > 0:
            v = BASE_SPEED * SPEED[kind]
            nx = px[i] + DX[a] * v
            ny = py[i] + DY[a] * v
            up = try_move(W, H, level, px, py, i, nx, ny)
            if up < 0 and DX[a] != 0.0 and DY[a] != 0.0:   # slide along the obstacle
                up = try_move(W, H, level, px, py, i, nx, py[i])
                if up < 0:
                    up = try_move(W, H, level, px, py, i, px[i], ny)
            if up < 0:
                blocked[i] = 1
            else:
                cost += MOVE_COST * EFFORT[kind] + CLIMB_COST * up
        here = int(py[i]) * W + int(px[i])
        if ttype[here] == WATER and (flowx[here] != 0.0 or flowy[here] != 0.0):
            try_move(W, H, level, px, py, i,
                     px[i] + flowx[here] * CURRENT, py[i] + flowy[here] * CURRENT)
            here = int(py[i]) * W + int(px[i])
        last_action[i] = a
        age[i] += 1
        e = energy[i] - cost
        cap = capacity(int(age[i]))
        if e > cap:
            e = cap
        if e > 0.0 and food_at[here] >= 0:
            f = int(food_at[here])
            food_at[here] = -1
            foodx[f] = -1
            youth = 1.0 - age[i] / MAX_AGE
            if youth < 0.5:
                youth = 0.5
            fed = e + FOOD_ENERGY * youth
            if fed > cap:
                fed = cap
            gained[i] = fed - e
            e = fed
        if e <= 0.0:
            e = 0.0
            died[i] = STARVED
        elif age[i] >= MAX_AGE:
            e = 0.0
            died[i] = OLD_AGE
        energy[i] = e
        if died[i] != ALIVE and respawn:
            spawn(W, land, px, py, energy, age, last_action, blocked, rng, i)
    grow(W, ttype, land, food_at, foodx, foody, rng, regrow)
    tick[0] = t0 + 1


def spawn(W, land, px, py, energy, age, last_action, blocked, rng, i):
    t = int(land[randint(rng, len(land))])
    px[i] = t % W + 0.5
    py[i] = t // W + 0.5
    age[i] = 0
    energy[i] = capacity(0)
    last_action[i] = 0
    blocked[i] = 0


def grow(W, ttype, land, food_at, foodx, foody, rng, amount):
    """Sprout ``amount`` foods on average, where terrain allows and a slot is free."""
    n = int(amount)
    if rand01(rng) < amount - n:
        n += 1
    slot = 0
    for _ in range(n):
        while slot < len(foodx) and foodx[slot] >= 0:
            slot += 1
        if slot == len(foodx):
            return
        for _try in range(6):
            t = int(land[randint(rng, len(land))])
            u = rand01(rng)
            if food_at[t] < 0 and u < GROWTH[int(ttype[t])]:
                food_at[t] = slot
                foodx[slot] = t % W
                foody[slot] = t // W
                break


def observe(W, H, level, ttype, flowx, flowy, foodx, foody,
            px, py, energy, age, last_action, blocked, i, out):
    """What agent i perceives. This is everything the network is given.

    Four 9x9 close-ups centred on the agent (relative height, slowness, visible
    food, other agents), the four nearest visible foods, and its own body.
    """
    x0, y0 = int(px[i]), int(py[i])
    here = y0 * W + x0
    mine = int(level[here])
    c = 0
    for dy in range(-WINDOW, WINDOW + 1):
        for dx in range(-WINDOW, WINDOW + 1):
            x, y = x0 + dx, y0 + dy
            if x < 0 or y < 0 or x >= W or y >= H:
                out[SEEN_HEIGHT + c] = 1.0
                out[SEEN_SLOW + c] = 1.0
            else:
                t = y * W + x
                h = (int(level[t]) - mine) / 4.0
                out[SEEN_HEIGHT + c] = -1.0 if h < -1.0 else 1.0 if h > 1.0 else h
                out[SEEN_SLOW + c] = 1.0 - SPEED[int(ttype[t])] / 1.2
            out[SEEN_FOOD + c] = 0.0
            out[SEEN_AGENTS + c] = 0.0
            c += 1

    base = SEEN_NEAREST
    for j in range(4 * NEAREST):
        out[base + j] = 0.0
    best = [1e9] * NEAREST
    who = [-1] * NEAREST
    for f in range(len(foodx)):
        fx, fy = int(foodx[f]), int(foody[f])
        if fx < 0:
            continue
        ex, ey = fx + 0.5 - px[i], fy + 0.5 - py[i]
        d2 = ex * ex + ey * ey
        if d2 > SIGHT * SIGHT or not can_see(W, level, x0, y0, fx, fy):
            continue
        wx, wy = fx - x0 + WINDOW, fy - y0 + WINDOW
        if 0 <= wx < SIDE and 0 <= wy < SIDE:
            out[SEEN_FOOD + wy * SIDE + wx] = 1.0
        if d2 < best[NEAREST - 1]:
            j = NEAREST - 1
            while j > 0 and d2 < best[j - 1]:
                best[j] = best[j - 1]
                who[j] = who[j - 1]
                j -= 1
            best[j] = d2
            who[j] = f
    for j in range(NEAREST):
        if who[j] >= 0:
            fx, fy = int(foodx[who[j]]), int(foody[who[j]])
            out[base + 4 * j] = (fx + 0.5 - px[i]) / SIGHT
            out[base + 4 * j + 1] = (fy + 0.5 - py[i]) / SIGHT
            out[base + 4 * j + 2] = (int(level[fy * W + fx]) - mine) / 4.0
            out[base + 4 * j + 3] = 1.0

    for j in range(len(px)):
        if j != i and energy[j] > 0.0:
            wx, wy = int(px[j]) - x0 + WINDOW, int(py[j]) - y0 + WINDOW
            if 0 <= wx < SIDE and 0 <= wy < SIDE:
                out[SEEN_AGENTS + wy * SIDE + wx] = 1.0

    b = SEEN_BODY
    cap = capacity(int(age[i]))
    out[b] = energy[i] / 100.0
    out[b + 1] = cap / 100.0
    out[b + 2] = energy[i] / cap
    out[b + 3] = age[i] / MAX_AGE
    out[b + 4] = px[i] - x0 - 0.5
    out[b + 5] = py[i] - y0 - 0.5
    out[b + 6] = 1.0 if ttype[here] == WATER else 0.0
    out[b + 7] = flowx[here]
    out[b + 8] = flowy[here]
    out[b + 9] = float(blocked[i])
    for j in range(N_ACTIONS):
        out[b + 10 + j] = 1.0 if j == last_action[i] else 0.0
