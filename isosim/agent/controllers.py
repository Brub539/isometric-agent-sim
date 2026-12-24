"""Hand-written minds: the rivals of the learned one, and the yardstick for what there is to learn.

reflex     walks at the nearest food in sight and eats whatever it stands on, drinks when it meets water
planner    a deliberately strong opponent: prices routes with Dijkstra, weighs needs, flees, hunts, keeps
           company, seeks partners. ``told`` lists the hidden facts it is given. Told everything and told
           nothing, compared, give the room to learn on an island.
naturalist the same planner told nothing, but keeping simple counts of what happened to it. Between the
           two: how much a plain rule for learning can recover in one life. Told what calls mean, it
           also teaches its neighbours which plants are good and which are bad.
wander     acts at random and marks the floor

All of them see less than a god and more than a network: exact positions instead of nearness by direction.
"""
import heapq

from ..rng import rand01, randint
from ..settings import (DETOX, ADULT, BASAL_COST, BASE_SPEED, BIPEDALISM, BOAR, BOND, CALL, CALLS, CHASER, DIET, DRINK_UP, EAT, EFFORT, FRESH, GIVE,
                        GRASS, GRAZER, GUT, HACNS1, HANDS, HEALER, HIT, LOOKS, MEAT, MOBBING, N_ACTIONS, NATURES, NURSING, PLANT_ENERGY, REACH,
                        REST, SAND, SEA, SIGHT, SPEED, STALKER, STEP_TO_ACTION, STEP_X, STEP_Y, TAKE, UPHILL, VOICE,
                        WALK_COST, WATER_FULL)
from ..world.animals import friends_around
from ..world.nature import is_wet
from ..world.sunlight import brightness
from ..world.terrain import passable
from .genome import digests
from .hands import can_drink, leaves, within_reach
from .movement import ground_at
from .social import apart2
from .senses import sees_animal, sees_point, sight

LEARNED, REFLEX, PLANNER, WANDER, NATURALIST = range(5)
NAMES = ("Learned", "Reflex", "Planner", "Random", "Naturalist")
KNOWS_PLANTS, KNOWS_PLACES, KNOWS_DANGER, KNOWS_OTHERS, KNOWS_BODY, KNOWS_CALLS = (1 << k for k in range(6))
EVERYTHING = 63

SPAN = 2 * SIGHT + 1
CALL_DANGER, CALL_FOOD, CALL_BAD = 0, 1, 2      # what those told about calls agree they mean


def sign(v):
    return 1 if v > 0 else -1 if v < 0 else 0


def toward(sx, sy):
    return STEP_TO_ACTION[(sx + 1) * 3 + sy + 1]


def aim(s, i, x, y):
    """The compass step that heads for a point."""
    ex, ey = x - s.px[i], y - s.py[i]
    return toward(0 if -0.25 < ex < 0.25 else sign(ex), 0 if -0.25 < ey < 0.25 else sign(ey))


def head_for(s, i, x, y):
    """Like aim, but after running into something go round it for a while."""
    if s.blocked[i] and s.detour[i] == 0:
        s.detour[i] = 16
    if s.detour[i] > 0:
        s.detour[i] -= 1
        return wander_on(s, i)
    return aim(s, i, x, y)


def decide(s, i, kind, told):
    if kind == REFLEX:
        return reflex(s, i)
    if kind == PLANNER:
        return planner(s, i, told, False)
    if kind == NATURALIST:
        return planner(s, i, told & KNOWS_CALLS, True)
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
    calls = told & KNOWS_CALLS and s.parts & CALLS
    if learns:
        news = take_note(s, i, here, reach, calls)
        if news >= 0 and calls:
            return CALL + news
    full = (s.energy[i] + s.broth[i]) / s.cap[i]
    water = s.water[i] / WATER_FULL

    # Danger first.
    threat, close = nearest_threat(s, i, told, learns, reach)
    if threat >= 0 and close < (4.0 if full < 0.3 else 36.0 if told & KNOWS_DANGER else 12.0):
        if close < REACH * REACH and s.company[i] > 0.5:
            return HIT
        if calls:                               # hunters leave groups alone, so call one together
            if friends_around(s, i) >= MOBBING:
                return REST
            if (tick + i) % 4 == 0:
                return CALL + CALL_DANGER
        return away_from(s, i, s.ax[threat], s.ay[threat], x0, y0)
    if calls and full > 0.4:
        heard = nearest_voice(s, i, CALL_DANGER + 1)
        if heard >= 0:
            return aim(s, i, s.px[heard], s.py[heard])

    # Keep food away from thieves, if told who they are.
    if told & KNOWS_OTHERS and s.held[i] > 0.0:
        j = nearest_person(s, i, 9.0, thief)
        if j >= 0:
            return EAT if s.gut[i] < 0.8 * GUT * s.mass[i] and full < 1.0 else away_from(s, i, s.px[j], s.py[j], x0, y0)

    # Then water.
    if water < 0.9 and can_drink(s, here):
        return DRINK_UP
    if water < 0.45:
        return to_water(s, i, told, learns, here, reach)

    # Then food, for oneself or for one's child.
    where, look, _, _ = within_reach(s, i, here)
    room = s.gut[i] < 0.8 * GUT * s.mass[i]
    good = where and promise(s, i, look, told, learns) > 0.25
    spat = s.last_action[i] == EAT and s.bitter[i] > 0.0 and not told & KNOWS_PLANTS and not learns
    if good and not spat:
        if room and full < (0.6 if where == 3 else 1.0):
            if calls and not learns and (tick + i) % 12 == 0 and where == 1:
                return CALL + CALL_FOOD
            return EAT
        if where < 3 and s.held[i] < 0.5 * HANDS * s.mass[i] and (s.held[i] == 0.0 or s.held_look[i] == look):
            return TAKE                         # something for the night
    if full < 0.7 and thief(s, i):
        j = nearest_person(s, i, REACH * REACH, laden)
        if j >= 0:
            return HIT
    child = hungry_child(s, i, told)
    if child >= 0 and full > 0.5:
        if s.held[i] > 0.0:
            return GIVE
    if s.mate[i] >= 0:
        j = s.mate[i]
        return head_for(s, i, s.px[j], s.py[j])
    if full > 0.75 or not room or (brightness(tick) == 0.0 and full > 0.6):
        return REST
    goals = {}
    for y, x, t in window(s, i):
        f = s.plant_at[t]
        if f < 0 and s.pile_look[t] < 0:
            continue
        if t == here or sees_point(s, i, x + 0.5, y + 0.5, reach) < 0.0:
            continue
        look, b = (s.look[f], leaves(s, f)) if f >= 0 else (s.pile_look[t], s.pile[t])
        v = promise(s, i, look, told, learns)
        if v > 0.25 and b > 0.1:
            goals[(y - y0 + SIGHT) * SPAN + x - x0 + SIGHT] = v * PLANT_ENERGY * (b if b < 1.0 else 1.0)
    old = s.goal[i]                             # stick with a goal, or two equal ones hold one for ever
    if old >= 0:
        gx, gy = old % s.W - x0 + SIGHT, old // s.W - y0 + SIGHT
        f = s.plant_at[old]
        s.goal[i] = -1
        if old != here and f >= 0 and leaves(s, f) > 0.1 and 0 <= gx < SPAN and 0 <= gy < SPAN and promise(s, i, s.look[f], told, learns) > 0.25:
            goals[gy * SPAN + gx] = 2.0 * PLANT_ENERGY
    if goals:
        c, target = best_route(s, i, x0, y0, goals, told)
        if c >= 0:
            s.goal[i] = (y0 + target // SPAN - SIGHT) * s.W + x0 + target % SPAN - SIGHT
            return aim(s, i, x0 + c % SPAN - SIGHT + 0.5, y0 + c // SPAN - SIGHT + 0.5)
    prey = nearest_prey(s, i, told, learns, reach)
    if prey >= 0:
        ex, ey = s.ax[prey] - s.px[i], s.ay[prey] - s.py[i]
        return HIT if ex * ex + ey * ey < REACH * REACH else aim(s, i, s.ax[prey], s.ay[prey])
    if told & KNOWS_OTHERS and full < 0.4:      # there may be somebody who shares
        j = nearest_person(s, i, 64.0, sharer)
        if j >= 0 and apart2(s, i, j) > 1.0:
            return head_for(s, i, s.px[j], s.py[j])
    if calls and full < 0.6:
        heard = nearest_voice(s, i, CALL_FOOD + 1)
        if heard >= 0:
            return head_for(s, i, s.px[heard], s.py[heard])
    if full < 0.5:
        if told & KNOWS_PLACES:
            f = nearest_meal(s, i, told)
            if f >= 0:
                return head_for(s, i, s.plantx[f] + 0.5, s.planty[f] + 0.5)
        return wander_on(s, i)
    return REST


def thief(s, i):
    """Some take what others carry. Nobody can tell by looking."""
    return s.genes[i][BOND] < 0.3


def laden(s, i):
    return s.held[i] > 0.0


def sharer(s, i):
    return s.genes[i][BOND] > 0.6 and s.held[i] > 0.0


def nearest_person(s, i, reach2, kind):
    best, found = reach2, -1
    for j in range(len(s.px)):
        if j != i and s.energy[j] > 0.0 and kind(s, j) and apart2(s, i, j) < best:
            best, found = apart2(s, i, j), j
    return found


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
    # Someone who knows its own stomach knows how much poison it can take.
    d = s.genes[i][DIET] if told & KNOWS_BODY else 0.5
    return NATURES[n][0] * digests(d, n) - 0.8 * NATURES[n][1] * (1.0 - DETOX * d)


def take_note(s, i, here, reach, calls):
    """The naturalist's whole mind: a value for each look, moved towards how it felt; where it last drank;
    which look of animal has been around when it was hurt. Returns the call that would pass news on, or -1."""
    if s.age[i] != s.noted[i] + 1:              # a new life starts with nothing but hope
        s.belief[i] = [0.7] * LOOKS
        s.fear[i] = [0.0] * 4
        s.drank_at[i] = s.ate[i] = -1
        s.ill[i] = 0.0
    s.noted[i] = s.age[i]
    pain = s.hurt[i] - s.felt[i]
    if s.last_action[i] == EAT and s.sweet[i] > 0.0:
        k = s.ate[i]
        if 0 <= k < LOOKS:
            felt = s.sweet[i] - 1.5 * s.bitter[i]
            s.belief[i][k] += 0.05 * (felt - s.belief[i][k]) if s.belief[i][k] > 0.0 else 0.0
    news = -1
    worse = s.poison[i] > s.ill[i]              # only a rise in poison can be blamed on the last meal
    s.ill[i] = s.poison[i]
    if worse and 0 <= s.ate[i] < LOOKS and s.belief[i][s.ate[i]] > 0.0:
        s.belief[i][s.ate[i]] = -1.0            # one bad meal is enough, as it is for a rat
        news = CALL_BAD
    if calls:
        for j in range(len(s.px)):              # somebody calls out: look at what they are standing on
            if j != i and s.energy[j] > 0.0 and s.voice[j] > CALL_FOOD:
                f = s.plant_at[int(s.py[j]) * s.W + int(s.px[j])]
                if f >= 0 and sees_point(s, i, s.px[j], s.py[j], reach) >= 0.0:
                    k = s.look[f]
                    if s.voice[j] == CALL_BAD + 1:
                        s.belief[i][k] = -1.0
                    elif s.belief[i][k] > 0.0 and s.belief[i][k] < 1.0:
                        s.belief[i][k] = 1.0
    look = within_reach(s, i, here)[1]
    if look >= 0:
        s.ate[i] = look
        if look < LOOKS and news < 0 and s.last_action[i] == EAT and s.belief[i][look] > 0.75 and (s.tick + i) % 12 == 0:
            news = CALL_FOOD
    if s.last_action[i] == DRINK_UP and can_drink(s, here):
        s.drank_at[i] = here
    if pain > 0.1:
        for a in range(len(s.ax)):
            if s.afood[a] > 0.0 and sees_point(s, i, s.ax[a], s.ay[a], 2.0) >= 0.0:
                s.fear[i][s.animal_look[s.akind[a]]] = 1.0
    return news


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
            # Told of habits: a hunter that sleeps is harmless, and a boar is until it is angry.
            bad = (kind <= CHASER and s.amode[a] != 2) or (kind == BOAR and s.amode[a] == 1) if told & KNOWS_DANGER else True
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
    best, found = 49.0 if sound == CALL_DANGER + 1 else VOICE * VOICE, -1
    for j in range(len(s.px)):
        if j != i and s.voice[j] == sound and s.energy[j] > 0.0:
            ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
            d2 = ex * ex + ey * ey
            if 1.0 < d2 < best:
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
    """A step towards water: the way to the nearest that lasts if told, else what is in sight, else where one last drank."""
    if told & KNOWS_PLACES and s.oasis[here] >= 0:
        return aim(s, i, s.oasis[here] % s.W + 0.5, s.oasis[here] // s.W + 0.5)
    best, goal = 1e18, -1
    for y, x, t in window(s, i):
        if is_wet(s, t):
            d2 = sees_point(s, i, x + 0.5, y + 0.5, reach)
            if 0.0 <= d2 < best:
                best, goal = d2, t
    if goal < 0 and learns:
        goal = s.drank_at[i]
        if goal == here:
            goal = s.drank_at[i] = -1
    return head_for(s, i, goal % s.W + 0.5, goal // s.W + 0.5) if goal >= 0 else wander_on(s, i)


def hungry_child(s, i, told):
    """A young child of one's own within reach that could use food, or, for those who share, any hungry neighbour
    that is not known to be a thief."""
    for j in range(len(s.px)):
        if j != i and s.energy[j] > 0.0 and s.energy[j] < 0.5 * s.cap[j]:
            ex, ey = s.px[j] - s.px[i], s.py[j] - s.py[i]
            if ex * ex + ey * ey < REACH * REACH:
                if s.mother[j] == s.uid[i] and s.age[j] < 2 * NURSING:
                    return j
                if s.genes[i][BOND] > 0.6 and not (told & KNOWS_OTHERS and thief(s, j)):
                    return j
    return -1


def nearest_meal(s, i, told):
    """Told where things grow: the nearest worthwhile plant anywhere."""
    best, found = 1e18, -1
    for f in range(len(s.plantx)):
        if s.plantx[f] >= 0 and leaves(s, f) > 0.2 and promise(s, i, s.look[f], told, False) > 0.25:
            ex, ey = s.plantx[f] + 0.5 - s.px[i], s.planty[f] + 0.5 - s.py[i]
            d2 = ex * ex + ey * ey
            if d2 < best:
                best, found = d2, f
    return found


def best_route(s, i, x0, y0, goals, told):
    """The food with the best balance of meal and journey: (first cell on the way, its own cell), or (-1, -1)."""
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
        speed = BASE_SPEED * SPEED[kind] * (0.65 + 0.7 * legs if kind == GRASS or kind == SAND else 1.35 - 0.7 * legs)
        still, flat = 1.5 * BASAL_COST / speed, WALK_COST * EFFORT[kind]
        for a in (1, 3, 5, 7):                  # no short cuts across corners: a body catches on them
            nx, ny = cx + STEP_X[a], cy + STEP_Y[a]
            if nx < 0 or ny < 0 or nx >= SPAN or ny >= SPAN:
                continue
            if not passable(s.W, s.H, s.level, x, y, x + STEP_X[a], y + STEP_Y[a]):
                continue
            up = s.level[t + STEP_Y[a] * s.W + STEP_X[a]] - s.level[t]
            nd = d + still + flat * (1.0 + (UPHILL - 1.0) * (1.9 - 1.6 * climbs) if up > 0 else 1.0)
            n = ny * SPAN + nx
            if nd < dist[n]:
                dist[n] = nd
                prev[n] = c
                heapq.heappush(heap, (nd, n))
    step = target
    while step >= 0 and prev[step] != start and step != start:
        step = prev[step]
    return step, target
