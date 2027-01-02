// The development map as it grows: the village in the middle, and around it branches with a place for each thing that it can
// come to, by the numbers of the engine's table (constants/advances.rs). A place stands `after` another only if the table says
// that it needs that one: a test holds every one of them against it, and the page stops if a row of the table has no place.

/** `at`: where the branch lies around the village, across and up, in tiles of the picture. In `on` the first is what the place is
 * about, and the others work there. */
export const BRANCHES = [
  { name: "Village", at: [0, 0], steps: [{ on: [11, 36] }, { on: [17, 44], after: [11] }, { on: [69], after: [17] }, { on: [71], after: [17] }, { on: [21], after: [17] }, { on: [20], after: [69] }, { on: [70], after: [20] }, { on: [22, 46], after: [20] }] },
  { name: "Food", at: [-2.75, 7.95], steps: [{ on: [2, 33] }, { on: [5, 48], after: [2] }, { on: [47], after: [2] }, { on: [4, 39] }, { on: [26, 57], after: [4] }, { on: [34] }, { on: [55] }, { on: [63] }, { on: [64], after: [63] }, { on: [65], after: [64] }, { on: [72], after: [65] }] },
  { name: "Homes", at: [2.75, 7.95], steps: [{ on: [0, 30] }, { on: [1, 31], after: [0] }, { on: [37], after: [0] }, { on: [68], after: [1] }] },
  { name: "Supplies", at: [4.05, 2.85], steps: [{ on: [3] }, { on: [12, 35] }, { on: [18, 45], after: [12] }, { on: [24], after: [12] }, { on: [25, 56], after: [12] }, { on: [59] }] },
  { name: "Crafts", at: [4.05, -3.15], steps: [{ on: [42, 43] }, { on: [19, 49] }] },
  { name: "Iron", at: [2.75, -8.15], steps: [{ on: [7, 38] }, { on: [66], after: [7] }, { on: [13] }, { on: [14, 32] }] },
  { name: "Safety", at: [-2.75, -8.15], steps: [{ on: [8, 50] }, { on: [9, 52] }, { on: [16, 41] }, { on: [15, 51] }, { on: [67], after: [15] }, { on: [28], after: [15] }] },
  { name: "Health", at: [-4.05, -3.15], steps: [{ on: [10, 60] }, { on: [23] }, { on: [61] }, { on: [54] }, { on: [62], after: [54] }] },
  { name: "Beyond", at: [-4.05, 2.85], steps: [{ on: [6, 40] }, { on: [27, 53] }, { on: [29, 58] }] },
];

/** What a village can choose, as in the engine's constants/planners.rs, in the order of OPENINGS in names.js: the rows that each
 * choice opens, the choices that come before it, and from which size of a village on it can be had, from 0. Those that open no
 * row of the table have one of their own behind the others, see MORE in advances.js. */
export const WAYS = [
  [[12], [], 1],
  [[13, 14, 32], [], 2],
  [[7, 38], [], 2],
  [[15, 41], [], 1],
  [[5, 39], [], 1],
  [[1, 31], [], 1],
  [[61], [], 0],
  [[54], [], 2],
  [[62], [7], 2],
  [[63], [], 1],
  [[64], [9], 2],
  [[65], [10], 2],
  [[18], [0], 1],
  [[19], [1], 2],
  [[66], [2], 3],
  [[67], [3], 2],
  [[68], [5], 3],
  [[69], [], 1],
  [[20], [17], 2],
  [[70], [18], 3],
  [[71], [], 1],
  [[72], [11], 3],
].map(([opens, after, from]) => ({ opens, after, from }));
/** The choice that opens row k, or -1. */
export const wayOf = (k) => WAYS.findIndex(({ opens }) => opens.includes(k));

/** Where each row of the table is: its branch and its place there. */
export const PLACES = [];
BRANCHES.forEach(({ steps }, b) => steps.forEach((step, s) => step.on.forEach((k) => (PLACES[k] = { b, s, step }))));
