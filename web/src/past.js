// What has happened and still shows: blows and the splinters they leave, doors beaten in, homes that
// changed hands, the dead. All of it comes from what the engine tells, and all of it fades.

import { HALF, built } from "./house.js";
import { DAY, DEATHS, EVENTS, YEAR } from "./names.js";
import { FOOD } from "./food.js";
import { stature } from "./moves.js";
import { chance } from "./theme.js";

const MOST = 260; // splinters, crumbs and boards that lie about at any time
const FEW = 90; // clouds of dust and smoke
export const DUST_LASTS = 1.1; // seconds
const FALLEN = 24; // dead that lie at any time
const LIES = [0.12, 0.6]; // days that they lie: whoever died in peace, and whoever was killed
const KILLED = ["animals", "people", "fire", "a fall", "the mine", "falling stones"];
const SIEGE = 40; // ticks in which this many blows on one door are a raid, not a knock
const SERIOUS = 3;
const HARMLESS = 1; // levels that somebody may fall without raising dust
const SAME = 10; // tiles within which two raids are told of as one
export const RAID_SHOWS = 3; // seconds that the small map tells of one
const SPLINTERS = 3; // from a blow
const PASSES = 0.7; // seconds that a door stays open for someone
const HANDOVER = 3.5; // seconds in which a roof takes on new colours
const SLIGHT = 0.15; // of a bar, that does not show: walls wear a little before their door does
const TREMBLES = 0.5; // seconds that a home does after a blow
const [WOOD, BOARD] = [[0.77, 0.6, 0.41], [0.72, 0.55, 0.36]];
const ORPHAN = "#b7ae9c"; // the roof of a home that nobody owns
const DROP = [0.45, 0.72, 0.85];
const STEAM = [1.25, 1.27, 1.3]; // brighter than anything lit
const ASHES = 40; // cold fires at any time
const SHOWS = DAY / 4; // ticks for which arms on the ground can be seen
const DIRT = [0.9, 0.82, 0.68];
const SMOKE = [0.86, 0.85, 0.84];

export class Past {
  constructor(land, layout) {
    Object.assign(this, { land, layout, bits: [], dust: [], fallen: [], ashes: [], fell: new Map(), poured: [], seed: 0 });
    /** By the tile of a home: whose it is and was, the last blow, and who went through its door. */
    this.homes = new Map();
    this.raids = new Map();
  }

  random() {
    return chance(this.seed++, 91);
  }

  home(t) {
    let home = this.homes.get(t);
    if (!home) this.homes.set(t, (home = { owner: undefined, was: null, passed: -9, blow: -9, since: -1e9, swing: 0 }));
    return home;
  }

  /** After every tick: `before` and `now` are two looks at the world, `time` the seconds on the page. */
  look(before, now, time, groups) {
    this.now = now;
    now.house.forEach((t, h) => {
      if (now.strength[h] <= 0) return;
      const home = this.home(t);
      const [owner, group] = [now.owner[h], groups.homes.get(t)];
      const colour = owner < 0 ? ORPHAN : groups.colour(group);
      // A roof keeps a strip of its old colours only if others took the home.
      const passes = home.owner !== undefined && home.owner !== owner && home.group !== group;
      if (passes) Object.assign(home, { was: home.colour, turned: time, since: now.tick });
      Object.assign(home, { owner, group, colour });
    });
    this.doorways(before, now, time);
    this.deaths(before, now, groups);
    this.burntOut(before, now, time);
    this.dropped(now);
    this.age(now, time);
  }

  /** Doors open for whoever has just gone in or out. */
  doorways(before, now, time) {
    if (before === now) return;
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0 || now.uid[i] !== before.uid[i]) continue;
      const [a, b] = [this.land.tile(before.px[i], before.py[i]), this.land.tile(now.px[i], now.py[i])];
      if (a === b) continue;
      for (const t of [a, b]) {
        if (now.home[t] >= 0) this.home(t).passed = time;
        this.layout.pass(t, time);
      }
    }
  }

  /** Where arms came to lie of late. Grass soon hides them, or in the end they would lie everywhere. */
  dropped(now) {
    const heaps = new Map(now.arms ? Array.from(now.arms.tile, (t, k) => [t, now.arms.spear[k] + now.arms.bow[k] + now.arms.shield[k]]) : []);
    for (const [t, much] of heaps) if (this.heaps && much > (this.heaps.get(t) ?? 0) + 0.05) this.fell.set(t, now.tick);
    for (const [t, tick] of this.fell) if (now.tick - tick > SHOWS || !heaps.has(t)) this.fell.delete(t);
    this.heaps = heaps;
  }

  /** Where a fire was there is ash for a while. One that the rain put out hisses. */
  burntOut(before, now, time) {
    if (before === now) return;
    const burnt = now.tick - before.tick;
    before.places.fire.forEach((t) => {
      const left = before.fire[t];
      if (left <= 0) return;
      if (now.fire[t] <= 0) this.ashes.push({ t, since: now.tick, lasts: DAY / 3 });
      const drowned = (left - now.fire[t] - burnt) / left;
      if (drowned > 0.05) this.hiss(t, drowned, time);
    });
    this.ashes = this.ashes.filter((a) => now.tick - a.since < a.lasts && now.fire[a.t] <= 0).slice(-ASHES);
  }

  /** Water on a fire, from the sky or a bucket: steam, by how much of the fire it took. */
  hiss(t, share, time) {
    const [x, y] = this.land.centre(t);
    for (let k = 0; k < 1 + 2 * share; k++)
      this.dust.push({ x: x + 0.3 * (this.random() - 0.5), y: y + 0.3 * (this.random() - 0.5), up: 0.15 + 0.2 * k, size: 0.22 + 0.12 * share, shows: false, born: time + 0.18 * k, turn: k, colour: STEAM });
  }

  /** Forager i poured water over a tile: it flies there from the bucket. */
  pour(t, i, { blaze }, now, time) {
    if (blaze?.[t] > 0) this.hiss(t, blaze[t], time);
    const [x, y] = this.land.centre(t);
    const [dx, dy] = [x - now.px[i], y - now.py[i]];
    const far = Math.hypot(dx, dy);
    this.poured.push([i, [x, y], t]);
    for (let k = 0; k < 12; k++)
      this.throw(now.px[i] + (0.3 * dx) / (far || 1), now.py[i] + (0.3 * dy) / (far || 1), 0.4, Math.atan2(dx, dy), 0.6 + far * 0.5, DROP, now, time, { long: 0, lasts: 3 });
  }

  deaths(before, now, groups) {
    if (before === now || now.bodies) return; // where the dead stay, they are drawn as they are
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] > 0 || now.uid[i] !== before.uid[i] || !(before.energy[i] > 0)) continue;
      const killed = KILLED.includes(DEATHS[now.died[i]]);
      const [x, y] = [before.px[i], before.py[i]];
      const tall = stature(before.age[i], before.size[i]);
      const colour = groups.colour(before.group?.[i]);
      const heading = chance(now.uid[i], 5) * 6.28;
      this.fallen.push({ x, y, tall, colour, heading, killed, since: now.tick, row: i, uid: now.uid[i] });
    }
  }

  /** What is too old goes, and whatever has been mended is tidied up. */
  age(now, time) {
    this.dust = this.dust.filter((d) => time - d.born < (d.lasts ?? DUST_LASTS)).slice(-FEW);
    this.bits = this.bits.filter((b) => now.tick - b.since < b.lasts && !(b.leaf && this.mended(b.leaf))).slice(-MOST);
    this.fallen = this.fallen.filter((f) => now.tick - f.since < this.lies(f.killed)).slice(-FALLEN);
    for (const [t, since] of this.raids) if (time - since > RAID_SHOWS) this.raids.delete(t);
  }

  /** Ticks that the dead lie. */
  lies(killed) {
    return DAY * LIES[killed ? 1 : 0];
  }

  mended(t) {
    const h = this.now.home[t];
    return h < 0 || this.now.door[h] > 0.3;
  }

  /** Notes what the engine tells: [kind, who, whom, tile]. `where` finds a person by its uid. */
  mark(events, now, time, where) {
    for (const [kind, who, whom, t] of events) {
      const name = EVENTS[kind];
      if (name === "raided") this.blow(t, where(who), now, time);
      else if (name === "brokenIn") this.beatIn(t, now, time);
      else if (name === "robbed" || name === "stole") this.spill(where(who), now, time);
      else if (name === "struck") this.thud(where(whom), time);
      else if (name === "blocked") this.chip(where(who), where(whom), now, time);
      else if (name === "fell" && whom > 2 * HARMLESS) this.thud(where(who) ?? this.land.place(t), time);
      else if (name === "drivenOut") this.thud(this.land.place(t), time);
      else if (name === "ruined" || name === "razed") this.collapse(t, now, time);
      else if (name === "breached") this.breach(t, now, time);
    }
  }

  /** A blow on the walls of a home, on the side of whoever deals it. */
  blow(t, from, now, time) {
    const home = this.home(t);
    home.blow = time;
    home.blows = [...(home.blows ?? []).filter((tick) => now.tick - tick < SIEGE), now.tick];
    if (home.blows.length >= SERIOUS) this.raid(t, time);
    const [cx, cy] = this.land.place(t);
    const way = from ? Math.atan2(from[0] - cx, from[1] - cy) : this.land.outlook(t);
    const out = 0.5 * Math.max(this.land.stands.get(t)?.wide ?? 1, this.land.stands.get(t)?.deep ?? 1);
    const [x, y] = [cx + out * Math.sin(way), cy + out * Math.cos(way)];
    this.cloud(x, y, 0.32, 0.3, time, true);
    for (let k = 0; k < SPLINTERS; k++) this.throw(x, y, 0.4, way, 0.5, WOOD, now, time);
  }

  /** A raid that is worth knowing of from afar. Told once in a while and not at every blow. */
  raid(t, time) {
    const [x, y] = this.land.centre(t);
    const told = [...this.raids.keys()].map((n) => this.land.centre(n));
    if (!told.some(([a, b]) => Math.hypot(a - x, b - y) < SAME)) this.raids.set(t, time);
  }

  /** The door gives way: its boards fly into the yard and lie there until there is a new one. */
  beatIn(t, now, time) {
    const [cx, cy] = this.land.place(t);
    const way = this.land.outlook(t);
    this.raid(t, time);
    const { wide = 1, deep = 1 } = this.land.stands.get(t) ?? {};
    const out = (this.land.outlook(t) % Math.PI < 0.1 ? deep : wide) / 2;
    const [x, y] = [cx + out * Math.sin(way), cy + out * Math.cos(way)];
    for (let k = 0; k < 5; k++) this.throw(x, y, 0.3, way, 1, BOARD, now, time, { long: 0.34, leaf: t, lasts: DAY * 2 });
    for (let k = 0; k < 7; k++) this.throw(x, y, 0.35, way, 1, WOOD, now, time);
    for (let k = 0; k < 4; k++) this.cloud(x + 0.3 * this.random() - 0.15, y + 0.3 * this.random() - 0.15, 0.25, 0.5, time, k === 0);
  }

  /** The door in a wall gives way. */
  breach(t, now, time) {
    const [x, y] = this.land.centre(t);
    this.raid(t, time);
    for (let k = 0; k < 5; k++) this.throw(x, y, 0.3, this.land.outlook(t), 0.7, BOARD, now, time, { long: 0.3 });
    this.cloud(x, y, 0.25, 0.5, time, true);
  }

  /** What is left of a home that is gone. */
  collapse(t, now, time) {
    const [x, y] = this.land.centre(t);
    this.homes.delete(t);
    for (let k = 0; k < 8; k++)
      this.throw(x, y, 0.2, k * 0.8, 0.5, k % 2 ? BOARD : [0.45, 0.33, 0.24], now, time, { long: 0.42, lasts: YEAR / 2 });
    this.cloud(x, y, 0.2, 0.6, time);
  }

  spill(from, now, time) {
    if (!from) return;
    const look = now.held_look[from[2]];
    if (look < 0) return;
    for (let k = 0; k < 3; k++) this.throw(from[0], from[1], 0.35, this.random() * 6.28, 0.4, FOOD[look], now, time, { long: 0 });
  }

  /** What a shield stops takes chips off it. */
  chip(from, to, now, time) {
    if (!to) return;
    const way = from ? Math.atan2(from[0] - to[0], from[1] - to[1]) : this.random() * 6.28;
    const [x, y] = [to[0] + 0.3 * Math.sin(way), to[1] + 0.3 * Math.cos(way)];
    for (let k = 0; k < 2; k++) this.throw(x, y, 0.4, way, 0.5, WOOD, now, time, { lasts: DAY / 8 });
  }

  /** Smoke that rises and drifts off. */
  smoke(x, y, up, time) {
    this.dust.push({ x: x + 0.1 * (this.random() - 0.5), y: y + 0.1 * (this.random() - 0.5), up, size: 0.34, shows: false, born: time, turn: this.random() * 6.28, colour: SMOKE, lasts: 3.4, rises: 1.7, drifts: 0.7 });
  }

  thud(at, time) {
    if (at) this.cloud(at[0], at[1], 0.12, 0.2, time);
  }

  cloud(x, y, up, size, time, shows = false) {
    this.dust.push({ x, y, up, size, shows, born: time, turn: this.random() * 6.28, colour: DIRT });
  }

  /** Something small flies off and comes to rest. `way`: where to; `force`: how far. */
  throw(x, y, up, way, force, colour, now, time, { long = 0.13, leaf = 0, lasts = DAY } = {}) {
    const aim = way + (this.random() - 0.5) * 1.7;
    const speed = (0.6 + 1.2 * this.random()) * force;
    const fly = [speed * Math.sin(aim), 1.1 + 1.2 * this.random(), speed * Math.cos(aim)];
    const start = this.land.at(x, y) + up;
    // How long it is in the air, so that it lies on the ground where it comes down.
    const airs = (fly[1] + Math.sqrt(fly[1] ** 2 + 2 * FALLS * Math.max(0.05, up))) / FALLS;
    const end = [x + fly[0] * airs, y + fly[2] * airs];
    const rest = { x: end[0], y: end[1], ground: this.land.at(...end) };
    this.bits.push({ x, y, start, fly, airs, rest, long, leaf, lasts, colour, turn: this.random() * 6.28, born: time, since: now.tick });
  }

  /** What there is to see of the front of the home in row h. */
  front(h, now, time, dt) {
    const t = now.house[h];
    const home = this.home(t);
    const sound = Math.max(0.05, built(now, h).bears);
    const door = now.door[h];
    const age = (time - home.blow) / TREMBLES;
    const free = now.owner[h] < 0;
    const goal = time - home.passed < PASSES || now.ajar?.[h] > now.tick ? 1 : free ? 0.35 : 0;
    home.swing += (goal - home.swing) * (1 - Math.exp(-dt * 9));
    const look = now.pile_look[t];
    return {
      sound: Math.min(1, door / sound),
      planks: Math.max(0, Math.min(1, (door - sound - SLIGHT) / (1 - SLIGHT))),
      opens: home.swing,
      jolt: age < 1 ? 0.35 * (1 - age) * Math.sin(age * 30) : 0,
      wood: now.wood[h],
      food: look >= 0 ? now.pile[t] : 0,
      look: Math.max(0, look),
    };
  }

  /** The colour a roof had, and how many of its ten strips have the new one. */
  colours(t, now, time) {
    const { colour = ORPHAN, was, turned, since } = this.home(t);
    if (!was) return [colour, colour, 10];
    const part = (time - turned) / HANDOVER;
    return [colour, was, part < 1 ? 10 * part : now.tick - since < YEAR ? 9 : 10];
  }

  /** How far a home that was struck leans over. */
  tremor(t, time) {
    const age = (time - (this.homes.get(t)?.blow ?? -9)) / TREMBLES;
    return age < 1 ? 0.14 * (1 - age) * Math.sin(age * 22) : 0;
  }
}

export const FALLS = 7; // tiles a second, each second
