# tests/test_agent.py
"""Tests for the agent: movement, resource collection, vision, and liveness.

These were rewritten against the API that actually exists. The previous version
called `agent.move()`, `agent.collect_resource()` and
`agent.find_nearest_resource()` as if they were methods on `Agent` — they are
free functions in `movement.py` and `vision.py`, and always have been, so those
tests could never have passed.
"""
import unittest

import pygame

from src.agent import agent as agent_mod
from src.agent import movement, vision
from src.environment import resource, terrain


class TestAgent(unittest.TestCase):

    @classmethod
    def setUpClass(cls):
        # Agent.__init__ reads pygame.time.get_ticks(), which needs pygame initialised.
        pygame.init()

    def setUp(self):
        self.width = 10
        self.height = 10
        # generate_heightmap returns a 3-tuple; the old tests unpacked only one value.
        self.terrain, self.color_map, self.terrain_type_map = terrain.generate_heightmap(
            self.width, self.height
        )
        self.resource_map, _ = resource.distribute_resources(
            self.terrain, self.terrain_type_map, num_resources=3
        )
        self.agent = agent_mod.Agent(x=5, y=5)

    def test_agent_initialises_with_expected_state(self):
        self.assertEqual(self.agent.get_position(), (5, 5))
        self.assertGreater(self.agent.get_energy(), 0)
        self.assertEqual(self.agent.collected_resources, 0)

    def test_move_rejects_out_of_bounds(self):
        """Moving off the map must fail and must not change position."""
        self.agent.x, self.agent.y = 0, 0
        moved = movement.move(
            self.agent, -1, 0, self.terrain, self.terrain_type_map, delta=0.1
        )
        self.assertFalse(moved)
        self.assertEqual((self.agent.x, self.agent.y), (0, 0))

    def test_collect_resource_increases_energy(self):
        """Standing on a resource and collecting it must raise energy and consume it.

        Energy is clamped to `max_energy`, which at age 0 is only about 10 (the
        Beta(2,5) PDF is 0 at x=0, so max_energy is the 10 baseline plus noise).
        Start from half of the agent's actual cap so the gain is observable
        rather than clamped away.
        """
        x, y = self.agent.x, self.agent.y
        self.resource_map[y][x] = 1.0
        self.agent.energy = self.agent.max_energy * 0.5
        before = self.agent.energy

        self.resource_map = vision.collect_resource(self.agent, self.resource_map, x, y)

        self.assertGreater(self.agent.energy, before)
        self.assertLessEqual(self.agent.energy, self.agent.max_energy)
        self.assertEqual(self.resource_map[y][x], 0)

    def test_find_nearest_resource_respects_height_limit(self):
        """Agents can only see resources at or below their own elevation."""
        self.resource_map[:] = 0
        ax, ay = self.agent.x, self.agent.y
        # Place a resource two tiles away at a height the agent can see.
        ty, tx = ay, ax + 2
        self.terrain[ty, tx] = self.terrain[ay, ax]  # same elevation => visible
        self.resource_map[ty][tx] = 1.0

        found = vision.find_nearest_resource(self.agent, self.resource_map, self.terrain)
        self.assertIsNotNone(found)
        self.assertEqual((int(found[0]), int(found[1])), (tx, ty))

    def test_find_nearest_resource_ignores_higher_ground(self):
        """A resource above the agent's elevation must not be visible."""
        self.resource_map[:] = 0
        ax, ay = self.agent.x, self.agent.y
        ty, tx = ay, ax + 2
        self.terrain[ay, ax] = 0.2
        self.terrain[ty, tx] = 0.9  # strictly higher => hidden
        self.resource_map[ty][tx] = 1.0

        self.assertIsNone(
            vision.find_nearest_resource(self.agent, self.resource_map, self.terrain)
        )

    def test_is_alive_tracks_energy(self):
        self.assertTrue(self.agent.is_alive())
        self.agent.energy = 0
        self.assertFalse(self.agent.is_alive())


if __name__ == '__main__':
    unittest.main()
