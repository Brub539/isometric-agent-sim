// Words for the numbers the engine uses. The order is that of isosim/settings.py.

export const TERRAIN = ["Sea", "Fresh water", "Sand", "Grass", "Forest", "Marsh", "Rock", "Snow"];
export const [SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW] = TERRAIN.keys();
export const DEATHS = ["alive", "hunger", "old age", "thirst", "cold", "an animal", "illness", "fire", "poison", "a fight"];
export const NATURES = ["staple", "sweet", "root", "juicy", "filler", "poison", "sly poison", "healer", "meat"];
/** What the eight looks of plant are called on screen. What each one does differs from island to island. */
export const PLANTS = ["Redberry", "Bluebell", "Goldcone", "Violet cap", "Limefrond", "Coral fan", "Whitebud", "Tealpod"];
export const PLANT_COLORS = ["#e5484d", "#3b82f6", "#e9a50c", "#8b5cf6", "#84cc16", "#f97362", "#f1f5f9", "#14b8a6"];
export const ANIMALS = ["Stalker", "Chaser", "Grazer", "Boar"];
export const ACTIONS = ["Rest", ...Array(8).fill("Walk"), "Eat", "Drink", "Take", "Drop", "Give", "Hit", "Crack", "Soak", "Cook", "Light a fire", "Plant",
  "Build", "Call A", "Call B", "Call C"];
export const DOING = ["resting", ...Array(8).fill("walking"), "eating", "drinking", "picking up", "putting down", "giving", "hitting", "cracking food",
  "soaking food", "cooking", "lighting a fire", "planting", "building", "calling", "calling", "calling"];
export const GENES = ["Speech", "Upright gait", "Flexible diet", "Sociability", "Body size", "Coat", "Immunity", "Face 1", "Face 2", "Face 3", "Face 4"];
export const TEMPER = ["Hunger", "Thirst", "Cold", "Pain", "Tiredness", "Loneliness", "Nausea", "Sweet taste", "Bitter taste", "Curiosity", "Boldness to explore",
  "Eagerness to copy", "Learning rate", "Patience", "Length of credit", "Hidden units", "Speed of habits", "Speed of judgement", "Decisiveness", "Love"];
export const NEEDS = TEMPER.slice(0, 7);
export const EXPECTS = ["sweet", "bitter", "energy", "water", "pain", "moving", "kindness", "company"];
export const DAY = 400, YEAR = 1200, LIFE_YEAR = 60, ADULT = 840, SIGHT = 10;
export const PARTS = ["births", "sexes", "ageing", "genes", "social", "sun", "temperature", "thirst", "seasons", "weather", "soil", "slopes", "disease",
  "animals", "shuffled_plants", "shuffled_places", "shuffled_animals", "faces", "hidden_body", "calls", "treatments", "building"];
/** Bits of the parts named, to switch them off. */
export const bits = (...names) => names.reduce((sum, n) => sum | (1 << PARTS.indexOf(n)), 0);
