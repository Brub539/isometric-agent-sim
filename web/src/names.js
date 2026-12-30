// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 400; // ticks
export const DAWN_TO_DUSK = 0.6; // of a day
export const LIFE_YEAR = 60; // ticks
export const ADULT = 840; // ticks

export const YEAR = 1200; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave", "hunted", "brokenIn", "barred", "missed", "pierced", "blocked", "raised", "razed", "breached", "ablaze", "letIn", "movedIn"];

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
  Territory: [66, 67, 68],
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
  Eat: [13, 29],
  Drink: [14],
  Take: [15],
  Give: [16],
  Hit: [17],
  Make: [18],
  Fire: [19],
  Farm: [20],
  Build: [21],
  Child: [22],
  Store: [23],
  Hunt: [24],
  "Break in": [25],
  Sleep: [26],
  Hew: [27],
  Pour: [28],
  "Put down": [30], // a load, on a tile near by: an act after all others
};

/** The same in fewer rows, for a small screen. The act that is chosen shows by its own name. */
export const ACTS_SHORT = {
  Go: Object.keys(ACTS).filter((name) => ACTS[name].every((n) => n >= 1 && n <= 12)).flatMap((name) => ACTS[name]),
  Rest: [...ACTS.Rest, ...ACTS.Sleep],
  Eat: ACTS.Eat,
  Drink: ACTS.Drink,
  Take: ACTS.Take,
  Store: ACTS.Store,
  Farm: ACTS.Farm,
  Make: [...ACTS.Make, ...ACTS.Hew],
  Build: [...ACTS.Build, ...ACTS["Put down"]],
  Fire: [...ACTS.Fire, ...ACTS.Pour],
  Hunt: ACTS.Hunt,
  Fight: [...ACTS.Hit, ...ACTS["Break in"]],
  Give: ACTS.Give,
  Child: ACTS.Child,
};

/** Moments that people are asked about, in the order of `MOMENTS` in the engine: when, and what is counted. */
export const MOMENTS = [
  ["When hungry", "eat or go for food"],
  ["When thirsty", "drink or go for water"],
  ["When tired", "lie down to sleep"],
  ["When freezing", "make a fire, or go to one or home"],
  ["When their own child is hungry", "feed it"],
  ["When a stranger is hungry", "give food"],
  ["When a stranger has food and they are hungry", "strike"],
  ["When a stranger is armed", "strike"],
  ["When there is prey, with a spear", "hunt"],
  ["When winter is coming", "gather food or store it"],
  ["When night falls in the cold", "build a home"],
  ["When tired, away from home", "go home"],
  ["When badly hurt", "rest or sleep"],
];

const EATS = 9; // the first act after the steps

/** The number of an act in `agents.last_action`, by its name above. Places to go to come first among the choices, and steps first among the acts. */
export function act(name) {
  return ACTS[name][0] - ACTS.Eat[0] + EATS;
}
