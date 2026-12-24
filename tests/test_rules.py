"""What the world promises, checked on whichever engine is installed."""
import numpy as np
import pytest

from isosim import engine, heuristics, rules, worldgen
from isosim.rules import (BASAL_COST, CLIMB_COST, EFFORT, FOOD_ENERGY, GRASS, MAX_AGE, MOVE_COST, SAND, SPEED, STARVED,
                          WATER, can_see, capacity)

ENGINES = [engine.PythonWorld] + ([engine.RustWorld] if engine.rust else [])
REST = np.zeros(1, np.uint8)


def flat(W=12, H=12, kind=GRASS):
    """A hand-made, level world with one agent in the middle and no food."""
    w = engine.PythonWorld(W, H, seed=0, agents=1, food=4, regrow=0.0)
    w.level[:], w.ttype[:], w.flowx[:], w.flowy[:] = 1, kind, 0.0, 0.0
    w.land = np.arange(W * H)
    w._food_at[:], w.foodx[:] = -1, -1
    w.px[0], w.py[0] = 6.5, 6.5
    return w


def put_food(w, x, y, slot=0):
    w.foodx[slot], w.foody[slot] = x, y
    w._food_at[y * w.w + x] = slot


# --- islands ---------------------------------------------------------------------
@pytest.mark.parametrize("size", [(12, 12), (32, 32), (17, 60), (60, 17), (100, 100)])
def test_islands_are_sound(size):
    W, H = size
    for seed in range(8):
        level, kind, fx, fy, land, _ = worldgen.generate(W, H, seed)
        assert len(land) > 0.1 * W * H, "hardly any land to live on"
        assert (kind[land] != WATER).all()
        assert ((level == 0) <= (kind == WATER)).all(), "dry seabed"
        assert level.max() <= worldgen.LEVELS
        # Rivers run downhill or level, one tile at a time, and end in water.
        for t in np.flatnonzero((fx != 0) | (fy != 0)):
            to = t + int(fx[t]) + W * int(fy[t])
            assert abs(fx[t]) + abs(fy[t]) == 1
            assert level[to] <= level[t] and kind[to] == WATER


def test_mainland_is_one_piece():
    for seed in range(20):
        w = engine.World(seed=seed)
        reach, stack = {int(w.land[0])}, [int(w.land[0])]
        while stack:
            t = stack.pop()
            for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                x, y = t % w.w, t // w.w
                if rules.passable(w.w, w.h, w.level, x, y, x + sx, y + sy):
                    n = t + sx + sy * w.w
                    if n not in reach:
                        reach.add(n)
                        stack.append(n)
        assert set(w.land.tolist()) <= reach


def test_terraces_are_real():
    level = worldgen.generate(32, 32, 3)[0]
    assert level.dtype.kind == "i" and len(np.unique(level)) >= 6


def test_too_small_is_refused():
    for World in ENGINES:
        with pytest.raises(ValueError, match="12x12"):
            World(8, 40)


@pytest.mark.parametrize("World", ENGINES)
def test_bad_arguments_are_refused(World):
    with pytest.raises(ValueError):
        World(agents=0)
    with pytest.raises(ValueError):
        World(regrow=float("nan"))
    w = World(agents=2)
    for bad in ([0], [0, 9], [0, 0, 0]):
        with pytest.raises(ValueError):
            w.step(np.array(bad, np.uint8))


# --- bodies ------------------------------------------------------------------------
def test_capacity_rises_then_falls_and_stays_finite():
    ages = [capacity(a) for a in range(MAX_AGE + 1)]
    peak = int(np.argmax(ages))
    assert abs(peak / MAX_AGE - 0.2) < 0.01, "a Beta(2,5) density peaks at a fifth of the span"
    assert ages[0] == 45.0 and max(ages) == pytest.approx(100.0) and ages[-1] == 45.0


@pytest.mark.parametrize("World", ENGINES)
def test_newborns_fit_their_bodies(World):
    w = World(seed=2)
    assert (w.energy == capacity(0)).all()


def test_resting_costs_exactly_the_basal_rate():
    w = flat()
    w.step(REST)
    assert w.energy[0] == 45.0 - BASAL_COST
    assert (w.px[0], w.py[0]) == (6.5, 6.5)


def test_walking_costs_more_and_covers_the_right_distance():
    for kind in (GRASS, SAND):
        w = flat(kind=kind)
        w.step([1])
        assert w.px[0] == 6.5 + rules.BASE_SPEED * SPEED[kind] and w.py[0] == 6.5
        assert w.energy[0] == 45.0 - (BASAL_COST + MOVE_COST * EFFORT[kind])


def test_diagonals_are_not_faster():
    a, b = flat(), flat()
    a.step([1])
    b.step([2])
    assert np.hypot(b.px[0] - 6.5, b.py[0] - 6.5) == pytest.approx(a.px[0] - 6.5)


def test_climbing_costs_and_cliffs_stop():
    w = flat()
    w.level[6 * 12 + 7] = 2
    w.px[0] = 6.95
    w.step([1])
    assert w.px[0] > 7 and w.energy[0] == 45.0 - (BASAL_COST + (MOVE_COST * EFFORT[GRASS] + CLIMB_COST * 1))
    w = flat()
    w.level[6 * 12 + 7] = 3
    w.px[0] = 6.95
    w.step([1])
    assert w.px[0] == 6.95 and w.blocked[0] == 1


def test_sliding_along_a_wall():
    w = flat()
    w.level[:, ] = 1
    w.level[[y * 12 + 7 for y in range(12)]] = 5
    w.px[0] = 6.95
    w.step([2])                      # down and right, into the wall
    assert w.px[0] == 6.95 and w.py[0] > 6.5 and not w.blocked[0]


def test_nobody_leaves_the_map():
    for World in ENGINES:
        for a in range(1, 9):
            w = World(12, 12, seed=a, agents=4, regrow=1.0)
            for _ in range(300):
                w.step(np.full(4, a, np.uint8))
                assert (w.px >= 0).all() and (w.py >= 0).all() and (w.px < 12).all() and (w.py < 12).all()


def test_rivers_carry_swimmers():
    w = flat(kind=WATER)
    w.flowx[:] = 1.0
    w.step(REST)
    assert w.px[0] == 6.5 + rules.CURRENT


def test_eating():
    w = flat()
    put_food(w, 6, 6)
    w.energy[0] = 5.0
    w.step(REST)
    assert w.gained[0] == pytest.approx(FOOD_ENERGY * (1 - 1 / MAX_AGE))
    assert w.foodx[0] == -1 and w._food_at.max() == -1


def test_a_full_body_wastes_food():
    w = flat()
    put_food(w, 6, 6)
    w.step(REST)
    assert 0 < w.gained[0] < 1 and w.energy[0] == capacity(1)


def test_starving_and_old_age():
    for World in ENGINES:
        w = World(seed=1, agents=3, regrow=0.0, food=0, respawn=False)
        for t in range(400):
            w.step(np.zeros(3, np.uint8))
            if w.died.any():
                break
        assert (w.died == STARVED).all() and t == int(np.ceil(45 / BASAL_COST)) - 1
        w.step(np.zeros(3, np.uint8))
        assert (w.died == 0).all() and (w.energy == 0).all(), "the dead stay dead when nobody respawns"
    w = flat()
    w.age[0], w.energy[0] = MAX_AGE - 1, 40.0
    w.step(REST)
    assert w.died[0] == rules.OLD_AGE and w.age[0] == 0, "replaced by a newborn"


def test_contested_food_goes_round():
    """Two hungry agents on one tile: over many ticks neither index is favoured."""
    wins = [0, 0]
    for t in range(40):
        w = engine.PythonWorld(12, 12, seed=0, agents=2, food=2, regrow=0.0)
        w.ttype[:], w.level[:] = GRASS, 1
        w._food_at[:], w.foodx[:] = -1, -1
        w.px[:], w.py[:], w._tick[0] = 6.5, 6.5, t
        put_food(w, 6, 6)
        w.step(np.zeros(2, np.uint8))
        wins[int(np.argmax(w.gained))] += 1
    assert wins == [20, 20]


@pytest.mark.parametrize("World", ENGINES)
def test_food_grows_on_reachable_land_up_to_its_slots(World):
    w = World(seed=4, agents=1, food=30, regrow=2.0)
    land = set(w.land.tolist())
    for _ in range(200):
        w.step(REST)
        here = [(int(y) * w.w + int(x)) for x, y in zip(w.foodx, w.foody) if x >= 0]
        assert set(here) <= land and len(here) == len(set(here)), "food off the mainland, or two on a tile"
    assert len(here) >= 28


@pytest.mark.parametrize("World", ENGINES)
def test_same_seed_same_world_and_other_seed_other_world(World):
    a, b, c = World(seed=9), World(seed=9), World(seed=10)
    dice = np.random.default_rng(0)
    for _ in range(100):
        acts = dice.integers(0, 9, 12).astype(np.uint8)
        a.step(acts)
        b.step(acts)
    assert np.array_equal(a.px, b.px) and np.array_equal(a.rng, b.rng)
    assert not np.array_equal(a.level, c.level)


# --- senses ---------------------------------------------------------------------------
def test_walls_block_sight():
    level = np.ones(144, int)
    assert can_see(12, level, 2, 5, 8, 5)
    level[5 * 12 + 5] = 3
    assert not can_see(12, level, 2, 5, 8, 5)
    level[5 * 12 + 2] = 5
    assert can_see(12, level, 2, 5, 8, 5), "from a hill one looks over the wall"


def test_observation_reports_what_is_there():
    w = flat()
    put_food(w, 8, 5)
    o = w.observe()[0]
    assert o.shape == (rules.OBS_SIZE,)
    grid = o[rules.SEEN_FOOD:rules.SEEN_FOOD + rules.CELLS].reshape(rules.SIDE, rules.SIDE)
    assert grid.sum() == 1 and grid[rules.WINDOW - 1, rules.WINDOW + 2] == 1
    n = rules.SEEN_NEAREST
    assert o[n:n + 4].tolist() == pytest.approx([0.2, -0.1, 0.0, 1.0]) and not o[n + 4:n + 16].any()


def test_observation_hides_what_is_behind_a_wall():
    w = flat()
    put_food(w, 10, 6)
    w.level[[y * 12 + 8 for y in range(12)]] = 6
    o = w.observe()[0]
    assert not o[rules.SEEN_FOOD:rules.SEEN_FOOD + rules.CELLS].any() and o[rules.SEEN_NEAREST + 3] == 0


def test_observation_stays_in_range():
    for World in ENGINES:
        w = World(seed=6)
        dice = np.random.default_rng(1)
        for _ in range(300):
            w.step(dice.integers(0, 9, 12).astype(np.uint8))
            o = w.observe()
            assert np.isfinite(o).all() and np.abs(o).max() <= 2.5


# --- heuristics --------------------------------------------------------------------------
def test_greedy_walks_straight_at_food():
    w = flat()
    put_food(w, 9, 3)
    assert w.heuristic(0, heuristics.GREEDY) == 8          # +x, -y


def test_planner_goes_round_a_wall_that_stops_greedy():
    def world():
        w = flat()
        w.level[[y * 12 + 8 for y in range(3, 12)]] = 3      # low enough to see over from level 2
        w.level[[y * 12 + x for y in range(12) for x in range(8)]] = 1
        w.level[6 * 12 + 6] = 1
        put_food(w, 10, 6)
        w.energy[0] = 30.0
        return w
    # Sight is blocked from the ground, so lift the eyes: stand on a mound both can see from.
    for kind, arrives in ((heuristics.GREEDY, False), (heuristics.PLANNER, True)):
        w = world()
        w.level[[y * 12 + x for y in range(12) for x in range(12) if x != 8]] = 4
        w.level[[y * 12 + 8 for y in range(3, 12)]] = 2      # a trench two levels deep
        w.level[[y * 12 + 8 for y in range(0, 3)]] = 4
        for _ in range(60):
            w.energy[0] = 30.0
            w.step([w.heuristic(0, kind)])
            if w.gained[0] > 0:
                break
        if arrives:
            assert w.gained[0] > 0
        else:
            assert w.gained[0] == 0


def test_planner_rests_when_fed():
    w = flat()
    put_food(w, 8, 6)
    assert w.heuristic(0, heuristics.PLANNER) == 0
    w.energy[0] = 20.0
    assert w.heuristic(0, heuristics.PLANNER) == 1
