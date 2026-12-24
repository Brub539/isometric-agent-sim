"""One interface over two engines: the compiled Rust one, and the plain Python reference.

Both follow the same rules to the last bit, so the app does not care which it gets. Without the
Rust engine installed everything still runs; only training needs it.
"""
import numpy as np

from . import heuristics, rules, worldgen

try:
    import isosim_engine as rust
except ImportError:
    rust = None

BACKEND = "rust" if rust else "python"

# Disjoint seed ranges. The Rust trainer only ever draws from below TRAIN_END.
TRAIN_END = 1 << 60
VALIDATION = 1 << 61      # used to choose settings
TEST = 1 << 62            # used once, for the numbers that are reported

FOOD_SLOTS = 36
REGROW = 0.15


class PythonWorld:
    """The reference engine. Attributes are the live arrays of the simulation."""

    def __init__(self, w=32, h=32, seed=0, agents=12, food=FOOD_SLOTS, regrow=REGROW, respawn=True):
        if agents < 1:
            raise ValueError("a world needs at least one agent")
        if not (regrow >= 0 and np.isfinite(regrow)):
            raise ValueError("regrow must be a finite number, zero or more")
        self.w, self.h, self.agents, self.regrow, self.respawn = w, h, agents, regrow, respawn
        (self.level, self.ttype, self.flowx, self.flowy, self.land, self._rng) = worldgen.generate(w, h, seed)
        self._mind = worldgen.seed_rng(seed ^ 0x5EED0FA117)
        ints = lambda n, v=0: np.full(n, v, np.int64)
        self._food_at = ints(w * h, -1)
        self.foodx, self.foody = ints(food, -1), ints(food)
        self.px, self.py, self.energy, self.gained = (np.zeros(agents) for _ in range(4))
        self.age, self.last_action, self.blocked, self.died, self._heading = (ints(agents) for _ in range(5))
        self._tick = ints(1)
        for i in range(agents):
            rules.spawn(w, self.land, self.px, self.py, self.energy, self.age, self.last_action,
                        self.blocked, self._rng, i)
        rules.grow(w, self.ttype, self.land, self._food_at, self.foodx, self.foody, self._rng, food * 0.7)

    @property
    def tick(self):
        return int(self._tick[0])

    @property
    def rng(self):
        return np.concatenate([self._rng, self._mind])

    def set_regrow(self, regrow):
        self.regrow = max(0.0, regrow)

    def step(self, actions):
        actions = np.asarray(actions)
        if len(actions) != self.agents or actions.min() < 0 or actions.max() > 8:
            raise ValueError("need one action from 0 to 8 per agent")
        rules.step(self.w, self.h, self.level, self.ttype, self.flowx, self.flowy, self.land,
                   self._food_at, self.foodx, self.foody, self.px, self.py, self.energy, self.age,
                   self.last_action, self.blocked, self._rng, self._tick, self.regrow, self.respawn,
                   actions, self.gained, self.died)

    def observe(self):
        out = np.zeros((self.agents, rules.OBS_SIZE), np.float32)
        for i in range(self.agents):
            rules.observe(self.w, self.h, self.level, self.ttype, self.flowx, self.flowy,
                          self.foodx, self.foody, self.px, self.py, self.energy, self.age,
                          self.last_action, self.blocked, i, out[i])
        return out

    def heuristic(self, i, kind):
        if kind == heuristics.GREEDY:
            return heuristics.greedy(self.w, self.level, self.foodx, self.foody, self.px, self.py,
                                     self.blocked, self._mind, i)
        if kind == heuristics.PLANNER:
            return heuristics.planner(self.w, self.h, self.level, self.ttype, self.foodx, self.foody,
                                      self.px, self.py, self.energy, self.age, self.blocked,
                                      self._heading, self._mind, i)
        return heuristics.wander(self._mind)


class RustWorld:
    """The same attributes, copied out of the compiled engine after every step."""

    def __init__(self, w=32, h=32, seed=0, agents=12, food=FOOD_SLOTS, regrow=REGROW, respawn=True):
        self.w, self.h, self.agents, self.regrow, self.respawn = w, h, agents, regrow, respawn
        self._world = rust.World(w, h, seed, agents, food, regrow, respawn)
        self.__dict__.update(self._world.land())
        self.__dict__.update(self._world.state())

    def set_regrow(self, regrow):
        self.regrow = max(0.0, regrow)
        self._world.set_regrow(regrow)

    def step(self, actions):
        self._world.step(np.ascontiguousarray(actions, np.uint8))
        self.__dict__.update(self._world.state())

    def observe(self):
        return self._world.observe()

    def heuristic(self, i, kind):
        return self._world.heuristic(i, kind)


World = RustWorld if rust else PythonWorld
