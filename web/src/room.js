// Where buildings stand, so that nothing else is drawn in their walls or under their eaves. Trees stand aside, crops
// leave a gap, people and animals go around.

import { core } from "./cores.js";
import { HALF, built } from "./house.js";
import { FRESH } from "./names.js";

const REACH = 1.6; // tiles around a building in which it is known
const [LANE, CLEARS] = [0.9, 0.24]; // tiles straight out from a door, and to both sides of its middle, where nothing may stand
const [SHIFTS, STEPS] = [0.5, 0.7]; // tiles that anything is moved aside, at most, and out of the way to a door
const EAVES = { hut: 0.62, house: [HALF + 0.17, HALF + 0.12] }; // as they are modelled
const OPEN = new Set([9, 14, 17]); // what has no door, by its number in the table of sizes: a charcoal pit, a well and a market
const NOWHERE = [];

export class Room {
  constructor(land) {
    Object.assign(this, { land, all: new Map(), squares: new Set(), known: "", version: 0, kept: new Map() });
  }

  /** After every look at the world. `standing`: see standing.js. `sites`: what is no home. */
  read(now, standing, sites) {
    const { land } = this;
    const plots = [];
    now.house.forEach((t, h) => {
      const home = now.strength[h] > 0 && !core(now, h) && standing.of(t);
      if (!home) return;
      const house = built(now, h).loads > 0.5;
      const [a, b] = house ? [EAVES.house[0] * home.goal[0], EAVES.house[1] * home.goal[2]] : [EAVES.hut * home.hut[0], EAVES.hut * home.hut[2]];
      const turned = home.way % 2 === 1;
      plots.push({ t, x: house ? home.x : home.hx, y: house ? home.y : home.hy, wide: turned ? b : a, deep: turned ? a : b, round: !house, way: home.way, door: true });
    });
    for (const { what, corner, wide, deep, way } of sites) plots.push({ t: corner, x: (corner % land.width) + wide / 2, y: ((corner / land.width) | 0) + deep / 2, wide: wide / 2, deep: deep / 2, round: false, way, door: !OPEN.has(what) });
    const known = plots.map(({ x, y, wide, deep, way, door }) => `${x} ${y} ${wide.toFixed(2)} ${deep.toFixed(2)} ${way} ${door}`).join();
    if (known === this.known) return;
    Object.assign(this, { known, version: this.version + 1 });
    this.all.clear();
    this.squares.clear();
    this.kept = new Map(); // where things stand beside a home, see food.js
    for (const plot of plots) {
      const tiles = (reach, use) => {
        for (let y = Math.floor(plot.y - plot.deep - reach); y <= plot.y + plot.deep + reach; y++)
          for (let x = Math.floor(plot.x - plot.wide - reach); x <= plot.x + plot.wide + reach; x++) if (x >= 0 && y >= 0 && x < land.width && y < land.height) use(y * land.width + x);
      };
      tiles(REACH, (t) => (this.all.has(t) ? this.all.get(t).push(plot) : this.all.set(t, [plot])));
      tiles(-0.2, (t) => this.squares.add(t));
    }
  }

  /** The buildings near a point. */
  near(x, y) {
    return this.all.get(this.land.tile(x, y)) ?? NOWHERE;
  }

  /** Tiles from a point to the eaves of the nearest building, or REACH. Under them it is less than 0. */
  far(x, y) {
    let least = REACH;
    for (const plot of this.near(x, y)) least = Math.min(least, outside(plot, x, y));
    return least;
  }

  /** The same point, or one near by that is `reach` tiles away from what stands there, if half a tile is enough for that. `foot`: how wide it is on the ground. */
  aside(x, y, reach, foot = reach) {
    for (const plot of this.near(x, y)) {
      const lacks = Math.min(SHIFTS, reach - outside(plot, x, y));
      if (lacks <= 0) continue;
      const [a, b] = [(x - plot.x) / plot.wide, (y - plot.y) / plot.deep];
      const long = Math.hypot(a, b) || 1;
      [x, y] = [x + (lacks * a) / long, y + (lacks * b) / long];
    }
    return this.clear(x, y, foot);
  }

  /** Where something that lies in the building at a point can stand outside of it: behind it, or at one of its sides. Null if there is no room. */
  behind(x, y, wide) {
    const { land } = this;
    const plot = this.near(x, y).find((one) => outside(one, x, y) < 0);
    if (!plot) return this.aside(x, y, wide);
    const [s, c] = facing(plot);
    const [across, along] = (s ? [plot.deep, plot.wide] : [plot.wide, plot.deep]).map((half) => half + wide);
    const level = land.level[land.tile(plot.x, plot.y)];
    const all = [[0, -along], [across, 0], [-across, 0]].map(([side, ahead]) => [plot.x + side * c + ahead * s, plot.y - side * s + ahead * c]);
    return all.find(([u, v]) => land.level[land.tile(u, v)] === level && land.kind[land.tile(u, v)] > FRESH && this.far(u, v) > 0.6 * wide && !this.blocks(u, v, wide)) ?? null;
  }

  /** Whether something `wide` tiles from its middle to its side would stand in the way of whoever goes in or out at a door. */
  blocks(x, y, wide) {
    return this.near(x, y).some((plot) => before(plot, x, y, wide) !== 0);
  }

  /** The same point, or one beside the way to a door if it lies on that. It stays on its terrace, and out of the water. */
  clear(x, y, wide) {
    const { land } = this;
    for (const plot of this.near(x, y)) {
      const by = before(plot, x, y, wide);
      if (!by) continue;
      const [s, c] = facing(plot);
      const other = by - Math.sign(by) * 2 * (CLEARS + wide); // on the far side
      for (const off of [by, other]) {
        const [u, v] = [x + off * c, y - off * s];
        const [t, own] = [land.tile(u, v), land.tile(x, y)];
        if (Math.abs(off) > STEPS || land.level[t] !== land.level[own] || (land.kind[t] <= FRESH && land.kind[own] > FRESH) || this.far(u, v) < 0) continue;
        [x, y] = [u, v];
        break;
      }
    }
    return [x, y];
  }
}

/** Which way the door of a building looks. */
const facing = ({ way }) => [Math.sin((way * Math.PI) / 2), Math.cos((way * Math.PI) / 2)].map(Math.round);

/** Where a point is for whoever comes out of a building: how far to the side, and how far before its front. */
export function seen(plot, x, y) {
  const [s, c] = facing(plot);
  const [u, v] = [x - plot.x, y - plot.y];
  return [u * c - v * s, u * s + v * c - (s ? plot.wide : plot.deep)];
}

/** How far something has to go to its side to be out of the way to the door of a building, or 0. */
export function before(plot, x, y, wide) {
  if (!plot.door) return 0;
  const [side, ahead] = seen(plot, x, y);
  if (ahead < -0.2 || ahead > LANE + wide || Math.abs(side) >= CLEARS + wide) return 0;
  return (side < 0 ? -1 : 1) * (CLEARS + wide) - side;
}

/** Tiles from the eaves of a building to a point. */
export function outside({ x: u, y: v, wide, deep, round }, x, y) {
  if (round) return Math.hypot(x - u, y - v) - (wide + deep) / 2;
  const [a, b] = [Math.abs(x - u) - wide, Math.abs(y - v) - deep];
  return a > 0 && b > 0 ? Math.hypot(a, b) : Math.max(a, b);
}
