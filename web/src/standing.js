// How a home stands on its tile: large in the open, drawn in where others stand right beside it, and a
// little back where something grows on the same tile, which then has a small garden before the door.

const SNUG = 0.8; // size of a home whose walls just reach those of its neighbours
const WITH_GARDEN = 0.68; // and of one that leaves room for a plant
const BACK = 0.14; // tiles that it stands back then
const GARDEN = [[-0.32, 0.4], [0.3, 0.42], [-0.12, 0.47]]; // where it stands: beside the door and before the wall
const GROWN = 0.15; // biomass from which a plant takes room
const MOVES = 2; // how fast a home finds its new size, times a second
const AROUND = [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dx) => [dx, dy])).filter(([dx, dy]) => dx || dy);

export class Standing {
  constructor(land) {
    /** By the tile of a home: its size, how far back it stands, and what both are to become. */
    Object.assign(this, { land, all: new Map() });
  }

  /** After every tick. */
  read(now) {
    const homes = new Set();
    now.house.forEach((t, h) => now.strength[h] > 0 && homes.add(t));
    this.gardens = new Set();
    now.plant.forEach((t, k) => now.biomass[k] > GROWN && homes.has(t) && this.gardens.add(t));
    for (const t of this.all.keys()) if (!homes.has(t)) this.all.delete(t);
    for (const t of homes) {
      const beside = (dx, dy) => homes.has(t + dx + dy * this.land.width);
      const garden = this.gardens.has(t);
      const goal = garden ? WITH_GARDEN : AROUND.some(([dx, dy]) => beside(dx, dy)) ? SNUG : 1;
      const way = this.land.outlook(t);
      // The firewood lies on the right of whoever looks out, unless a neighbour stands there.
      const shut = beside(Math.round(Math.cos(way)), -Math.round(Math.sin(way)));
      const known = this.all.get(t) ?? this.all.set(t, { size: goal, back: garden ? BACK : 0 }).get(t);
      Object.assign(known, { goal, garden, way, shut });
    }
  }

  step(dt) {
    const ease = 1 - Math.exp(-dt * MOVES);
    for (const home of this.all.values()) {
      home.size += (home.goal - home.size) * ease;
      home.back += ((home.garden ? BACK : 0) - home.back) * ease;
    }
  }

  /** Where the middle of the home on tile t is, how large it is, and whether there is room for firewood. */
  of(t) {
    const [cx, cy] = this.land.centre(t);
    const { size = 1, back = 0, way = 0, shut = false } = this.all.get(t) ?? {};
    return { x: cx - back * Math.sin(way), y: cy - back * Math.cos(way), size, shut };
  }

  /** The places of a plant that shares its tile with a home, the first for a wild one, or null. */
  garden(t) {
    if (!this.gardens.has(t)) return null;
    const [cx, cy] = this.land.centre(t);
    const { way } = this.all.get(t);
    return GARDEN.map(([u, v]) => [cx + u * Math.cos(way) + v * Math.sin(way), cy - u * Math.sin(way) + v * Math.cos(way)]);
  }
}
