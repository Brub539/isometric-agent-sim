// Who belongs together, and whose land it is. Families hold land, more of a block the longer they live and
// work there; the land of a group is that of its families. The largest groups have a colour each.

import { rgb } from "./theme.js";

const COLOURS = ["#8b6cff", "#ff8a3c", "#15b8b0", "#f2588a", "#f4c430", "#4d9bff", "#7cc243", "#d23f38",
  "#2f3fa8", "#e59ac9", "#1f7a5c", "#9c5a2b"];
export const [TRAINED, UNTRAINED] = ["#2f7de0", "#f08a2c"];
const PLAIN = "#f3ead9"; // whoever keeps to themselves
export const BELONGS = 20; // ticks from one look at who belongs together to the next
const RESTS = 0.4; // seconds between two such looks, however fast the clock runs
const FEWEST = 3; // people that are a group
const NOBODY = -1;
export const HELD = 0.3; // of a block, from where on it counts as somebody's
const THEIRS = 0.4; // of a block, from where on what grows there is plainly theirs: SHARED_LAND in the engine
const DISPUTED = 0.35; // of what the first has, from where on the second is in dispute with it
export const BLOCK = 4; // tiles along a block of land, as in the engine

export class Groups {
  constructor(engine) {
    /** The colours of groups, the group of each person by uid, of each home by its tile, and of the land. */
    Object.assign(this, { engine, colours: new Map(), of_: new Map(), homes: new Map(), land: null, seen: -Infinity, heard: -Infinity, news: null, trained: null });
  }

  /** After every tick. Adds to `now` the number of everybody's group, or -1. */
  look(now, chores) {
    if (Math.floor(now.tick / BELONGS) !== Math.floor(this.heard / BELONGS)) {
      this.heard = now.tick;
      this.news = [this.engine.ask("territory"), now.uid, now.tick];
    }
    if (this.news && (!this.land || chores.turn("groups", RESTS))) this.count(...this.news);
    // A child belongs where its mother does.
    now.group = now.uid.map((uid, i) => (now.energy[i] > 0 ? (this.of_.get(uid) ?? this.of_.get(now.mother[i]) ?? NOBODY) : NOBODY));
    now.house.forEach((t, h) => {
      if (now.strength[h] <= 0) this.homes.delete(t);
      else if (now.owner[h] < 0) this.homes.set(t, NOBODY);
      else this.homes.set(t, this.of_.get(now.owner[h]) ?? this.homes.get(t) ?? NOBODY);
    });
  }

  /** Looks anew. The engine follows each group through time, so that it keeps its number. */
  count(told, uid, tick) {
    Object.assign(this, { seen: tick, land: this.engine.territory(told), news: null });
    const { people } = this.land;
    const sizes = new Map();
    for (const group of people) if (group >= 0) sizes.set(group, (sizes.get(group) ?? 0) + 1);
    this.of_ = new Map();
    people.forEach((group, i) => sizes.get(group) >= FEWEST && this.of_.set(uid[i], group));
    this.paint([...sizes].filter(([, size]) => size >= FEWEST));
  }

  /** The largest have a colour, and keep it until they are gone or another is much larger. */
  paint(sizes) {
    const size = new Map(sizes);
    const kept = new Map([...this.colours].filter(([g]) => size.has(g)));
    for (const [g, n] of sizes.sort((a, b) => b[1] - a[1] || a[0] - b[0])) {
      if (kept.has(g)) continue;
      let colour = COLOURS.find((c) => ![...kept.values()].includes(c));
      if (!colour) {
        const [least] = [...kept.keys()].sort((a, b) => size.get(a) - size.get(b));
        if (n < 2 * size.get(least)) break;
        colour = kept.get(least);
        kept.delete(least);
      }
      kept.set(g, colour);
    }
    this.colours = kept;
  }

  colour(group) {
    return this.colours.get(group) ?? PLAIN;
  }

  /** The colour of the village whose store stands on tile t: of the group that most of its people are of. */
  colourOfVillage(now, t) {
    const number = now.stores?.[now.home[t]] ?? -1;
    const count = new Map();
    if (number >= 0) now.village.forEach((of, i) => of === number && now.energy[i] > 0 && now.group[i] >= 0 && count.set(now.group[i], (count.get(now.group[i]) ?? 0) + 1));
    const [most] = [...count].reduce((a, b) => (b[1] > a[1] ? b : a), [this.homes.get(t) ?? NOBODY, 0]);
    return this.colour(most);
  }

  /** The colour of the group that a family is of. */
  colourOfFamily(now, house) {
    return this.colour(this.of_.get(now.uid[now.kin.findIndex((of, i) => of === house && now.energy[i] > 0)]) ?? NOBODY);
  }

  /** The colour of forager i. While one is followed, only its own group has a colour. Where trained people live beside
   * untrained ones, `trained` says of each row how much of its brain is, and the colour tells of that. */
  of(now, i, followed) {
    if (this.trained) return this.trained[i] < 0.5 ? UNTRAINED : TRAINED;
    if (followed >= 0 && now.group[i] !== now.group[followed]) return PLAIN;
    return this.colour(now.group[i]);
  }

  /** What is known of the block on which a tile lies. `wide`: tiles along a row. */
  block(t, wide) {
    return ((t / wide / BLOCK) | 0) * Math.ceil(wide / BLOCK) + (((t % wide) / BLOCK) | 0);
  }

  /** The group on whose land a tile lies, or -1. */
  holder(t, wide) {
    const b = this.block(t, wide);
    return this.land?.how[b] >= HELD ? this.land.group[b] : NOBODY;
  }

  /** Whose the land under a tile is, as lines to read. */
  tell(t, wide) {
    const { group, how, rival, part } = this.land;
    const b = this.block(t, wide);
    const size = (g) => this.land.people.reduce((n, other) => n + (other === g), 0);
    const who = (g, much) => `${Math.round(100 * much)}%, group of ${size(g)}`;
    const { posted, post } = this.land;
    const stands = post[b] <= 0 ? [] : [posted[b] === group[b] ? "Marked by a post" : posted[b] < 0 ? "An old post" : `Post of a group of ${size(posted[b])}`];
    if (group[b] < 0 || how[b] < HELD / 6) return ["Nobody's land", ...stands];
    if (this.disputed(b)) return ["Disputed land", who(group[b], how[b]), who(rival[b], part[b]), ...stands];
    const theirs = how[b] >= THEIRS ? [] : [];
    return [how[b] < HELD ? "Nobody's land" : "Held land", who(group[b], how[b]), ...stands, ...theirs];
  }

  /** Two groups are after the same block. */
  disputed(b) {
    const { how, rival, part } = this.land;
    return rival[b] >= 0 && how[b] + part[b] >= HELD && part[b] >= DISPUTED * how[b];
  }

  /**
   * The land, two pictures of four bytes for each block: the colour of who has it and how much, and the same of
   * whoever disputes it. `among`: a group whose land alone is shown, or -1. `solid`: colours at full strength
   * whatever the fourth byte, for a canvas.
   */
  claims(among, solid) {
    const { group, how, rival, part } = this.land;
    const [first, second] = [0, 1].map(() => new Uint8Array(group.length * 4));
    const put = (out, b, g, much) => {
      if (g < 0 || (among !== NOBODY && g !== among && !(group[b] === among || rival[b] === among))) return;
      out.set([...rgb(this.colour(g)).map((c) => (solid ? c : c * much)), 255 * much], b * 4);
    };
    for (let b = 0; b < group.length; b++) {
      put(first, b, group[b], how[b]);
      if (this.disputed(b)) put(second, b, rival[b], part[b]);
    }
    return [first, second];
  }
}
