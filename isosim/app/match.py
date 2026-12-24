"""Runs one world for the app: who controls whom, one tick at a time, and what came of it."""
from collections import deque

import numpy as np

from .. import engine, heuristics
from ..rules import MAX_AGE

MATCHUPS = (
    ("Learned vs Greedy", (heuristics.LEARNED, heuristics.GREEDY)),
    ("Learned vs Planner", (heuristics.LEARNED, heuristics.PLANNER)),
    ("Everyone", (heuristics.LEARNED, heuristics.GREEDY, heuristics.PLANNER, heuristics.WANDER)),
    ("Learned alone", (heuristics.LEARNED,)),
)
AGENTS = 12


class Tally:
    """What one team has done in this world so far."""

    def __init__(self):
        self.lives = deque(maxlen=60)     # lengths of finished lives, newest last
        self.old = deque(maxlen=60)       # whether each of them ended of old age
        self.eaten = 0.0
        self.ticks = 0                    # agent ticks lived

    @property
    def lifespan(self):
        return sum(self.lives) / len(self.lives) if self.lives else None

    @property
    def intake(self):
        """Energy eaten per hundred ticks of one agent's life."""
        return 100.0 * self.eaten / self.ticks if self.ticks else 0.0


class Match:
    def __init__(self, seed, teams, network, size=32, agents=AGENTS):
        self.seed, self.teams, self.network = seed, teams, network
        self.world = engine.World(size, size, seed=seed, agents=agents)
        self.minds = [teams[i % len(teams)] for i in range(agents)]
        self.tally = {kind: Tally() for kind in teams}
        self.dice = np.random.default_rng(seed)
        self.probs = np.zeros((agents, 9))
        self.values = np.zeros(agents)
        self.obs = self.world.observe()
        self.energy_log = [[float(e)] for e in self.world.energy]
        self.value_log = [deque(maxlen=300) for _ in range(agents)]
        self.trail = [deque(maxlen=160) for _ in range(agents)]
        self.events = []                  # ("ate" | "starved" | "old" | "born" | "grew", agent or None, x, y, amount)
        self._remember()
        self._think()

    def _remember(self):
        w = self.world
        self.before = (w.px.copy(), w.py.copy(), w.age.copy())

    def _think(self):
        """Look and decide. Kept apart from acting, so the app can show a decision before it happens."""
        w = self.world
        self.obs = w.observe()
        ids = [i for i, m in enumerate(self.minds) if m == heuristics.LEARNED]
        self.actions = np.zeros(w.agents, np.uint8)
        if ids:
            acts, probs, values = self.network.act(self.obs[ids], self.dice)
            self.actions[ids], self.probs[ids], self.values[ids] = acts, probs, values
        for i, mind in enumerate(self.minds):
            if mind != heuristics.LEARNED:
                a = w.heuristic(i, mind)
                self.actions[i] = a
                self.probs[i] = 0.0
                self.probs[i, a] = 1.0

    def use(self, network):
        self.network = network
        for kind in (heuristics.LEARNED,):
            if kind in self.tally:
                self.tally[kind] = Tally()    # earlier lives belong to the earlier brain

    def tick(self):
        w = self.world
        self._remember()
        food = {(int(x), int(y)) for x, y in zip(w.foodx, w.foody) if x >= 0}
        w.step(self.actions)
        px, py, age = self.before
        for i, mind in enumerate(self.minds):
            tally = self.tally[mind]
            tally.ticks += 1
            tally.eaten += float(w.gained[i])
            if w.gained[i] > 0:
                self.events.append(("ate", i, float(px[i]), float(py[i]), float(w.gained[i])))
            if w.died[i]:
                tally.lives.append(int(age[i]) + 1)
                tally.old.append(w.died[i] == 2)
                self.events.append(("old" if w.died[i] == 2 else "starved", i, float(px[i]), float(py[i]), 0.0))
                self.events.append(("born", i, float(w.px[i]), float(w.py[i]), 0.0))
                self.energy_log[i] = []
                self.trail[i].clear()
                self.value_log[i].clear()
            self.energy_log[i].append(float(w.energy[i]))
            if len(self.energy_log[i]) > MAX_AGE + 1:
                del self.energy_log[i][0]
            self.trail[i].append((float(w.px[i]), float(w.py[i])))
        for x, y in zip(w.foodx, w.foody):
            if x >= 0 and (int(x), int(y)) not in food:
                self.events.append(("grew", None, float(x) + 0.5, float(y) + 0.5, 0.0))
        self._think()
        for log, v in zip(self.value_log, self.values):
            log.append(float(v))

    def position(self, i, blend):
        """Where agent i is drawn between two ticks."""
        w = self.world
        px, py, age = self.before
        if w.age[i] < age[i] or blend >= 1.0:       # just reborn elsewhere
            return float(w.px[i]), float(w.py[i])
        return (float(px[i] + (w.px[i] - px[i]) * blend), float(py[i] + (w.py[i] - py[i]) * blend))
