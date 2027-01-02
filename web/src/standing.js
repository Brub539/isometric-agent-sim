// How a home stands on its squares of the grid. The engine says which squares those are and which way the door
// looks; here the shape is fitted into them, so that nothing reaches over their edge.

import { HOUSE_SPAN, HUT_SPAN } from "./house.js";
import { SWITCHES } from "./switches.js";

const MOVES = 2; // how fast a home finds its new size, times a second
const SPARE = 0.97; // of its squares: what a building fills
const HIGH = [0.78, 1.3]; // how much lower and higher a home may get by its size
const CORNERS = 0.9; // of the way from the middle of a home to its corners: where its flag stands, clear of the eaves

/** The squares of a building: the one with the least x and y, and how many along x and y. */
export const squares = ({ corner, wide, deep }, width) =>
  Array.from({ length: wide * deep }, (_, k) => corner + (k % wide) + ((k / wide) | 0) * width);

/** How many squares across and deep, as seen from before the door. */
const seen = ({ wide, deep, way }) => (way % 2 ? [deep, wide] : [wide, deep]);

/** By how much a shape that is `span` tiles across and deep is drawn out to fill so many squares. */
function stretch([across, deep], span) {
  const [x, z] = [(SPARE * across) / span[0], (SPARE * deep) / span[1]];
  return [x, Math.min(HIGH[1], Math.max(HIGH[0], Math.sqrt(x * z))), z];
}

export class Standing {
  constructor(land) {
    /** By the tile of a home: its squares, and how large it is drawn at this moment, as a hut and as a house. */
    Object.assign(this, { land, all: new Map() });
  }

  /** After every tick. `sizes`: squares across and deep for each building, see `grid.js`. */
  read(now, sizes) {
    const { width } = this.land;
    const homes = new Set();
    now.house.forEach((t, h) => {
      if (now.strength[h] <= 0) return;
      homes.add(t);
      const plot = now.corner ? { corner: now.corner[h], wide: now.wide[h], deep: now.deep[h], way: now.way[h] } : { corner: t, wide: 1, deep: 1, way: this.land.downhill(t) / (Math.PI / 2) };
      const known = this.all.get(t);
      if (known && ["corner", "wide", "deep", "way"].every((name) => known[name] === plot[name])) return;
      const [x, y] = [(plot.corner % width) + plot.wide / 2, ((plot.corner / width) | 0) + plot.deep / 2];
      // The hut inside of a house that is going up stays as large as it was, in the middle of its walls.
      const [across, deep] = seen(plot).map((n, k) => Math.min(n, sizes?.hut[k] ?? 1));
      const hut = stretch([across, deep], HUT_SPAN);
      const house = stretch(seen(plot), HOUSE_SPAN);
      const [hx, hy] = SWITCHES.insides ? [known?.hx ?? x, known?.hy ?? y] : across * deep === 1 ? this.land.centre(t) : [x, y];
      this.all.set(t, { ...plot, x, y, hx, hy, hut, goal: house, house: known?.house ?? house, squares: squares(plot, width) });
    });
    for (const t of this.all.keys()) if (!homes.has(t)) this.all.delete(t);
    // The land knows who stands on it: their doors, and the ground that is level under them.
    this.land.stands = this.all;
  }

  step(dt) {
    const ease = 1 - Math.exp(-dt * MOVES);
    for (const home of this.all.values()) {
      home.house = home.house.map((v, k) => v + (home.goal[k] - v) * ease);
      if (SWITCHES.insides) [home.hx, home.hy] = [home.hx + (home.x - home.hx) * ease, home.hy + (home.y - home.hy) * ease];
    }
  }

  /** The home on tile t, or null. */
  of(t) {
    return this.all.get(t) ?? null;
  }

  /** Where the flag of a store stands: at the corner behind it, as one looks at the island at first. */
  corner(t) {
    const home = this.all.get(t);
    if (!home) return this.land.centre(t);
    return [home.x - (CORNERS * home.wide) / 2, home.y - (CORNERS * home.deep) / 2];
  }
}
