// The grid as the page speaks of it: the buildings by their numbers in the engine's table of sizes (constants/sizes.rs),
// and why one cannot stand somewhere, in words. What is free and what is not is up to the engine.

/** Names in the order of the table, what each is for, and the sizes offered besides what it took before and the chosen one. */
export const BUILDINGS = [
  ["Windbreak", "A screen of branches for the first nights", [[1, 1], [2, 1]]],
  ["Hut", "Where most families live today", [[1, 1], [2, 1], [2, 2]]],
  ["House", "Log or stone, built around the hut and out from it", [[1, 1], [2, 1], [2, 2], [3, 2]]],
  ["Wall", "Fence, palisade or stone. Pieces join side by side", [[1, 1]]],
  ["Tower", "The strong corner of a wall", [[1, 1], [2, 2]]],
  ["Field", "Beds of crops, sown square by square", [[1, 1], [2, 2], [3, 2], [3, 3], [4, 3]]],
  ["Village center", "Gives out work, and decides how many homes there can be. It grows part by part", [[6, 4]]],
  ["Granary", "The store of the village: food hardly rots in it", [[1, 1], [2, 1], [2, 2], [3, 2]]],
  ["Workshop", "Tools, bows, barrels, and hides stretched to dry", [[1, 1], [2, 2], [3, 2], [3, 3]]],
  ["Charcoal pit", "Turns wood into charcoal for the smithy", [[1, 1], [2, 2]]],
  ["Smithy", "Good iron blades and points, with charcoal", [[1, 1], [2, 1], [2, 2], [3, 2]]],
  ["Watchtower", "Whoever stands on it sees far, and warns the village with a horn or a drum", [[1, 1], [2, 2]]],
  ["Smokehouse", "Smokes meat and fish for the winter", [[1, 1], [2, 1]]],
  ["Stable", "A roof and a pen for oxen", [[2, 2], [3, 2], [3, 3], [4, 3]]],
  ["Well", "Water inside the walls", [[1, 1]]],
  ["Mill", "Grinds grain. One side has to touch a stream", [[2, 2], [2, 3], [3, 2]]],
  ["Outpost", "Shelter for a guard at the edge of the land", [[1, 1], [2, 2]]],
  ["Market", "Stalls, where villages trade", [[2, 2], [3, 2], [4, 3], [5, 4]]],
  ["Burial mound", "For the dead, away from the homes", [[1, 1], [2, 2]]],
].map(([name, use, sizes]) => ({ name, use, sizes }));
export const [WALL, FIELD, PLANNED] = [3, 5, 6];
const WORDY = 9; // numbers for each building in what the engine tells of the table

/** What the engine tells of its table, by names. */
export function table(numbers) {
  return BUILDINGS.map((building, k) => {
    const [a, b, c, d, across, deep, firm, door, apart] = numbers.slice(k * WORDY, (k + 1) * WORDY);
    return { ...building, before: a ? [a, b] : null, chosen: [c, d], size: [across, deep], firm, door: door > 0, apart };
  });
}

export const by = ([across, deep]) => `${across} by ${deep}`;
/** A size in words. */
export const large = (size) => (size[0] * size[1] === 1 ? "1 square" : `${by(size)} squares`);

const [FREE, SOFT] = [0, 4];
/** What stands in the way, by the numbers of the engine. `what`: the building, `its`: how it is spoken of. */
const REASONS = [
  () => "",
  () => "The island ends here.",
  () => "Open water. Set pillars there first, then it carries a building.",
  () => "Too cold: nobody builds on snow.",
  ({ firm }, had) => {
    const pillars = Math.ceil((firm - had) / 4);
    return `Too soft. Of the 16 small squares there, ${had} are firm and it takes ${firm}. ${pillars === 1 ? "One pillar" : `${pillars} pillars`} would do.`;
  },
  () => "A home stands there.",
  () => "A wall stands there.",
  () => "Another building stands there.",
  () => "That is a field.",
  () => "A fire burns there.",
  () => "Things lie there. They have to be cleared away first.",
  () => "That is the free square before somebody's door.",
  () => "The ground is not level there. Dig or raise it first.",
  ({ apart }) => (apart ? `Too near a roof: because of fire it keeps ${apart} ${apart > 1 ? "squares" : "square"} away.` : "Too near something that burns."),
  () => "Its door would open onto water, a wall or a neighbor. Try turning it.",
  () => "One side has to touch a stream.",
  () => "The dead lie there, or that ground is set aside for them.",
  () => "That is a lane, or ground that the village keeps for something else.",
];

/** The answer of the engine about one place, by names: see `World::judge`. */
export function judged([why, tile, firm, needs, family, x, y, wide, deep, way], width) {
  return { why, tile, firm, needs, family, x, y, wide, deep, way, corner: y * width + x, fits: why === FREE };
}

/** The same in words. `turned`: the door was asked to look a certain way. */
export function say(building, place) {
  const { name, size } = building;
  if (!place.fits) return `No ${name.toLowerCase()} here. ${REASONS[place.why](building, place.firm)}`;
  const held = place.family >= 0 ? " A family holds this land." : "";
  return `A ${name.toLowerCase()} fits: ${large(size)}, all free${building.firm ? " and firm" : ""}.${building.door ? " Dots mark the way to its door." : ""}${held}`;
}

/** What the picture of the squares holds for each: its state, two bytes for its soft patches, and a mark. */
export const STATES = { none: 0, fits: 1, room: 2, taken: 3, unfit: 4, plot: 5 };
export const MARKS = { none: 0, good: 1, bad: 2, door: 3 };
const TAKEN = new Set([5, 6, 7, 8, 9, 10, 11, 16]); // reasons that have to do with what is there, not with the ground

/** Four bytes for each square, from what the engine says about all of them for one building. */
export function painted(numbers) {
  const out = new Uint8Array(numbers.length * 4);
  numbers.forEach((n, t) => {
    const [why, fits, soft] = [n & 31, (n >> 5) & 1, n >> 6];
    out[4 * t] = why === FREE ? (fits ? STATES.fits : STATES.room) : TAKEN.has(why) ? STATES.taken : STATES.unfit;
    [out[4 * t + 1], out[4 * t + 2]] = why === SOFT || why === FREE ? [soft & 255, soft >> 8] : [0, 0];
  });
  return out;
}

const OUT = [[0, 1], [1, 0], [0, -1], [-1, 0]];
/** Marks the squares of a plot, and those before its door, in such a picture. */
export function mark(picture, { x, y, wide, deep, way }, width, how, door) {
  const height = picture.length / 4 / width;
  const put = (u, v, mark) => u >= 0 && v >= 0 && u < width && v < height && (picture[4 * (v * width + u) + 3] = mark);
  for (let v = y; v < y + deep; v++) for (let u = x; u < x + wide; u++) put(u, v, how);
  if (!door) return;
  const [dx, dy] = OUT[way];
  for (let v = y; v < y + deep; v++)
    for (let u = x; u < x + wide; u++) {
      const [a, b] = [u + dx, v + dy];
      if (a < x || b < y || a >= x + wide || b >= y + deep) put(a, b, MARKS.door);
    }
}
