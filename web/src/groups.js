// Who belongs together, and whose land it is. Nobody on the island is told: it is what one sees by looking
// at who knows whom, and at whose tracks are on the ground. The largest groups have a colour each.

import { rgb } from "./theme.js";

const COLOURS = ["#8b6cff", "#ff8a3c", "#15b8b0", "#f2588a", "#f4c430", "#4d9bff", "#7cc243", "#d23f38"];
const PLAIN = "#f3ead9"; // whoever keeps to themselves
const EVERY = 20; // ticks between two looks
const FEWEST = 3; // people that are a group
const NOBODY = -1;
export const BLOCK = 4; // tiles along a block of land, as in the engine

export class Groups {
  constructor(engine) {
    /** The colours of groups, the group of each person by uid, of each home by its tile, and of the land. */
    Object.assign(this, { engine, colours: new Map(), of_: new Map(), homes: new Map(), land: [], seen: -Infinity });
  }

  /** After every tick. Adds to `now` the number of everybody's group, or -1. */
  look(now) {
    if (Math.abs(now.tick - this.seen) >= EVERY) this.count(now);
    // A child belongs where its mother does.
    now.group = now.uid.map((uid, i) => (now.energy[i] > 0 ? (this.of_.get(uid) ?? this.of_.get(now.mother[i]) ?? NOBODY) : NOBODY));
    now.house.forEach((t, h) => {
      if (now.strength[h] <= 0) this.homes.delete(t);
      else if (now.owner[h] < 0) this.homes.set(t, NOBODY);
      else this.homes.set(t, this.of_.get(now.owner[h]) ?? this.homes.get(t) ?? NOBODY);
    });
  }

  /** Looks anew. The engine follows each group through time, so that it keeps its number. */
  count(now) {
    this.seen = now.tick;
    const { people, blocks } = this.engine.territory();
    const sizes = new Map();
    for (const group of people) if (group >= 0) sizes.set(group, (sizes.get(group) ?? 0) + 1);
    this.of_ = new Map();
    people.forEach((group, i) => sizes.get(group) >= FEWEST && this.of_.set(now.uid[i], group));
    this.land = blocks;
    this.paint([...sizes].filter(([, size]) => size >= FEWEST));
  }

  /** The largest have a colour, and keep it as long as they are among them. */
  paint(sizes) {
    const large = sizes.sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, COLOURS.length).map(([g]) => g);
    const kept = new Map(large.filter((g) => this.colours.has(g)).map((g) => [g, this.colours.get(g)]));
    const free = COLOURS.filter((c) => ![...kept.values()].includes(c));
    for (const g of large) if (!kept.has(g)) kept.set(g, free.shift());
    this.colours = kept;
  }

  colour(group) {
    return this.colours.get(group) ?? PLAIN;
  }

  /** The colour of forager i. While one is followed, only its own group has a colour. */
  of(now, i, followed) {
    if (followed >= 0 && now.group[i] !== now.group[followed]) return PLAIN;
    return this.colour(now.group[i]);
  }

  /** The group on whose land a tile lies, or -1. `wide`: tiles along a row. */
  holder(t, wide) {
    const x = ((t % wide) / BLOCK) | 0;
    return this.land[((t / wide / BLOCK) | 0) * Math.ceil(wide / BLOCK) + x] ?? NOBODY;
  }

  /** The land, four bytes for each block: the colour of who holds it times how much of it shows, and that. */
  claims(followed) {
    const out = new Uint8Array(this.land.length * 4);
    this.land.forEach((group, b) => {
      if (!this.colours.has(group) || (followed !== NOBODY && group !== followed)) return;
      out.set([...rgb(this.colours.get(group)), 255], b * 4);
    });
    return out;
  }
}
