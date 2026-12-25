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
  People: [9, 10, 11, 12, 13, 14, 15, 16, 35],
  Animals: [17, 18, 19],
  Homes: [32, 33, 34, 38],
  Fire: [21],
  Land: [22, 25, 26, 27, 36, 37],
  Near: [23],
  Recalled: [24, 28, 29, 30, 31, 39],
};

/** What it can choose, and which of the engine's choices belong to each: places first, then acts. */
export const ACTS = {
  "To water": [1],
  "To food": [2, 3, 4],
  "To home": [5, 10],
  "To people": [6, 7],
  "To animal": [8],
  "To fire": [9],
  Onward: [11],
  Rest: [0],
  Eat: [12],
  Drink: [13],
  Take: [14],
  Give: [15],
  Hit: [16],
  Tool: [17],
  Fire: [18],
  Farm: [19],
  Build: [20],
  Child: [21],
  Store: [22],
};
