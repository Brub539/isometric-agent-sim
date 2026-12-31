// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 800; // ticks
export const DAWN_TO_DUSK = 0.6; // of a day
export const LIFE_YEAR = 120; // ticks
export const ADULT = 1680; // ticks

export const YEAR = 4800; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave", "hunted", "brokenIn", "barred", "missed", "pierced", "blocked", "raised", "razed", "breached", "ablaze", "letIn", "movedIn", "buried", "dugUp", "lifted", "sneaked", "forged", "dug", "heaped", "propped", "pilfered", "dedicated"];

/** What people die of, in the order of the engine. */
export const DEATHS = ["", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people", "fire"];

/** The kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
  Water: [21, 79],
  People: [10, 11, 12, 13, 14, 15, 16, 17, 18, 40, 65],
  Struck: [70, 71],
  Crying: [72],
  Animals: [19, 20, 55, 56, 57, 58, 69],
  Homes: [25, 26, 27, 38, 39, 75],
  Fire: [22, 62],
  Land: [23, 24, 28, 29, 30, 59, 60, 61, 63, 64, 73, 74, 76, 77, 78, 80],
  Weapons: [41, 42, 43, 44, 45, 46],
  Walls: [47, 48, 49, 50, 51, 52, 53, 54, 81],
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
  "To child": [13],
  "To animal": [8],
  "To fire": [9],
  "To stone": [12],
  "To iron": [14],
  Onward: [11],
  Rest: [0],
  Eat: [15, 31],
  Drink: [16],
  Take: [17],
  Give: [18],
  Hit: [19],
  Make: [20],
  Fire: [21],
  Farm: [22],
  Build: [23],
  Child: [24],
  Store: [25],
  Hunt: [26],
  "Break in": [27],
  Sleep: [28],
  Hew: [29],
  Pour: [30],
  Dig: [32],
  "Put down": [33], // a load, on a tile near by: an act after all others
};

/** The same in fewer rows, for a small screen. The act that is chosen shows by its own name. */
export const ACTS_SHORT = {
  Go: Object.keys(ACTS).filter((name) => ACTS[name].every((n) => n >= 1 && n <= 14)).flatMap((name) => ACTS[name]),
  Rest: [...ACTS.Rest, ...ACTS.Sleep],
  Eat: ACTS.Eat,
  Drink: ACTS.Drink,
  Take: ACTS.Take,
  Store: ACTS.Store,
  Farm: ACTS.Farm,
  Make: [...ACTS.Make, ...ACTS.Hew, ...ACTS.Dig],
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
  ["When there is prey and they are hungry", "hunt"],
  ["When winter has begun", "gather food or store it"],
  ["When night falls in the cold", "build a home"],
  ["When tired, away from home", "go home"],
  ["When badly hurt", "rest or sleep"],
];

const EATS = 9; // the first act after the steps

/** The number of an act in `agents.last_action`, by its name above. Places to go to come first among the choices, and steps first among the acts. */
export function act(name) {
  return ACTS[name][0] - ACTS.Eat[0] + EATS;
}

/** Setting a load into the ground as a pillar: the last act of all. */
export const PROP = act("Put down") + 1;
