// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 400; // ticks
export const LIFE_YEAR = 60; // ticks
export const ADULT = 840; // ticks

/** The six kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8, 42],
  Water: [29],
  Others: [9, 10, 11, 12, 13, 22, 23, 24],
  Animals: [14, 15, 16, 17, 18, 19, 20, 21, 25, 26, 27, 28, 43],
  Land: [30, 31, 32, 33, 34, 35, 39, 40, 41],
  Places: [36, 37, 38],
};

/** What it can do, and which of the engine's acts belong to each. */
export const ACTS = {
  Rest: [0],
  Walk: [1, 2, 3, 4, 5, 6, 7, 8],
  Eat: [9],
  Drink: [10],
  Take: [11],
  Give: [13],
  Hit: [14],
  Craft: [12, 15, 16, 17, 18, 19, 20, 21, 22, 23],
};
