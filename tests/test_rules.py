"""What the rules promise, checked on the Python reference. test_parity.py carries it over to Rust."""
from math import exp, hypot

import numpy as np
import pytest

from isosim import settings as S
from isosim.agent import body, craft, hands, movement, senses, social
from isosim.agent.controllers import EVERYTHING, PLANNER, WANDER
from isosim.evolution import reproduction, selection
from isosim.settings import SHAPES, Settings
from isosim.simulation import PythonWorld, act, die, step
from isosim.world import food, nature, soil, sunlight, terrain


def world(seed=3, founders=8, **changes):
    changes = {"width": 24, "height": 24, "slots": 16, "food": 160, "animals": 12, **changes}
    return PythonWorld(seed, Settings(**changes), (0,) * founders).state


def tile(s, i):
    return int(s.py[i]) * s.W + int(s.px[i])


def put(s, i, t):
    s.px[i], s.py[i] = t % s.W + 0.5, t // s.W + 0.5


def meadow(s):
    """Turn the middle of the island into level grass, bare of plants, and return its centre."""
    x0, y0 = s.W // 2, s.H // 2
    for y in range(y0 - 5, y0 + 6):
        for x in range(x0 - 5, x0 + 6):
            t = y * s.W + x
            if s.plant_at[t] >= 0:
                food.uproot(s, s.plant_at[t], t)
            s.level[t], s.kind[t], s.fertile[t], s.body[t], s.pile_look[t], s.flowx[t], s.flowy[t] = 2, S.GRASS, True, -1, -1, 0.0, 0.0
    return y0 * s.W + x0


# --- the land ---------------------------------------------------------------------------------------

@pytest.mark.parametrize("shape", SHAPES)
@pytest.mark.parametrize("size", [(16, 16), (20, 47), (64, 24)])
def test_land(shape, size):
    """Any size works, water runs downhill, and people start on ground they can walk away from."""
    for seed in range(3):
        s = world(seed, width=size[0], height=size[1], shape=shape)
        level, kind = np.array(s.level).reshape(s.H, s.W), np.array(s.kind).reshape(s.H, s.W)
        assert (level[kind == S.SEA] == 0).all() and (level[kind != S.SEA] > 0).all()
        assert 0 < len(s.land) < s.W * s.H
        assert all(s.kind[t] not in (S.SEA, S.FRESH) for t in s.land)
        assert any(s.kind[t] == S.FRESH and s.lasting[s.body[t]] for t in range(s.W * s.H)), "some water must last"
        for t in np.flatnonzero(np.hypot(s.flowx, s.flowy)):
            x, y = t % s.W + int(np.sign(round(s.flowx[t], 6))), t // s.W + int(np.sign(round(s.flowy[t], 6)))
            assert s.level[y * s.W + x] <= s.level[t], "a river ran uphill"


def test_plants_stand_where_plants_can():
    s = world(food=300)
    for _ in range(300):
        step(s, 5.0, [0] * 16)
    tiles = [(s.planty[f] * s.W + s.plantx[f], f) for f in range(300) if s.plantx[f] >= 0]
    assert len(tiles) > 40 and len({t for t, _ in tiles}) == len(tiles), "two plants on one tile"
    for t, f in tiles:
        assert s.fertile[t] and s.kind[t] not in (S.SEA, S.FRESH) and s.plant_at[t] == f and 0 < s.biomass[f] <= 1
    assert s.count == [sum(s.look[f] == k for _, f in tiles) for k in range(S.LOOKS)]


def test_islands_deal_different_facts():
    dealt = [world(seed) for seed in range(12)]
    for fact in ("nature", "treat", "animal_look", "animal_cry"):
        assert len({tuple(getattr(s, fact)) for s in dealt}) > 6
        assert all(sorted(getattr(s, fact)) == sorted(getattr(dealt[0], fact)) for s in dealt), "the same cards, dealt anew"
    plain = [world(seed, without=("shuffled_plants", "shuffled_animals")) for seed in range(4)]
    assert len({tuple(s.nature + s.animal_look) for s in plain}) == 1


def test_day_night_and_shade():
    noon = int(S.DAY * S.DAYLIGHT / 2)
    assert sunlight.brightness(noon) == pytest.approx(1.0) and sunlight.brightness(S.DAY - 1) == 0
    assert np.mean([sunlight.brightness(t) for t in range(S.DAY)]) == pytest.approx(sunlight.MEAN_LIGHT, abs=0.002)
    s = world()
    shade = [sum(not sunlight.sunlit(s, t, tick) for t in s.land) for tick in (5, 40, noon)]
    assert shade[0] > shade[1] > shade[2], "shadows shorten towards noon"


def test_fire_burns_plants_feeds_soil_and_ends():
    s = world(food=400)
    t = next(t for t in s.land if s.kind[t] in (S.GRASS, S.FOREST) and s.plant_at[t] >= 0)
    for u in range(s.W * s.H):
        s.moist[u], s.rich[u] = 0.0, 0.2
    s.burning[t], s.fires, plants = S.FIRE_LASTS, 1, sum(s.count)
    for tick in range(600):
        s.tick = tick
        soil.spread_fire(s, tick)
        food.tend(s, tick)
        if not s.fires:
            break
    assert s.fires == 0 and sum(s.scorched[u] > 0 for u in range(s.W * s.H)) > 3
    assert sum(s.count) < plants and max(s.rich) > 0.2


# --- bodies -------------------------------------------------------------------------------------------

def test_reserves_never_overflow_and_the_dead_are_dead():
    """The first version never reached its own cap, and let energy grow without end."""
    w = PythonWorld(5, Settings(width=24, height=24, slots=24, food=250, animals=12), (0,) * 14)
    for _ in range(700):
        w.step([w.decide(i, PLANNER, EVERYTHING) if w.state.energy[i] > 0 else 0 for i in range(24)])
        s = w.state
        for i in range(24):
            assert 0 <= s.energy[i] <= s.cap[i] + 1e-9 and 0 <= s.water[i] <= S.WATER_FULL and 0 <= s.hurt[i] < 1.0 or s.energy[i] == 0
            if s.energy[i] > 0:
                assert s.gut[i] <= S.GUT * s.mass[i] + 1e-9 and s.age[i] < S.MAX_AGE
                assert s.level[tile(s, i)] >= 0


def test_kleiber():
    """Resting cost goes with mass to the power 3/4, and is 73 W for 60 kg."""
    s = world()
    rates = []
    for m in (0.5, 1.0, 1.4):
        s.mass[0], s.genes[0] = m, [0.0] * S.N_GENES
        rates.append(body.basal(s, 0))
    assert rates[0] / rates[1] == pytest.approx(0.5**0.75) and rates[2] / rates[1] == pytest.approx(1.4**0.75)
    assert rates[1] * 100_000 / (24 * 3600 / S.DAY) == pytest.approx(73, abs=1)


def test_gompertz():
    """With nothing else to die of, death comes as often as the formula says, and more often with age."""
    s = world()
    for age, calls in ((3000, 60_000), (4200, 30_000), (4900, 30_000)):
        dead = 0
        for _ in range(calls):
            s.age[0], s.frailty[0] = age, S.GOMPERTZ_START * exp(0.086 / S.LIFE_YEAR * age)
            s.energy[0], s.water[0], s.hurt[0], s.core[0] = 50.0, 100.0, 0.0, 37.0
            dead += body.live(s, 0, tile(s, 0), 100, 1.0) == S.OLD
        expected = calls * S.GOMPERTZ_START * exp(0.086 / S.LIFE_YEAR * age)
        assert abs(dead - expected) < 4 * expected**0.5, (age, dead, expected)
    s.frailty[0], s.age[0] = 0.001, 1000
    body.live(s, 0, tile(s, 0), 100, 1.0)
    assert s.frailty[0] == 0.001 * S.GOMPERTZ_GROWTH, "and every tick adds to it"


def alone(s, i=0, **state):
    """Leave forager i on level ground, by itself, in good shape."""
    for j in range(len(s.px)):
        if j != i:
            s.energy[j] = 0.0
    for a in range(len(s.ax)):
        s.afood[a] = 0.0
    put(s, i, meadow(s))
    s.genes[i] = [0.5] * S.N_GENES
    s.age[i] = 1500
    body.resize(s, i)
    s.energy[i], s.water[i], s.core[i] = 0.9 * s.cap[i], S.WATER_FULL, 37.0
    for name, value in state.items():
        getattr(s, name)[i] = value
    return tile(s, i)


def test_every_need_can_kill():
    """Hunger, thirst, cold, poison and illness end a life, each under its own name."""
    for state, why in (({"energy": 0.2}, S.STARVED), ({"water": 0.0, "hurt": 0.995}, S.THIRST), ({"core": 30.0, "hurt": 0.995}, S.EXPOSURE),
                       ({"poison": 3.0, "hurt": 0.995}, S.POISONED), ({"sick": 100, "hurt": 0.9995}, S.ILLNESS)):
        s = world(without=("ageing",))
        alone(s, **state)
        for tick in range(3):
            act(s, 0, 0, tick, 0.0)
            if s.died[0]:
                break
        assert s.died[0] == why, S.DEATH_NAMES[why]


def test_cold_costs_energy_and_company_saves_it():
    def burned(coat, company, shelter):
        s = world()
        t = alone(s)
        s.genes[0][S.COAT], s.company[0], s.shelter[t] = coat, company, shelter
        s.warmth[t] = 5.0
        return body.keep_warm(s, 0, t, 0, 0.0, 1.0)
    bare = burned(0.0, 0.0, 0.0)
    assert bare > burned(0.5, 0.0, 0.0) > burned(1.0, 0.0, 0.0) and bare > burned(0.0, 1.0, 0.0) and bare > burned(0.0, 0.0, 1.0) >= 0


# --- walking and looking --------------------------------------------------------------------------------

def test_every_direction_is_equally_fast():
    """In the first version diagonals were faster and the two axes were swapped."""
    for a in range(1, 9):
        s = world(without=("slopes",))
        t = alone(s)
        x, y = s.px[0], s.py[0]
        reach = movement.stride(s, 0, s.kind[t])
        cost = movement.walk(s, 0, t, a)
        assert hypot(s.px[0] - x, s.py[0] - y) == pytest.approx(reach, rel=0.02)
        assert np.sign(round(s.px[0] - x, 6)) == S.STEP_X[a] and np.sign(round(s.py[0] - y, 6)) == S.STEP_Y[a] and cost > 0


def test_cliffs_and_edges_stop_everyone():
    s = world(width=32, height=32)
    for x in range(-1, 33):
        for y in range(-1, 33):
            for sx, sy in terrain.SIDES:
                if 0 <= x < 32 and 0 <= y < 32:
                    inside = 0 <= x + sx < 32 and 0 <= y + sy < 32
                    gentle = inside and abs(s.level[(y + sy) * 32 + x + sx] - s.level[y * 32 + x]) <= S.MAX_STEP
                    assert terrain.passable(32, 32, s.level, x, y, x + sx, y + sy) == gentle
    s.px[0], s.py[0] = 0.01, 0.01
    assert not movement.try_move(s, 0, -0.01, 0.01)


def test_nobody_sees_through_a_hill():
    s = world(without=("sun",))
    t = alone(s)
    x, y = t % s.W, t // s.W
    for f in range(len(s.plantx)):
        if s.plantx[f] >= 0:
            food.uproot(s, f, s.planty[f] * s.W + s.plantx[f])
    s.plantx[0], s.planty[0], s.biomass[0], s.look[0], s.plant_at[t + 4] = x + 4, y, 1.0, 2, 0

    def seen():
        return any(place[2] > 0 for place in senses.sense(s, 0)[0])
    assert seen()
    for v in range(s.H):
        s.level[v * s.W + x + 2] = 9
    assert not seen()


# --- hands and mouth ---------------------------------------------------------------------------------------

def meal(s, nature_, amount=0.6):
    """Put a full plant of this nature under forager 0."""
    t = tile(s, 0)
    s.plant_at[t], s.plantx[0], s.planty[0], s.biomass[0], s.look[0] = 0, t % s.W, t // s.W, amount + S.ROOTS, s.nature.index(nature_)
    return t


def test_eating():
    """What leaves the plant enters the gut, no faster than Holling's curve allows, and turns into energy later."""
    s = world()
    alone(s, energy=10.0)
    t, before = meal(s, S.STAPLE), s.biomass[0]
    hands.eat(s, 0, t)
    bite = before - s.biomass[0]
    assert s.gut[0] == pytest.approx(bite) == pytest.approx(0.4 * 0.6 / (1 + 0.4 * 10 * 0.6)) and s.energy[0] == 10.0
    for _ in range(200):
        hands.eat(s, 0, t)
    assert s.biomass[0] >= S.ROOTS - 1e-9, "the roots stay"
    full = s.broth[0]
    before = s.energy[0]
    body.live(s, 0, t, 0, 0.5)
    assert 0 < s.gained[0] < full and s.energy[0] > before


def test_poison_healer_and_sweet():
    after = {}
    for kind in (S.SWEET, S.POISON, S.SLY, S.HEALER):
        s = world()
        alone(s, hurt=0.3)
        t = meal(s, kind)
        for _ in range(4):
            hands.eat(s, 0, t)
        after[kind] = (s.sweet[0], s.bitter[0], s.poison[0], s.hurt[0])
    assert after[S.SWEET][2] == 0 and after[S.POISON][1] > 0.5 and after[S.SLY][1] == 0
    assert after[S.POISON][2] > after[S.SLY][2] > 0, "both poison, only one tastes of it"
    assert after[S.HEALER][3] < 0.3 == after[S.SWEET][3]


def test_food_is_never_made_by_handling_it():
    """Taking, dropping, giving, and being robbed move food about without adding any."""
    s = world()
    t = alone(s)
    s.energy[1], s.age[1] = 50.0, 1500
    body.resize(s, 1)
    put(s, 1, t)
    meal(s, S.STAPLE)
    total = lambda: s.biomass[0] + sum(s.held) + sum(s.pile) + sum(s.gut)
    before = total()
    for _ in range(3):
        hands.take(s, 0, t)
    assert s.held[0] > 0.3 and total() == pytest.approx(before)
    hands.give(s, 0)
    assert s.gut[1] > 0 and s.helped[1] == s.uid[0] and total() == pytest.approx(before)
    hands.hit(s, 1, 0)
    assert s.held[0] == 0 and s.pile[t] > 0 and s.harmed[0] == s.uid[1] and s.hurt[0] > 0 and s.hurt[1] > 0, "and the striker is struck back"
    assert total() == pytest.approx(before)


def test_treating_food():
    """One of three treatments improves a food; the others waste it."""
    s = world()
    t = alone(s)
    look = s.treat.index(1)                     # answers to cracking
    s.held[0], s.held_look[0] = 0.5, look
    for _ in range(30):
        craft.treat(s, 0, t, S.CRACK)
    assert s.held_quality[0] == 1.0 and s.held[0] == 0.5
    s.held_look[0], s.held_quality[0] = s.treat.index(3), 0.0
    craft.treat(s, 0, t, S.CRACK)
    assert s.held_quality[0] == 0.0 and s.held[0] < 0.5
    gut = {}
    for q in (0.0, 1.0):
        s.gut[0] = s.broth[0] = s.poison[0] = 0.0
        hands.swallow(s, 0, s.nature.index(S.POISON), 0.2, q)
        gut[q] = (s.broth[0], s.poison[0])
    assert gut[1.0][0] > gut[0.0][0] and gut[1.0][1] < gut[0.0][1]


def test_water_only_where_there_is_water():
    s = world(7)
    for t in s.land[:200]:
        x, y = t % s.W, t // s.W
        close = any(0 <= x + a < s.W and 0 <= y + b < s.H and nature.is_wet(s, (y + b) * s.W + x + a) for a, b in [(0, 0), *terrain.SIDES])
        assert hands.can_drink(s, t) == close
        put(s, 0, t)
        s.water[0] = 50.0
        hands.drink(s, 0, t)
        assert (s.water[0] > 50.0) == close


# --- families --------------------------------------------------------------------------------------------------

def couple(**changes):
    s = world(**changes)
    t = alone(s)
    for i in (0, 1):
        put(s, i, t)
        s.genes[i], s.female[i], s.age[i], s.rest[i] = [0.3 + 0.2 * i] * S.N_GENES, 1 - i, 1500, 0
        body.resize(s, i)
        s.energy[i] = 0.9 * s.cap[i]
    reproduction.court(s)
    return s


def test_a_child_has_two_living_parents_who_pay():
    s = couple()
    before = s.energy[1]
    reproduction.conceive(s)
    assert s.pregnant[0] == S.PREGNANCY and s.energy[1] == before - S.FATHER_COST
    s.pregnant[0] = 1
    reproduction.deliver(s)
    c = s.born.index(1)
    assert (s.mother[c], s.father[c], s.age[c], s.line[c]) == (s.uid[0], s.uid[1], 0, s.line[0]) and s.children[:2] == [1, 1]
    assert all(0 <= g <= 1 for g in s.genes[c]) and sum(g in (0.3, 0.5) for g in s.genes[c]) >= 4, "genes come from the parents, some changed"
    s.age[c] = 1500
    s.energy[c] = 50.0
    assert not reproduction.suited(s, c, 0) and not reproduction.suited(s, c, 1), "never with a parent"
    before = s.energy[0]
    body.live(s, 0, tile(s, 0), 0, 0.5)
    s2 = couple()
    s2.pregnant[0] = 20
    e = s2.energy[0]
    body.live(s2, 0, tile(s2, 0), 0, 0.5)
    assert e - s2.energy[0] > before - s.energy[0], "carrying costs energy every tick"


@pytest.mark.parametrize("change", [{"energy": 5.0}, {"age": 300}, {"rest": 9}, {"female": 0}])
def test_who_cannot_have_children(change):
    s = couple()
    for name, value in change.items():
        getattr(s, name)[0] = value
    reproduction.court(s)
    reproduction.conceive(s)
    assert not any(s.pregnant)


def test_selection_favours_long_and_full_lives():
    s = world(founders=8)
    for i in range(8):
        s.age[i], s.eaten[i] = 100 * (i + 1), 50.0 * i
    mean = {how.__name__: np.mean([how(s, list(range(8))) for _ in range(3000)]) for how in (selection.tournament, selection.roulette, selection.rank, selection.chance)}
    assert min(mean["tournament"], mean["roulette"], mean["rank"]) > 4.2 and mean["chance"] == pytest.approx(3.5, abs=0.2)


def test_relatives_look_alike():
    s = couple()
    s.genes[2] = [0.32] * S.N_GENES
    s.genes[3] = [0.95] * S.N_GENES
    assert social.likeness(s, 0, 2) > social.likeness(s, 0, 1) > social.likeness(s, 0, 3)


def test_illness_spreads_and_leaves_immunity():
    s = world(founders=8)
    t = alone(s)
    for i in range(8):
        s.energy[i], s.mass[i] = 60.0, 1.0
        put(s, i, t)
    s.sick[0] = S.SICK_FOR
    for _ in range(60):
        social.contagion(s)
    assert sum(v > 0 for v in s.sick) > 4
    s.sick[0] = 1
    body.live(s, 0, t, 0, 0.5)
    assert s.sick[0] == 0 and s.immune[0] > 0
    for _ in range(200):
        social.contagion(s)
    assert s.sick[0] == 0


def test_the_dead_feed_the_soil_and_leave_what_they_held():
    s = world()
    t = alone(s, held=0.4, held_look=2)
    s.rich[t] = 0.1
    die(s, 0, S.STARVED)
    assert s.rich[t] == pytest.approx(0.4) and s.pile_look[t] == 2 and s.pile[t] == pytest.approx(0.4) and s.energy[0] == 0
    for _ in range(9):
        soil.feed(s, t, 0.3)
    assert s.rich[t] == 1.0, "never richer than full"


def test_a_fixed_population_stays_full():
    w = PythonWorld(2, Settings(width=20, height=20, slots=10, food=60, animals=6, without=("births",)), (0,) * 10)
    dice = np.random.default_rng(1)
    for _ in range(400):
        w.step(dice.integers(0, 9, 10))
        assert (w.energy > 0).all()
    assert w.next_uid > 14


def test_the_same_seed_gives_the_same_history():
    a, b, c = (PythonWorld(seed, Settings(width=20, height=20, slots=10), (0,) * 8) for seed in (4, 4, 5))
    for _ in range(100):
        for w in (a, b, c):
            w.step([w.decide(i, WANDER) for i in range(10)])
    assert a.state.__dict__ == b.state.__dict__ != c.state.__dict__


def test_impossible_requests_are_refused():
    for wrong in ({"width": 8}, {"shape": "square"}, {"without": ("gravity",)}, {"slots": 0}):
        with pytest.raises(ValueError):
            Settings(**wrong)
    w = PythonWorld(1, Settings(width=20, height=20, slots=4), (0,) * 4)
    for wrong in ([0] * 3, [0, 0, 0, 99], [-1, 0, 0, 0]):
        with pytest.raises(ValueError):
            w.step(wrong)
