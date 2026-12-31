// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 800; // ticks
export const DAWN_TO_DUSK = 0.6; // of a day
export const LIFE_YEAR = 120; // ticks
export const ADULT = 1680; // ticks

export const YEAR = 4800; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave", "hunted", "brokenIn", "barred", "missed", "pierced", "blocked", "raised", "razed", "breached", "ablaze", "letIn", "movedIn", "buried", "dugUp", "lifted", "sneaked", "forged", "dug", "heaped", "propped", "pilfered", "dedicated", "offered", "earned", "posted", "unposted", "fell", "laddered", "poached"];

/** What people die of, in the order of the engine. */
export const DEATHS = ["", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people", "fire", "drowning", "disease", "a fall"];

/** The kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
  Water: [21, 79],
  People: [10, 11, 12, 13, 14, 15, 16, 17, 18, 40, 65, 84, 85, 86, 87, 88, 89, 90, 91],
  Struck: [70, 71],
  Crying: [72],
  Animals: [19, 20, 55, 56, 57, 58, 69],
  Homes: [25, 26, 27, 38, 39, 75],
  Fire: [22, 62],
  Land: [23, 24, 28, 29, 30, 59, 60, 61, 63, 64, 73, 74, 76, 77, 78, 80],
  Weapons: [41, 42, 43, 44, 45, 46],
  Walls: [47, 48, 49, 50, 51, 52, 53, 54, 81],
  Territory: [66, 67, 68, 104, 105, 106, 107],
  Near: [31, 32],
  Recalled: [33, 34, 35, 36, 37],
  Loads: [92, 93, 94],
  Begun: [82, 83, 95],
  Village: [96, 97, 98, 99, 100],
  Pay: [101, 102, 103],
  Harvest: [108, 109],
};

/** What people can set out to do, by the numbers of the engine: its name, and what it reads like for somebody
 * who is at it. */
export const GOALS = [
  ["Rest", "Rests"],
  ["Sleep", "Goes to sleep"],
  ["Drink", "Goes to drink"],
  ["Eat", "Goes to eat"],
  ["Gather food", "Gathers food"],
  ["Put things by", "Puts things by"],
  ["Feed someone", "Brings somebody food"],
  ["Keep company", "Keeps somebody company"],
  ["Court", "Courts"],
  ["Explore", "Explores"],
  ["Attack", "Goes for somebody"],
  ["Raid", "Raids a home"],
  ["Hunt", "Hunts"],
  ["Light a fire", "Makes a fire"],
  ["Firewood", "Stacks firewood"],
  ["Tend plants", "Tends plants"],
  ["Build a home", "Builds a home"],
  ["Set stone", "Builds with stone"],
  ["Raise a wall", "Raises a wall"],
  ["Stone tool", "Makes a stone tool"],
  ["Iron edge", "Makes an iron edge"],
  ["Barrel", "Makes a barrel"],
  ["Spear", "Makes a spear"],
  ["Bow", "Makes a bow"],
  ["Pick up", "Picks things up"],
  ["Pour water", "Pours water"],
  ["Handiwork", "Works with its hands"],
  ["Take apart", "Takes a wall apart"],
  ["Stand guard", "Stands guard"],
  ["Bring wood", "Brings wood"],
  ["Bring stone", "Brings stone"],
  ["Bring ore", "Brings ore"],
  ["Fetch its due", "Fetches its due from the store"],
  ["Plant trees", "Plants trees"],
  ["Go along", "Goes along with somebody"],
  ["Mark the land", "Marks its land"],
];
export const goal = (name) => GOALS.findIndex(([own]) => own === name);

/** What somebody does on the way to a goal, in the order of the engine. */
export const STEPS = ["", "on the way", "fetching wood", "fetching stone", "fetching ore", "fetching food", "at work", "lighting a fire", "sharpening the tool", "", "carrying it there"];

/** The rows of the picture of a brain: a name, and the goals that belong to it. The last row, to go on, comes after all goals. */
export const CHOICES = Object.fromEntries([...GOALS.map(([name], k) => [name, [k]]), ["Go on", [GOALS.length]]]);

const kinds = (...names) => names.map(goal);
/** The same in fewer rows, for a small screen. The one that is chosen shows by its own name. */
export const CHOICES_SHORT = {
  "Go on": [GOALS.length],
  Rest: kinds("Rest", "Sleep"),
  Eat: kinds("Eat"),
  Drink: kinds("Drink"),
  Gather: kinds("Gather food", "Pick up", "Put things by"),
  Tend: kinds("Tend plants"),
  People: kinds("Keep company", "Go along", "Feed someone", "Court"),
  Explore: kinds("Explore"),
  Hunt: kinds("Hunt"),
  Fight: kinds("Attack", "Raid", "Take apart"),
  Fire: kinds("Light a fire", "Firewood", "Pour water"),
  Build: kinds("Build a home", "Set stone", "Raise a wall", "Mark the land"),
  Make: kinds("Stone tool", "Iron edge", "Barrel", "Spear", "Bow", "Handiwork"),
  Village: kinds("Stand guard", "Bring wood", "Bring stone", "Bring ore", "Fetch its due", "Plant trees"),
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

/** What a body does in one tick, by the number in `agents.last_action`. The steps in eight directions come before. */
const ACTS = ["Eat", "Drink", "Take", "Give", "Hit", "Make", "Fire", "Farm", "Build", "Child", "Store", "Hunt", "Break in", "Sleep", "Hew", "Pour", "Eat held", "Dig", "Set down", "Put down", "Prop", "Plant"];
export function act(name) {
  return 9 + ACTS.indexOf(name);
}
export const PROP = act("Prop"); // sets a load into the ground as a pillar

/** Parts of the year from which and until which grain stands ripe, as in the engine, and how ripe it is at a tick. */
const [RIPE_FROM, RIPE_TO] = [0.345, 0.58];
export const ripeness = (tick) => {
  const year = (tick % YEAR) / YEAR;
  return year < RIPE_TO ? Math.min(1, year / RIPE_FROM) : 1;
};
