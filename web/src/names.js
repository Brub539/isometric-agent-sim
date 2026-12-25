// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 400; // ticks
export const LIFE_YEAR = 60; // ticks
export const ADULT = 840; // ticks

export const YEAR = 1200; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];
export const STAGES = ["Windbreak", "Windbreak", "Hut", "House"]; // by whole units of strength

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave"];

/** The kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8],
  Water: [20],
  Others: [9, 10, 11, 12, 13, 14, 15, 16, 35],
  Animals: [17, 18, 19],
  Homes: [32, 33, 34],
  Land: [21, 22, 23, 24, 25, 26, 27],
  Places: [28, 29, 30, 31],
};

/** What it can do, and which of the engine's acts belong to each. */
export const ACTS = {
  Rest: [0],
  Walk: [1, 2, 3, 4, 5, 6, 7, 8],
  Eat: [9],
  Drink: [10],
  Take: [11],
  Give: [12],
  Hit: [13],
  Tool: [14],
  Fire: [15],
  Farm: [16],
  Build: [17],
};
