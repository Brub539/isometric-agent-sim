// The development map as it grows: the village in the middle, and around it branches with a place for each thing that it can
// come to, by the numbers of the engine's table (constants/advances.rs). A place stands `after` another only if the table says
// that it needs that one: a test holds every one of them against it, and the page stops if a row of the table has no place.

/** `at`: where the branch lies around the village, across and up, in tiles of the picture. In `on` the first is what the place is
 * about, and the others work there. */
export const BRANCHES = [
  { name: "Village", at: [0, 0], steps: [{ on: [11, 36] }, { on: [17, 44], after: [11] }, { on: [20], after: [17] }, { on: [21], after: [17] }, { on: [22, 46], after: [20, 21] }] },
  { name: "Food", at: [-2.75, 7.95], steps: [{ on: [2, 33] }, { on: [5, 48], after: [2] }, { on: [47], after: [2] }, { on: [4, 39] }, { on: [26, 57], after: [4] }, { on: [34] }, { on: [55] }] },
  { name: "Homes", at: [2.75, 7.95], steps: [{ on: [0, 30] }, { on: [1, 31], after: [0] }, { on: [37], after: [0] }] },
  { name: "Supplies", at: [4.05, 2.85], steps: [{ on: [3] }, { on: [18, 45], after: [3] }, { on: [12, 35] }, { on: [24], after: [12] }, { on: [25, 56], after: [12] }, { on: [59] }] },
  { name: "Crafts", at: [4.05, -3.15], steps: [{ on: [42, 43] }, { on: [19, 49] }] },
  { name: "Iron", at: [2.75, -8.15], steps: [{ on: [7, 38] }, { on: [13] }, { on: [14, 32] }] },
  { name: "Safety", at: [-2.75, -8.15], steps: [{ on: [8, 50] }, { on: [9, 52] }, { on: [16, 41] }, { on: [15, 51] }, { on: [28], after: [15] }] },
  { name: "Health", at: [-4.05, -3.15], steps: [{ on: [10, 60] }, { on: [23] }, { on: [54] }] },
  { name: "Beyond", at: [-4.05, 2.85], steps: [{ on: [6, 40] }, { on: [27, 53] }, { on: [29, 58] }] },
];

/** Where each row of the table is: its branch and its place there. */
export const PLACES = [];
BRANCHES.forEach(({ steps }, b) => steps.forEach((step, s) => step.on.forEach((k) => (PLACES[k] = { b, s, step }))));
