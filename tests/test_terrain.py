# tests/test_terrain.py
import unittest
import numpy as np
from src.environment import terrain

class TestTerrain(unittest.TestCase):

    def test_generate_heightmap(self):
        width = 10
        height = 10
        # generate_heightmap returns (heightmap, color_map, terrain_type_map)
        heightmap, color_map, terrain_type_map = terrain.generate_heightmap(width, height)
        self.assertEqual(heightmap.shape, (height, width))
        self.assertIsInstance(heightmap, np.ndarray)
        self.assertEqual(terrain_type_map.shape, (height, width))

    def test_get_height(self):
        width = 10
        height = 10
        heightmap = np.zeros((height, width))
        heightmap[5, 5] = 1.0
        self.assertEqual(terrain.get_height(heightmap, 5, 5), 1.0)
        self.assertEqual(terrain.get_height(heightmap, 0, 0), 0.0)
        self.assertEqual(terrain.get_height(heightmap, -1, -1), 0.0)  # Out of bounds

    def test_is_walkable(self):
        width = 10
        height = 10
        heightmap = np.zeros((height, width))
        # is_walkable also consults the terrain-type map (water is never walkable).
        type_map = np.full((height, width), terrain.TERRAIN_GRASS)
        self.assertTrue(terrain.is_walkable(heightmap, 5, 5, type_map))  # Flat grass is walkable
        heightmap[6, 5] = 2.0  # introduce a steep slope
        self.assertFalse(terrain.is_walkable(heightmap, 5, 5, type_map))
        #print("Slope: ", terrain.calculate_slope(heightmap, 5, 5)) #For debugging purposes.

    def test_calculate_slope(self):
        width = 10
        height = 10
        heightmap = np.zeros((height, width))
        heightmap[5, 5] = 1.0
        heightmap[6, 5] = 2.0
        slope = terrain.calculate_slope(heightmap, 5, 5)
        self.assertGreaterEqual(slope, 0)  # Slope should be non-negative

if __name__ == '__main__':
    unittest.main()