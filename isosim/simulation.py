"""One world: its state, one tick of it, and two engines that run it.

This package is the reference: plain functions over plain lists, one idea to a file. The Rust engine
in ``engine/`` is a port with the same file names, and ``tests/test_parity.py`` steps both side by
side and requires every number to be identical, bit for bit. Two habits keep that possible: only
``+ - * /``, square roots and comparisons touch the state, because those are exact on every machine,
and all randomness comes from the world's own integer generator.

Without the Rust engine installed a small world still runs on this reference. Training needs Rust.

Coordinates: ``x`` runs right and down on screen, ``y`` left and down. A tile is ``y * W + x``. A
forager's position is continuous; its tile is the floor of it. A slot with no energy is empty.
"""
import numpy as np

from .agent import controllers
from .agent.body import live, mother_near
from .agent.craft import build, light_fire, plant, treat, wear
from .agent.hands import drink, drop, eat, give, hit, take
from .agent.movement import drift, walk
from .agent.senses import sense
from .agent.social import contagion, mingle
from .evolution.reproduction import conceive, court, deliver, replace, settle
from .rng import seed_rng
from .settings import (BIRTHS, BUILD, BUILDINGS, BURN, BURNED, CALL, CALLS, CARRIED, COOK, CRACK, DRINK_UP, DROP, EAT, FOUGHT, GIVE,
                       HIT, LIGHT, LIVING, LOOKS, N_ACTIONS, N_GENES, PLANT, RESTING, SENSES, STARVED, TAKE, THIRSTY, TREATMENTS,
                       WATER_FULL, Settings)
from .world import animals, climate, food, nature, soil, sunlight, terrain

try:
    import isosim_engine as rust
except ImportError:
    rust = None

# What a world consists of, by how it is stored. Anything named here can be read from either engine.
LAND = ("level", "kind", "flowx", "flowy", "land", "fertile", "rain", "warmth", "horizon", "body")
TILES = ("moist", "rich", "burning", "scorched", "plant_at", "pile_look", "pile", "pile_quality", "track_look", "track_tick",
         "hearth", "shelter")
PLANTS = ("plantx", "planty", "look", "biomass", "count")
FACTS = ("nature", "rhythm", "treat", "animal_look", "animal_cry", "lasting", "dry", "oasis")
BEASTS = ("ax", "ay", "akind", "afood", "ahurt", "amode", "aclock", "await_", "aprey", "aheading", "acry")
FLOATS = ("px", "py", "energy", "cap", "mass", "water", "core", "gut", "broth", "hurt", "felt", "poison", "tired", "held",
          "held_quality", "bitter", "sweet", "moved", "effort", "company", "frailty", "gained", "eaten", "gifts", "thinking")
WHOLES = ("age", "team", "female", "uid", "line", "mother", "father", "mother_slot", "sire", "sire_slot", "sire_generation",
          "generation", "children", "rest", "pregnant", "ready", "mate", "sick", "immune", "carried", "held_look", "helped",
          "harmed", "voice", "last_action", "blocked", "heading", "died", "born", "conceived")
CLOCK = ("tick", "next_uid", "fires", "hearths", "planted", "wind", "tinder", "weather", "rng", "mind")


class State:
    """Named lists and counters, nothing else."""


def create(seed, settings, founders):
    """A new island with ``founders`` on it: the team of each, in slot order."""
    N, tiles, F, A = settings.slots, settings.width * settings.height, settings.food, settings.animals
    if len(founders) > N:
        raise ValueError(f"{len(founders)} founders do not fit in {N} slots")
    s = State()
    s.rng, s.mind = [int(v) for v in seed_rng(seed)], [int(v) for v in seed_rng(seed ^ 0x5EED0FA117)]
    s.W, s.H = settings.width, settings.height
    s.parts, s.selection, s.crossover, s.mutation = settings.codes()
    s.__dict__.update(terrain.generate(s.W, s.H, settings.shape, s.rng))
    s.horizon = sunlight.horizon(s.W, s.H, s.level)
    s.tick = s.next_uid = s.fires = s.hearths = s.planted = 0
    s.weather = [0, 0]
    for names, n in ((TILES, tiles), (PLANTS, F), (BEASTS, A), (WHOLES, N)):
        for name in names:
            setattr(s, name, [0] * n)
    for names, n in ((("moist", "rich", "pile", "pile_quality", "shelter"), tiles), (("biomass",), F),
                     (("ax", "ay", "afood", "ahurt"), A), (FLOATS, N)):
        for name in names:
            setattr(s, name, [0.0] * n)
    s.count = [0] * LOOKS
    s.plant_at, s.pile_look, s.track_look, s.plantx = [-1] * tiles, [-1] * tiles, [-1] * tiles, [-1] * F
    s.genes, s.unborn = [[0.0] * N_GENES for _ in range(N)], [[0.0] * N_GENES for _ in range(N)]
    for name in ("uid", "line", "mother", "father", "mother_slot", "sire", "sire_slot", "mate", "held_look", "helped", "harmed"):
        setattr(s, name, [-1] * N)
    s.belief, s.fear = [[0.0] * LOOKS for _ in range(N)], [[0.0] * 4 for _ in range(N)]     # the naturalist's notebook
    s.noted, s.ate, s.drank_at, s.goal, s.detour = [-9] * N, [-1] * N, [-1] * N, [-1] * N, [0] * N
    s.ill = [0.0] * N
    nature.draw(s)
    soil.begin(s)
    food.sow(s, F * 0.7, 0, True)
    animals.populate(s)
    for i, team in enumerate(founders):
        settle(s, i, int(team))
    mingle(s)
    court(s)
    return s


def step(s, regrow, actions):
    """Advance the world by one tick, in place."""
    N, tick = len(s.px), s.tick
    for i in range(N):
        s.gained[i] = s.effort[i] = s.moved[i] = s.bitter[i] = s.sweet[i] = 0.0
        s.died[i], s.born[i], s.conceived[i], s.voice[i] = LIVING, 0, 0, 0
        s.helped[i] = s.harmed[i] = -1
        s.felt[i] = s.hurt[i]
    lit = sunlight.light(s, tick)
    for k in range(N):
        i = (k + tick) % N                  # whoever acts first wins a contested plant, so the order rotates
        if s.energy[i] > 0.0 and not s.born[i]:
            act(s, i, int(actions[i]), tick, lit)
    animals.move_animals(s, tick, die)
    contagion(s)
    deliver(s)
    conceive(s)
    climate.change_weather(s, tick)
    soil.spread_fire(s, tick)
    soil.renew(s, tick)
    soil.heal(s, tick)
    wear(s, tick)
    food.rot(s, tick)
    food.tend(s, tick)
    food.sow(s, regrow * len(s.land) / 1000.0, tick)
    nature.drift(s, tick)
    s.tick = tick + 1
    mingle(s)
    court(s)


def act(s, i, a, tick, lit):
    """One forager's tick: its body first, then what it chose to do."""
    t = int(s.py[i]) * s.W + int(s.px[i])
    why = live(s, i, t, tick, lit)
    if why:
        die(s, i, why)
        return
    s.blocked[i] = 0
    s.last_action[i] = a
    cost = 0.0
    m = mother_near(s, i)
    s.carried[i] = 1 if m >= 0 and s.age[i] < CARRIED else 0
    if s.carried[i]:
        s.px[i], s.py[i] = s.px[m], s.py[m]
        t = int(s.py[i]) * s.W + int(s.px[i])
    elif 1 <= a <= 8:
        cost = walk(s, i, t, a)
        drift(s, i, t)
        t = int(s.py[i]) * s.W + int(s.px[i])
    else:
        drift(s, i, t)
        t = int(s.py[i]) * s.W + int(s.px[i])
        less = s.tired[i] - RESTING
        s.tired[i] = less if less > 0.0 else 0.0
    if a == EAT:
        eat(s, i, t)
    elif a == DRINK_UP:
        drink(s, i, t)
    elif a == TAKE:
        take(s, i, t)
    elif a == DROP:
        drop(s, i, t)
    elif a == GIVE:
        give(s, i)
    elif a == HIT:
        j, cost = hit(s, i, tick)
        if j >= 0:
            die(s, j, FOUGHT)
        if s.hurt[i] >= 1.0:
            die(s, i, FOUGHT)
            return
    elif CRACK <= a <= COOK:
        if s.parts & TREATMENTS:
            cost = treat(s, i, t, a)
    elif LIGHT <= a <= BUILD:
        if s.parts & BUILDINGS:
            cost = light_fire(s, i, t) if a == LIGHT else plant(s, i, t) if a == PLANT else build(s, i, t)
    elif a >= CALL and s.parts & CALLS:
        s.voice[i] = a - CALL + 1
    if not s.parts & THIRSTY:
        s.water[i] = WATER_FULL
    s.effort[i] = cost
    s.energy[i] -= cost
    if s.burning[t] > 0:
        s.hurt[i] += BURN
        if s.hurt[i] >= 1.0:
            die(s, i, BURNED)
            return
    if s.energy[i] <= 0.0:
        die(s, i, STARVED)


def die(s, i, why):
    """End a life. What it held falls to the ground and its body feeds the soil."""
    t = int(s.py[i]) * s.W + int(s.px[i])
    drop(s, i, t)
    soil.feed(s, t, 0.3)
    s.energy[i] = 0.0
    s.died[i] = why
    if not s.parts & BIRTHS:
        replace(s, i)


class PythonWorld:
    """The reference engine. Attributes such as ``px`` are copies of the simulation's lists, as arrays."""

    def __init__(self, seed=0, settings=Settings(), founders=(0,) * 12):
        self.settings, self.regrow = settings, settings.regrow
        self.state = create(seed, settings, founders)

    def __getattr__(self, name):
        value = getattr(self.__dict__["state"], name)
        return np.array(value) if isinstance(value, list) else value

    def step(self, actions):
        actions = np.asarray(actions)
        if len(actions) != self.settings.slots or actions.min() < 0 or actions.max() >= N_ACTIONS:
            raise ValueError(f"need one action from 0 to {N_ACTIONS - 1} per slot")
        step(self.state, self.regrow, actions)

    def observe(self):
        """What every slot perceives; empty slots get zeros."""
        out = np.zeros((self.settings.slots, SENSES), np.float32)
        for i in np.flatnonzero(self.energy > 0):
            places, inside, _ = sense(self.state, i)
            out[i] = [v for place in places for v in place] + inside
        return out

    def decide(self, i, kind, told=controllers.EVERYTHING):
        """The action a hand-written controller takes for forager i."""
        return controllers.decide(self.state, int(i), kind, told)


class RustWorld:
    """The same attributes, copied out of the compiled engine when they are asked for."""

    def __init__(self, seed=0, settings=Settings(), founders=(0,) * 12):
        if len(founders) > settings.slots:
            raise ValueError(f"{len(founders)} founders do not fit in {settings.slots} slots")
        self.settings, self.regrow = settings, settings.regrow
        self._world = rust.World(seed, rust_settings(settings), np.array(founders, np.uint8))

    def __getattr__(self, name):
        return self.__dict__["_world"].get(name)

    def step(self, actions):
        self._world.step(np.ascontiguousarray(actions, np.uint8), self.regrow)

    def observe(self):
        return self._world.observe()

    def decide(self, i, kind, told=controllers.EVERYTHING):
        return self._world.decide(int(i), kind, told)


def rust_settings(settings):
    from .settings import SHAPES
    return (settings.width, settings.height, SHAPES.index(settings.shape), settings.slots, settings.food, settings.regrow,
            settings.animals, *settings.codes())


World = RustWorld if rust else PythonWorld
