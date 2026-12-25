// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 400; // ticks
export const DAWN_TO_DUSK = 0.6; // of a day
export const LIFE_YEAR = 60; // ticks
export const ADULT = 840; // ticks

export const YEAR = 1200; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave", "hunted", "brokenIn", "barred", "missed", "pierced", "blocked", "raised", "razed", "breached", "ablaze", "marked", "unmarked", "letIn", "movedIn"];

/** What people die of, in the order of the engine. */
export const DEATHS = ["", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people", "fire"];

/** The kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
  Water: [21],
  People: [10, 11, 12, 13, 14, 15, 16, 17, 18, 40, 65],
  Animals: [19, 20, 55, 56, 57, 58],
  Homes: [25, 26, 27, 38, 39],
  Fire: [22, 62],
  Land: [23, 24, 28, 29, 30, 59, 60, 61, 63, 64],
  Weapons: [41, 42, 43, 44, 45, 46],
  Walls: [47, 48, 49, 50, 51, 52, 53, 54],
  Territory: [66, 67, 68, 69],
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
  "To stone": [12],
  Onward: [11],
  Rest: [0],
  Eat: [13],
  Drink: [14],
  Take: [15],
  Give: [16],
  Hit: [17],
  Tool: [18],
  Fire: [19],
  Farm: [20],
  Build: [21],
  Child: [22],
  Store: [23],
  Hunt: [24],
  "Break in": [25],
  Sleep: [26],
  "Make arms": [27, 28, 29],
  Shoot: [30],
  "Lay down": [31],
  Hew: [32],
  Quarry: [33],
  Milk: [34],
  Dung: [35],
  "Make bucket": [36],
  "Fill bucket": [37],
  Pour: [38],
  Tree: [39],
  Mark: [40],
  "Open door": [41],
  Wall: [42], // any job on a wall near by, see JOBS
};

/** What can be done to a wall. In the engine these acts come after all others. */
const JOBS = ["Lay", "Hang", "Raze"];
const EATS = 9; // the first act after the steps

/** The number of an act in `agents.last_action`, by its name above and its place there. Below -1 in a
 * world without it. Places to go to come first among the choices, and steps first among the acts. */
export function act(name, k = 0) {
  const last = ACTS.Wall[0];
  return (JOBS.includes(name) ? last + JOBS.indexOf(name) : (ACTS[name]?.[k] ?? -9)) - ACTS.Eat[0] + EATS;
}
