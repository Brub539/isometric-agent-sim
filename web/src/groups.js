// Who belongs together, and whose land it is. Nobody on the island is told: it is what one sees by looking
// at who knows whom, and at whose tracks are on the ground. The largest groups have a colour each.

import { rgb } from "./theme.js";

const COLOURS = ["#8b6cff", "#ff8a3c", "#15b8b0", "#f2588a", "#f4c430", "#4d9bff", "#7cc243"];
const PLAIN = "#f3ead9"; // whoever keeps to themselves
const EVERY = 20; // ticks between two looks
const FEWEST = 3; // people that are a group
const NOBODY = -1;
export const BLOCK = 4; // tiles along a block of land, as in the engine

export class Groups {
  constructor(engine) {
    /** The colours of groups, the group of each person by uid, of each home by its tile, and of the land. */
    Object.assign(this, { engine, colours: new Map(), of_: new Map(), homes: new Map(), land: [], marks: [], next: 0, seen: -Infinity });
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

  /** Looks anew at who belongs together. A group that has most of its people from an earlier one is still that. */
  count(now) {
    this.seen = now.tick;
    const raw = this.engine.groups();
    const members = new Map();
    raw.forEach((g, i) => g >= 0 && members.set(g, [...(members.get(g) ?? []), i]));
    const groups = [...members].filter(([, all]) => all.length >= FEWEST);
    const ties = groups.flatMap(([g, all]) => {
      const from = new Map();
      for (const i of all) {
        const was = this.of_.get(now.uid[i]) ?? NOBODY;
        if (was !== NOBODY) from.set(was, (from.get(was) ?? 0) + 1);
      }
      return [...from].map(([was, n]) => ({ g, was, n }));
    });
    const names = new Map(); // from the number of this look to the one it keeps
    const taken = new Set();
    for (const { g, was } of ties.sort((a, b) => b.n - a.n))
      if (!names.has(g) && !taken.has(was)) taken.add(names.set(g, was) && was);
    for (const [g] of groups) if (!names.has(g)) names.set(g, this.next++);
    this.of_ = new Map(groups.flatMap(([g, all]) => all.map((i) => [now.uid[i], names.get(g)])));
    this.paint(groups.map(([g, all]) => [names.get(g), all.length]));
    const ground = this.engine.land();
    this.land = Array.from({ length: ground.length / 4 }, (_, b) => names.get(ground[4 * b]) ?? NOBODY);
    this.marks = [];
    for (let b = 0; b < this.land.length; b++)
      if (ground[4 * b + 1] >= 0) this.marks.push({ t: ground[4 * b + 1], much: ground[4 * b + 2], group: this.of_.get(now.uid[ground[4 * b + 3]]) ?? NOBODY });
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
