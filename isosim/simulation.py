"""One world: its state, one tick of it, and two engines that run it.

This package is the reference: plain functions over plain arrays, one idea to a file. The Rust engine
in ``engine/`` is a port with the same file names, and ``tests/test_parity.py`` steps both side by
side and requires every number to be identical, bit for bit. Two habits keep that possible: only
``+ - * /`` and comparisons touch the state, because those are exact on every machine, and all
randomness comes from the world's own integer generator.

Without the Rust engine installed everything still runs on this reference. Only training needs Rust.

Coordinates: ``x`` runs right and down on screen, ``y`` left and down. A tile is ``y * W + x``. A
forager's position is continuous; its tile is the floor of it. A slot with no energy is empty.
"""
from collections import namedtuple

import numpy as np

from .agent import controllers
from .agent.body import capacity, resting_cost
from .agent.movement import drift, walk
from .agent.social import mingle, share_meal
from .agent.vision import observe
from .evolution.reproduction import breed, court, replace, settle
from .rng import seed_rng
from .settings import LIVING, MAX_AGE, N_GENES, OBS_SIZE, OLD_AGE, STARVED, Settings
from .world import food, sunlight, terrain

try:
    import isosim_engine as rust
except ImportError:
    rust = None

SCALARS = ("W", "H", "births", "sun", "genetic", "social", "selection", "crossover", "mutation")
LAND = ("level", "ttype", "flowx", "flowy", "land", "fertile", "horizon")
PLANTS = ("food_at", "foodx", "foody", "grave")
BODY = ("px", "py", "energy", "genes", "eaten", "warmth", "groupx", "groupy", "groupw", "gained")
LIFE = ("age", "team", "uid", "line", "mother", "father", "generation", "children", "rest", "ready", "mate", "told",
        "last_action", "blocked", "heading", "died", "born")
CLOCK = ("rng", "mind", "tick", "next_uid")
SCRATCH = ("spotted", "pool")
State = namedtuple("State", SCALARS + LAND + PLANTS + BODY + LIFE + CLOCK + SCRATCH)


def create(seed, settings, founders):
    """A new island with ``founders`` on it: the team of each, in slot order."""
    W, H, N = settings.width, settings.height, settings.slots
    if len(founders) > N:
        raise ValueError(f"{len(founders)} founders do not fit in {N} slots")
    level, ttype, flowx, flowy, land, rng = terrain.generate(W, H, seed)
    fertile = np.zeros(W * H, np.int64)
    fertile[land] = 1
    ints = lambda n, v=0: np.full(n, v, np.int64)
    codes = settings.codes()
    parts = dict(zip(SCALARS, (W, H, *codes)))
    parts.update(level=level, ttype=ttype, flowx=flowx, flowy=flowy, land=land, fertile=fertile,
                 horizon=np.array(sunlight.horizon(W, H, level)),
                 food_at=ints(W * H, -1), foodx=ints(settings.food, -1), foody=ints(settings.food), grave=ints(1, -1))
    parts.update({name: np.zeros(N) for name in BODY}, genes=np.zeros((N, N_GENES)))
    parts.update({name: ints(N) for name in LIFE + SCRATCH})
    parts.update(rng=rng, mind=seed_rng(seed ^ 0x5EED0FA117), tick=ints(1), next_uid=ints(1))
    s = State(**parts)
    s.uid[:] = s.line[:] = s.mother[:] = s.father[:] = s.mate[:] = s.told[:] = s.spotted[:] = -1
    for i, team in enumerate(founders):
        settle(s, i, int(team))
    food.grow(s, settings.food * 0.7, True)
    mingle(s)
    court(s)
    return s


def step(s, regrow, actions):
    """Advance the world by one tick, in place."""
    N = len(s.px)
    t0 = int(s.tick[0])
    for i in range(N):
        s.gained[i] = 0.0
        s.died[i] = LIVING
        s.born[i] = 0
    for k in range(N):
        i = (k + t0) % N                    # whoever acts first wins a contested bush, so the order rotates
        if s.energy[i] <= 0.0:
            continue
        a = int(actions[i])
        s.blocked[i] = 0
        cost = resting_cost(s, i)
        if a > 0:
            cost += walk(s, i, a)
        drift(s, i)
        s.last_action[i] = a
        s.age[i] += 1
        if s.rest[i] > 0:
            s.rest[i] -= 1
        cap = capacity(int(s.age[i]))
        e = s.energy[i] - cost
        s.energy[i] = cap if e > cap else e
        here = int(s.py[i]) * s.W + int(s.px[i])
        if s.energy[i] > 0.0 and s.food_at[here] >= 0:
            eat(s, i, here, cap)
        if s.energy[i] <= 0.0:
            die(s, i, here, STARVED)
        elif s.age[i] >= MAX_AGE:
            die(s, i, here, OLD_AGE)
    if s.births:
        breed(s)
    food.grow(s, regrow)
    s.tick[0] = t0 + 1
    mingle(s)
    court(s)


def eat(s, i, here, cap):
    before = s.energy[i]
    fed = before + food.meal(s, i, here)
    if fed > cap:
        fed = cap
    f = int(s.food_at[here])
    s.food_at[here] = -1
    s.foodx[f] = -1
    s.energy[i] = fed
    s.gained[i] = fed - before
    s.eaten[i] += fed - before
    share_meal(s, i, fed - before)


def die(s, i, here, why):
    s.energy[i] = 0.0
    s.died[i] = why
    if s.fertile[here]:
        s.grave[0] = here                   # the body feeds the soil: the next seed goes here
    if not s.births:
        replace(s, i)


class PythonWorld:
    """The reference engine. Attributes such as ``px`` are the live arrays of the simulation."""

    def __init__(self, seed=0, settings=Settings(), founders=(0,) * 12):
        self.settings, self.regrow = settings, settings.regrow
        self.state = create(seed, settings, founders)

    def __getattr__(self, name):
        if name in State._fields:
            return getattr(self.state, name)
        raise AttributeError(name)

    def step(self, actions):
        actions = np.asarray(actions)
        if len(actions) != self.settings.slots or actions.min() < 0 or actions.max() > 8:
            raise ValueError("need one action from 0 to 8 per slot")
        step(self.state, self.regrow, actions)

    def observe(self):
        """What every slot perceives; empty slots get zeros."""
        out = np.zeros((self.settings.slots, OBS_SIZE), np.float32)
        for i in np.flatnonzero(self.state.energy > 0):
            observe(self.state, i, out[i])
        return out

    def decide(self, i, kind):
        """The action a hand-written controller takes for forager i."""
        return controllers.decide(self.state, i, kind)


class RustWorld:
    """The same attributes, copied out of the compiled engine after every tick."""

    def __init__(self, seed=0, settings=Settings(), founders=(0,) * 12):
        if len(founders) > settings.slots:
            raise ValueError(f"{len(founders)} founders do not fit in {settings.slots} slots")
        self.settings, self.regrow = settings, settings.regrow
        self._world = rust.World(seed, rust_settings(settings), np.array(founders, np.uint8))
        self.__dict__.update(zip(SCALARS, (settings.width, settings.height, *settings.codes())))
        self.__dict__.update(self._world.land())
        self.__dict__.update(self._world.state())

    def step(self, actions):
        self._world.step(np.ascontiguousarray(actions, np.uint8), self.regrow)
        self.__dict__.update(self._world.state())

    def observe(self):
        return self._world.observe()

    def decide(self, i, kind):
        return self._world.decide(i, kind)


def rust_settings(settings):
    return (settings.width, settings.height, settings.slots, settings.food, settings.regrow, *settings.codes())


World = RustWorld if rust else PythonWorld
