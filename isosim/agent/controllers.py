"""Hand-written minds: the rivals of the learned one, and the yardstick for what there is to learn.

reflex     walks at the nearest food in sight and eats whatever it stands on, drinks when it meets water
planner    a deliberately strong opponent: prices routes with Dijkstra, weighs needs, flees, hunts, keeps
           company, seeks partners. ``told`` lists the hidden facts it is given. Told everything and told
           nothing, compared, give the room to learn on an island.
naturalist the same planner told nothing, but keeping simple counts of what happened to it. Between the
           two: how much a plain rule for learning can recover in one life.
wander     acts at random and marks the floor

All of them see less than a god and more than a network: exact positions instead of nearness by direction.
"""
import heapq

from ..rng import rand01, randint
from ..settings import (ADULT, BASAL_COST, BASE_SPEED, BIPEDALISM, BOAR, BOND, CALL, CALLS, CHASER, DRINK_UP, EAT, EFFORT, FRESH, GIVE,
                        GRASS, GRAZER, GUT, HACNS1, HEALER, HIT, LOOKS, MEAT, N_ACTIONS, NATURES, NURSING, PLANT_ENERGY, REACH,
                        REST, SAND, SEA, SIGHT, SPEED, STALKER, STEP_TO_ACTION, STEP_X, STEP_Y, TAKE, UPHILL,
                        WALK_COST, WATER_FULL)
from ..world.nature import is_wet
from ..world.sunlight import brightness
from ..world.terrain import passable
from .hands import can_drink, within_reach
from .movement import ground_at
from .senses import sees_animal, sees_point, sight

LEARNED, REFLEX, PLANNER, WANDER, NATURALIST = range(5)
NAMES = ("Learned", "Reflex", "Planner", "Random", "Naturalist")
KNOWS_PLANTS, KNOWS_PLACES, KNOWS_DANGER, KNOWS_OTHERS, KNOWS_BODY, KNOWS_CALLS = (1 << k for k in range(6))
EVERYTHING = 63

SPAN = 2 * SIGHT + 1
CALL_DANGER, CALL_FOOD = 0, 1               # what planners that were told agree their calls mean


def sign(v):
    return 1 if v > 0 else -1 if v < 0 else 0


def toward(sx, sy):
    return STEP_TO_ACTION[(sx + 1) * 3 + sy + 1]


def aim(s, i, x, y):
    """The compass step that heads for a point."""
    ex, ey = x - s.px[i], y - s.py[i]
    return toward(0 if -0.25 < ex < 0.25 else sign(ex), 0 if -0.25 < ey < 0.25 else sign(ey))


def decide(s, i, kind, told):
    if kind == REFLEX:
        return reflex(s, i)
    if kind == PLANNER:
        return planner(s, i, told, False)
    if kind == NATURALIST:
        return planner(s, i, 0, True)
    return randint(s.mind, N_ACTIONS)


def reflex(s, i):
    t = int(s.py[i]) * s.W + int(s.px[i])
    if s.water[i] < 0.9 * WATER_FULL and can_drink(s, t):
        return DRINK_UP
    if s.gut[i] < 0.5 * GUT * s.mass[i] and within_reach(s, i, t)[0]:
        return EAT
    if s.blocked[i]:
        return 1 + randint(s.mind, 8)
    best, goal = 1e18, None
    reach = sight(s, s.tick)
    thirsty = s.water[i] < 0.4 * WATER_FULL
    for y, x, t in window(s, i):
        if is_wet(s, t) if thirsty else s.plant_at[t] >= 0:
            d2 = sees_point(s, i, x + 0.5, y + 0.5, reach)
            if 0.0 <= d2 < best:
                best, goal = d2, (x + 0.5, y + 0.5)
    return aim(s, i, *goal) if goal else wander_on(s, i)


def window(s, i):
    """Row, column and tile of everything that could be in sight."""
    x0, y0 = int(s.px[i]), int(s.py[i])
    for y in range(max(0, y0 - SIGHT), min(s.H, y0 + SIGHT + 1)):
        for x in range(max(0, x0 - SIGHT), min(s.W, x0 + SIGHT + 1)):
            yield y, x, y * s.W + x


def wander_on(s, i):
    """Explore: keep a heading until something is in the way."""
    x, y = int(s.px[i]), int(s.py[i])
    a = s.heading[i]
    if a == 0 or s.blocked[i] or rand01(s.mind) < 0.02 or not dry_ahead(s, x, y, a):
        for _ in range(8):
            a = 1 + randint(s.mind, 8)
            if dry_ahead(s, x, y, a):
                break
        s.heading[i] = a
    return a


def dry_ahead(s, x0, y0, a):
    x, y = x0 + STEP_X[a], y0 + STEP_Y[a]
    return passable(s.W, s.H, s.level, x0, y0, x, y) and s.kind[y * s.W + x] > FRESH


def planner(s, i, told, learns):
    tick = s.tick
    x0, y0 = int(s.px[i]), int(s.py[i])
    here = y0 * s.W + x0
    reach = sight(s, tick)
    if learns:
        take_note(s, i, here)
    full = (s.energy[i] + s.broth[i]) / s.cap[i]
    water = s.water[i] / WATER_FULL
    calls = told & KNOWS_CALLS and s.parts & CALLS

    # Danger first.
    threat, close = nearest_threat(s, i, told, learns, reach)
    if threat >= 0 and close < 36.0:
        if close < REACH * REACH and s.company[i] > 0.5:
            return HIT
        if calls and close > 9.0 and (tick + i) % 4 == 0:
            return CALL + CALL_DANGER
        return away_from(s, i, s.ax[threat], s.ay[threat], x0, y0)
    if calls:
        heard = nearest_voice(s, i, CALL_DANGER + 1)
        if heard >= 0:
            return away_from(s, i, s.px[heard], s.py[heard], x0, y0)

    # Then water.
    if water < 0.9 and can_drink(s, here):
        return DRINK_UP
    if water < 0.45:
        return to_water(s, i, told, learns, here, reach)

    # Then food, for oneself or for one's child.
    where, look, _, _ = within_reach(s, i, here)
    room = s.gut[i] < 0.8 * GUT * s.mass[i]
    if where and room and full < 1.0:
        if promise(s, i, look, told, learns) > 0.25 and not (s.last_action[i] == EAT and s.bitter[i] > 0.0 and not told & KNOWS_PLANTS
                                                             and not learns):
            return EAT
    child = hungry_child(s, i, told)
    if child >= 0 and full > 0.5:
        if s.held[i] > 0.0:
            return GIVE
        if where in (1, 2) and promise(s, i, look, told, learns) > 0.25:
            return TAKE
    if s.mate[i] >= 0:
        j = s.mate[i]
        return aim(s, i, s.px[j], s.py[j])
    if full > 0.75 or not room or (brightness(tick) == 0.0 and full > 0.35):
        return REST
    goals = {}
    for y, x, t in window(s, i):
        f = s.plant_at[t]
        if f < 0 and s.pile_look[t] < 0:
            continue
        if t == here or sees_point(s, i, x + 0.5, y + 0.5, reach) < 0.0:
            continue
        look, b = (s.look[f], s.biomass[f]) if f >= 0 else (s.pile_look[t], s.pile[t])
        v = promise(s, i, look, told, learns)
        if v > 0.25 and b > 0.1:
            goals[(y - y0 + SIGHT) * SPAN + x - x0 + SIGHT] = v * PLANT_ENERGY * (b if b < 1.0 else 1.0)
    if goals:
        c = best_route(s, i, x0, y0, goals, told)
        if c >= 0:
            if calls and len(goals) > 6 and (tick + i) % 40 == 0:
                return CALL + CALL_FOOD
            return aim(s, i, x0 + c % SPAN - SIGHT + 0.5, y0 + c // SPAN - SIGHT + 0.5)
    prey = nearest_prey(s, i, told, learns, reach)
    if prey >= 0:
        ex, ey = s.ax[prey] - s.px[i], s.ay[prey] - s.py[i]
        return HIT if ex * ex + ey * ey < REACH * REACH else aim(s, i, s.ax[prey], s.ay[prey])
    if s.blocked[i]:
        return 1 + randint(s.mind, 8)
    if calls:
        heard = nearest_voice(s, i, CALL_FOOD + 1)
        if heard >= 0:
            return aim(s, i, s.px[heard], s.py[heard])
    if full < 0.5:
        if told & KNOWS_PLACES:
            f = nearest_meal(s, i, told)
            if f >= 0:
                return aim(s, i, s.plantx[f] + 0.5, s.planty[f] + 0.5)
        return wander_on(s, i)
    return REST


def promise(s, i, look, told, learns):
    """What a food is expected to be worth, where 1 is a staple. Untold, everything looks the same."""
    if look == MEAT:
        return 1.6
    if learns:
        return s.belief[i][look]
    if not told & KNOWS_PLANTS:
        return 0.7
    n = s.nature[look]
    if n == HEALER:
        return 2.0 if s.poison[i] > 0.4 or s.sick[i] > 40 or s.hurt[i] > 0.4 else 0.0
    return NATURES[n][0] - 1.5 * NATURES[n][1]


def take_note(s, i, here):
    """The naturalist's whole mind: a value for each look, moved towards how it felt; where it last drank;
    which look of animal has been around when it was hurt."""
    if s.age[i] != s.noted[i] + 1:              # a new life starts with nothing but hope
        s.belief[i] = [0.7] * LOOKS
        s.fear[i] = [0.0] * 4
        s.drank_at[i] = s.ate[i] = -1
    s.noted[i] = s.age[i]
    pain = s.hurt[i] - s.felt[i]
    if s.last_action[i] == EAT and s.sweet[i] > 0.0:
        k = s.ate[i]
        if 0 <= k < LOOKS:
            felt = s.sweet[i] - 1.5 * s.bitter[i]
            s.belief[i][k] += 0.05 * (felt - s.belief[i][k]) if s.belief[i][k] > 0.0 else 0.0
    if s.poison[i] > 0.05 and 0 <= s.ate[i] < LOOKS:
        s.belief[i][s.ate[i]] = -1.0            # one bad meal is enough, as it is for a rat
    look = within_reach(s, i, here)[1]
    if look >= 0:
        s.ate[i] = look
    if s.last_action[i] == DRINK_UP and can_drink(s, here):
        s.drank_at[i] = here
    if pain > 0.1:
        for a in range(len(s.ax)):
            if s.afood[a] > 0.0 and sees_point(s, i, s.ax[a], s.ay[a], 2.0) >= 0.0:
                s.fear[i][s.animal_look[s.akind[a]]] = 1.0


def nearest_threat(s, i, told, learns, reach):
    """(animal, squared distance) of the closest one worth fleeing, or (-1, 0). Untold, that is any at all."""
    best, found = 1e18, -1
    for a in range(len(s.ax)):
        if s.afood[a] <= 0.0:
            continue
        kind = s.akind[a]
        if learns:
            bad = s.fear[i][s.animal_look[kind]] > 0.0
        else:
            bad = kind <= CHASER or (kind == BOAR and s.amode[a] == 1) if told & KNOWS_DANGER else True
        if bad:
            d2 = sees_animal(s, i, a, reach)
            if d2 < 0.0 and kind == STALKER and told & KNOWS_DANGER:        # knows its cry and its tracks
                d2 = sees_point(s, i, s.ax[a], s.ay[a], 5.0)
            if 0.0 <= d2 < best:
                best, found = d2, a
    return (found, best) if found >= 0 else (-1, 0.0)


def nearest_prey(s, i, told, learns, reach):
    if not (told & KNOWS_DANGER or learns) or s.age[i] < ADULT:
        return -1
    best, found = 16.0, -1
    for a in range(len(s.ax)):
        if s.afood[a] > 0.0 and s.akind[a] == GRAZER and s.amode[a] == 2:
            d2 = sees_animal(s, i, a, reach)
            if 0.0 <= d2 < best:
                best, found = d2, a
    return found


def nearest_voice(s, i, sound):
    best, found = 100.0, -1
    for j in range(len(s.px)):
        if j != i and s.voice[j] == sound and s.energy[j] > 0.0:
            ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
            d2 = ex * ex + ey * ey
            if 4.0 < d2 < best:
                best, found = d2, j
    return found


def away_from(s, i, x, y, x0, y0):
    """The open step that gains the most distance."""
    best, act = -1e18, REST
    for a in range(1, 9):
        if passable(s.W, s.H, s.level, x0, y0, x0 + STEP_X[a], y0 + STEP_Y[a]):
            t = (y0 + STEP_Y[a]) * s.W + x0 + STEP_X[a]
            ex, ey = s.px[i] + STEP_X[a] - x, s.py[i] + STEP_Y[a] - y
            v = ex * ex + ey * ey - (6.0 if s.kind[t] == SEA or is_wet(s, t) else 0.0)
            if v > best:
                best, act = v, a
    return act


def to_water(s, i, told, learns, here, reach):
    """A step towards water: the nearest that lasts if told, else what is in sight, else where one last drank."""
    if s.blocked[i]:
        return 1 + randint(s.mind, 8)
    best, goal = 1e18, -1
    for y, x, t in window(s, i):
        if is_wet(s, t):
            d2 = sees_point(s, i, x + 0.5, y + 0.5, reach)
            if 0.0 <= d2 < best:
                best, goal = d2, t
    if goal < 0 and told & KNOWS_PLACES:
        goal = s.oasis[here]
    if goal < 0 and learns:
        goal = s.drank_at[i]
        if goal == here:
            goal = s.drank_at[i] = -1
    return aim(s, i, goal % s.W + 0.5, goal // s.W + 0.5) if goal >= 0 else wander_on(s, i)


def hungry_child(s, i, told):
    """A young child of one's own within reach that could use food, or, if told who can be trusted, a caring neighbour."""
    for j in range(len(s.px)):
        if j != i and s.energy[j] > 0.0 and s.energy[j] < 0.5 * s.cap[j]:
            ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
            if ex * ex + ey * ey < REACH * REACH:
                if s.mother[j] == s.uid[i] and s.age[j] < 2 * NURSING:
                    return j
                if told & KNOWS_OTHERS and s.genes[j][BOND] > 0.5 and s.genes[i][BOND] > 0.5:
                    return j
    return -1


def nearest_meal(s, i, told):
    """Told where things grow: the nearest worthwhile plant anywhere."""
    best, found = 1e18, -1
    for f in range(len(s.plantx)):
        if s.plantx[f] >= 0 and s.biomass[f] > 0.3 and promise(s, i, s.look[f], told, False) > 0.25:
            ex, ey = s.plantx[f] + 0.5 - s.px[i], s.planty[f] + 0.5 - s.py[i]
            d2 = ex * ex + ey * ey
            if d2 < best:
                best, found = d2, f
    return found


def best_route(s, i, x0, y0, goals, told):
    """First cell on the way to the food with the best balance of meal and journey, or -1."""
    start = SIGHT * SPAN + SIGHT
    dist, prev = [1e18] * (SPAN * SPAN), [-1] * (SPAN * SPAN)
    dist[start] = 0.0
    heap = [(0.0, start)]
    best, target, left = -1e18, -1, len(goals)
    legs, climbs = (s.genes[i][BIPEDALISM], s.genes[i][HACNS1]) if told & KNOWS_BODY else (0.5, 0.5)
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
        t = y * s.W + x
        kind = ground_at(s, t)
        speed = BASE_SPEED * SPEED[kind] * (0.75 + 0.5 * legs if kind == GRASS or kind == SAND else 1.25 - 0.5 * legs)
        still, flat = 1.5 * BASAL_COST / speed, WALK_COST * EFFORT[kind]
        for a in range(1, 9):
            nx, ny = cx + STEP_X[a], cy + STEP_Y[a]
            if nx < 0 or ny < 0 or nx >= SPAN or ny >= SPAN:
                continue
            if not passable(s.W, s.H, s.level, x, y, x + STEP_X[a], y + STEP_Y[a]):
                continue
            up = s.level[t + STEP_Y[a] * s.W + STEP_X[a]] - s.level[t]
            far = 1.4142135623730951 if STEP_X[a] != 0 and STEP_Y[a] != 0 else 1.0
            nd = d + far * (still + flat * (1.0 + (UPHILL - 1.0) * (1.3 - 0.6 * climbs) if up > 0 else 1.0))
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
