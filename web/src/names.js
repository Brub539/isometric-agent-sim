// Names and measures shared with the engine.

export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = Array(8).keys();
export const DAY = 800; // ticks
export const DAWN_TO_DUSK = 0.6; // of a day
export const LIFE_YEAR = 120; // ticks
export const ADULT = 1680; // ticks

export const YEAR = 4800; // ticks
export const SEASONS = ["Spring", "Summer", "Autumn", "Winter"];

/** What happens between people, in the order of the engine. */
export const EVENTS = ["built", "ruined", "inherited", "taken", "stole", "struck", "robbed", "raided", "drivenOut", "gave", "hunted", "brokenIn", "barred", "missed", "pierced", "blocked", "raised", "razed", "breached", "ablaze", "letIn", "movedIn", "buried", "dugUp", "lifted", "sneaked", "forged", "dug", "heaped", "propped", "pilfered", "dedicated", "offered", "earned", "posted", "unposted", "launched", "refitted", "sank", "fell", "laddered", "poached", "poured", "handedOn", "setDown", "delved", "hauled", "cavedIn", "flooded", "bound", "learnt", "parted", "died", "wrapped", "interred", "laidToRest", "fellIll", "setAside", "shook", "slid", "erupted", "coreBuilt", "charred", "hornFound", "alarm", "herded", "slaughtered", "taught", "driven", "charged"];

/** The animals, in the order of KIND_NAMES in the engine: one, and many. Each of the last but cattle eats the next. */
export const [WOLF, CATTLE, BOAR, SNAKE] = Array(4).keys();
export const ANIMALS = [["Wolf", "Wolves"], ["Cow", "Cattle"], ["Boar", "Boars"], ["Snake", "Snakes"]];

/** What people die of, in the order of the engine. */
export const DEATHS = ["", "hunger", "age", "thirst", "cold", "animals", "illness", "poison", "people", "fire", "drowning", "disease", "a fall", "the mine", "falling stones"];

/** The kinds of input a brain gets, and which of its numbers for one place belong to each. */
export const SENSES = {
  Food: [0, 1, 2, 3, 4, 5, 6, 7, 8, 9],
  Water: [21, 79],
  People: [10, 11, 12, 13, 14, 15, 16, 17, 18, 40, 65, 84, 85, 86, 87, 88, 89, 90, 91],
  Struck: [70, 71],
  Crying: [72],
  Animals: [19, 20, 55, 56, 57, 58, 69, 143, 144],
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
  Boats: [110, 111, 112, 113, 114],
  Mines: [115, 116, 117, 118, 119, 120, 121],
  Standing: [122, 123, 124, 125, 126],
  Trade: [127, 128, 129],
  "The dead": [130, 131, 132, 133],
  "Village buildings": [134, 135, 136, 137, 138, 139, 140, 141, 142],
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
  ["Bring water", "Brings water"],
  ["Handiwork", "Works with its hands"],
  ["Take apart", "Takes a wall apart"],
  ["Stand guard", "Stands guard"],
  ["Carry goods", "Carries goods"],
  ["Bring stone", "Brings stone"],
  ["Bring ore", "Brings ore"],
  ["Fetch its due", "Fetches its due from the store"],
  ["Plant trees", "Plants trees"],
  ["Go along", "Goes along with somebody"],
  ["Mark the land", "Marks its land"],
  ["Build a boat", "Builds a boat"],
  ["Load a boat", "Loads a boat"],
  ["Unload a boat", "Unloads a boat"],
  ["Go by boat", "Goes by boat"],
  ["Put out a fire", "Puts out a fire"],
  ["Go fishing", "Goes fishing"],
  ["Mine", "Goes for ore"],
  ["Prop up", "Props up a tunnel"],
  ["Lay rails", "Lays rails"],
  ["Bury the dead", "Buries somebody in bare ground"],
  ["Bury in an animal", "Buries somebody in an animal's body"],
  ["Carry a body off", "Carries a body away from the homes"],
  ["Raise a village building", "Works on a building for the village"],
  ["Burn charcoal", "Burns charcoal"],
  ["Sound the alarm", "Sounds the alarm"],
  ["Log drum", "Makes a log drum"],
  ["Make a pen", "Builds a pen"],
  ["Bring an animal", "Brings an animal home"],
  ["Keep animals", "Looks after the animals"],
  ["Slaughter", "Slaughters an animal"],
  ["Teach an ox", "Gets an ox ready for work"],
  ["Drive a herd", "Drives a herd with others"],
];
export const goal = (name) => GOALS.findIndex(([own]) => own === name);

/** The trades, by the numbers of the engine, how many there are of each person's skills, and from which on one is a master. */
export const TRADES = ["builder", "mason", "smith", "farmer", "hunter", "carrier", "steward", "miner", "guard", "maintainer", "healer", "cook", "water carrier", "gravedigger", "herder"];
/** What person i is at, as one says it. */
export const doing = ({ aim, trade }, i) => (TRADES[trade?.[i]] === "healer" && aim[i] === goal("Keep company") ? "Looks after the sick" : GOALS[aim[i]]?.[1]);
export const MASTER = 0.7;
/** Who plans for a village, what it can open, what of its troubles a choice is for, and what its people have to know for each level:
 * the same as in constants/planners.rs. */
export const PLANNERS = ["Head planner", "Food planner", "Storekeeper", "Building planner", "Craft planner", "Watch leader", "Health planner", "Explorer"];
/** The stages of a village, in the order of the engine's table (constants/rise.rs). */
export const GROWN_TO = ["Camp", "Hamlet", "Village", "Large village", "Town", "City"];
export const OPENINGS = ["Granary", "Ironworks", "Mine", "Watchtower", "Oxen", "Stone houses", "Cooking pots", "Healer", "Herbs at home", "Dunged fields", "Watered fields", "Ditches", "Storeroom", "Workshop", "Tracks", "Guards", "Hall in stone", "Stewards' room", "Cellar", "Vault", "Sleeping loft", "Protected fields"];
/** The level of each of them, what a step of each level costs in points, and how far a village has grown, with the most steps that it can have then. */
export const LEVELS = [1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 2, 3, 2, 2, 2, 2, 2, 1, 2, 3, 1, 4];
export const PRICES = [25, 50, 80, 120];
export const STEPS_AT_MOST = [1, 2, 4, 5, 6, 7];
/** Rooms beside its hall and steps that work which a village has to have for each size, as well as enough people. */
export const ROOMS_FOR = [0, 0, 0, 1, 2, 2];
export const FILLED_FOR = [0, 0, 1, 2, 3, 3];
/** Which planner each thing is asked by that somebody can be called for: the openings, and then the builders and the carriers. */
export const ASKED_BY = [2, 4, 7, 5, 1, 3, 6, 6, 6, 1, 1, 1, 2, 4, 7, 5, 3, 0, 2, 5, 3, 1, 3, 2];
export const TROUBLES = ["people go hungry", "the store is empty", "food spoils", "the fields take all their time", "their tools are blunt", "they were robbed", "hunters come close", "fires broke out", "their roofs are bad", "people fall ill"];
export const KNOWS_FOR = [0, 35, 50, 65, 80, 100, 120, 140, 160];
/** The goods, by the numbers of the engine. */
export const GOODS = ["food", "wood", "stone", "ore", "earth", "salt", "bait", "rods", "coal", "copper", "gold", "barrels", "clay", "flint", "rich iron", "gems", "blades", "points", "weapons"];

/** What somebody does on the way to a goal, in the order of the engine. */
export const STEPS = ["", "on the way", "fetching wood", "fetching stone", "fetching ore", "fetching food", "at work", "lighting a fire", "sharpening the tool", "", "carrying it there", "fetching salt", "rowing", "letting the wind do it", "holding a rod", "making a rod", "digging for bait", "cutting up the catch", "cutting a hole in the ice", "breaking rock", "below ground", "setting props", "laying rails", "leading an animal", "fetching the ox", "plowing", "loading the sledge", "looking for the herd", "pushing the herd on", "holding the gate", "taking their place", "waiting for the others", "striking", "holding the shield up", "getting out of the way", "helping another", "going after it", "breaking off", "packing food and water"];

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
  Tend: kinds("Tend plants", "Teach an ox"),
  People: kinds("Keep company", "Go along", "Feed someone", "Court"),
  Explore: kinds("Explore"),
  Hunt: kinds("Hunt"),
  Animals: kinds("Make a pen", "Bring an animal", "Keep animals", "Slaughter"),
  Fight: kinds("Attack", "Raid", "Take apart"),
  Fire: kinds("Light a fire", "Firewood", "Bring water", "Put out a fire"),
  Build: kinds("Build a home", "Set stone", "Raise a wall", "Mark the land", "Raise a village building"),
  Make: kinds("Stone tool", "Iron edge", "Barrel", "Spear", "Bow", "Handiwork", "Burn charcoal", "Log drum"),
  Mine: kinds("Mine", "Prop up", "Lay rails"),
  Village: kinds("Stand guard", "Sound the alarm", "Carry goods", "Bring stone", "Bring ore", "Fetch its due", "Plant trees"),
  Boats: kinds("Build a boat", "Load a boat", "Unload a boat", "Go by boat", "Go fishing"),
  "The dead": kinds("Bury the dead", "Bury in an animal", "Carry a body off"),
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
const ACTS = ["Eat", "Drink", "Take", "Give", "Hit", "Make", "Fire", "Farm", "Build", "Child", "Store", "Hunt", "Break in", "Sleep", "Hew", "Pour", "Eat held", "Dig", "Set down", "Put down", "Prop", "Plant", "Board", "Step out", "Row", "Work on a boat", "Stow", "Unstow", "Bail", "Cask", "Lift", "Wrap", "Inter", "", "", "Sound", "", "", "Hold a rod", "Cut fish", "Dig for bait", "Make a rod", "Cut a hole", "Cut", "Go below", "Shore", "Rail", "Handle"];
export function act(name) {
  return 9 + ACTS.indexOf(name);
}
export const PROP = act("Prop"); // sets a load into the ground as a pillar
export const SET_BUCKET = 42; // sets a bucket down, or takes one up
export const PASS_BUCKET = 43; // hands it to somebody at the same fire
export const SET_RAIL = 57; // sets a piece of the fence of a pen
export const ROPES = 58; // puts an animal on a rope, or lets it go
export const MOW = 59; // cuts grass for hay, or rakes up straw
export const STACK_HAY = 60; // puts hay down where the animals are
export const PACK_UP = 61; // puts food and water into its pack

/** Parts of the year from which and until which grain stands ripe, as in the engine, and how ripe it is at a tick. */
const [RIPE_FROM, RIPE_TO] = [0.345, 0.58];
export const ripeness = (tick) => {
  const year = (tick % YEAR) / YEAR;
  return year < RIPE_TO ? Math.min(1, year / RIPE_FROM) : 1;
};
