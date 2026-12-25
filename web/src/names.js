// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 400; // ticks
export const DAWN_TO_DUSK = 0.6; // of a day
export const LIFE_YEAR = 60; // ticks
export const ADULT = 840; // ticks

export const YEAR = 1200; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave", "hunted", "brokenIn", "barred", "missed", "pierced", "blocked"];

/** What people die of, in the order of the engine. */
export const DEATHS = ["", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people"];

/** The kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
  Water: [21],
  People: [10, 11, 12, 13, 14, 15, 16, 17, 18, 40],
  Animals: [19, 20, 47, 48, 49, 50],
  Homes: [25, 26, 27, 38, 39],
  Fire: [22],
  Land: [23, 24, 28, 29, 30, 51, 52],
  Weapons: [41, 42, 43, 44, 45, 46],
  Near: [31, 32],
  Recalled: [33, 34, 35, 36, 37],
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
  Hunt: [23],
  "Break in": [24],
  Sleep: [25],
  "Make arms": [26, 27, 28],
  Shoot: [29],
  "Lay down": [30],
  Milk: [31],
  Dung: [32],
};

/** The number of an act in `agents.last_action`, by its name above and its place there. Below -1 in a world
 * without it. The places to go to come first among the choices, and steps first among the acts. */
export const act = (name, k = 0) => (ACTS[name]?.[k] ?? -6) - 3;
