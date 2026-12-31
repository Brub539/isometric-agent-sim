// The living island as the page knows it: what the engine says between two ticks, who is followed and
// which home is open.

import { Camera } from "./camera.js";
import { DAWN_TO_DUSK, DAY, EVENTS, YEAR } from "./names.js";
import { BELONGS, Groups } from "./groups.js";
import { HUT } from "./house.js";
import { Land } from "./land.js";
import { Layout } from "./layout.js";
import { Moves, stature } from "./moves.js";
import { Past } from "./past.js";
import { Fields } from "./plots.js";
import { Standing } from "./standing.js";
import { Arrows } from "./weapons.js";
import { Burns } from "./wildfire.js";

const SWING = 17; // C between the mean and midsummer, as in the engine
const SEES_IN = 6; // tiles across the screen from which on the home in the middle opens
const NEAR_MIDDLE = 1.4; // tiles
const OPENS = 4; // how fast a roof lifts; more is faster
const STALKS_FROM = 9; // tiles from the home of others where intentions begin to show
const REACH = 24; // pixels around a tap
const GENES = 11;
const SIZE_GENE = 4;

/** What is read from the engine after every tick: our name for a list, and the engine's. */
const FOLLOWED = Object.entries({
  px: "agents.x", py: "agents.y", ax: "animals.x", ay: "animals.y", akind: "animals.kind", afood: "animals.food", aage: "animals.age",
  plant: "plants.tile", dwells: "agents.home", house: "homes.tile", weather: "weather", climate: "climate", waters: "waters",
  ...table("agents", "energy age uid carried held held_look tool mother_row mother father last_action genes died asleep soaked mate"),
  sown: "plants.from",
  ...table("plants", "look biomass care"),
  ...table("tiles", "wet ice moist fire pile_look pile home"),
  ...table("homes", "strength owner door wood barrels corner wide deep way"),
});
/** What only some worlds have. */
const PERHAPS = Object.entries({
  ...table("agents", "spear bow shield arrows facing nocks drawn climbed bucket pail load rock ore cut iron aims shoot earth"),
  ...table("agents", "milked"),
  ...table("tiles", "blaze doused trees old fallen tilled rich dung worn"),
  aim: "agents.goal", stage: "agents.goal_step", ordered: "agents.ordered",
  ajar: "homes.ajar",
  grain: "plants.grain",
  dry: "tiles.pile_dry",
  kin: "agents.house",
  housed: "homes.house",
  kept: "homes.kept",
  loot: "agents.held_whose",
  ...table("agents", "village job owed wage"),
  stores: "homes.village",
  pile_whose: "tiles.pile_whose",
  beams: "homes.timber",
  blocks: "homes.rock",
});
/** What changes so slowly that a look now and then is enough. */
const SLOW = new Set("moist wet ice trees old fallen tilled rich dung worn".split(" "));
const SELDOM = 8; // ticks between two such looks
const LONG = 64; // ticks between two looks from which on nobody is followed from one to the other
const ARMS = "tile spear bow shield arrows whose".split(" "); // those on the ground
const WORKS = "tile wood stone gate door struck house".split(" ");
const VILLAGES = "number tile since planner debts people grown keep brought shared paid robbed".split(" ");
const JOBS = "number village goal tile person by_day pay offers parts taken done failed".split(" ");
const SITES = "what corner wide deep way".split(" ");
const LAND = "level kind warmth flowx flowy pool mines dug props".split(" ");
/** The engine's names of what changes slowly, or of all the rest. */
const named = (slow) => [...FOLLOWED, ...PERHAPS].filter(([ours]) => SLOW.has(ours) === slow).map(([, theirs]) => theirs);

/** All that a look asks of the engine: lists and calls, and after how many ticks it asks for them again, or
 * which number of the engine has to change before it does. */
export const WANTS = [
  { every: 1, lists: ["tick", "turns", ...named(false), ...columns("works", WORKS), ...columns("arms", ARMS), ...columns("sites", SITES), ...columns("villages", VILLAGES), ...columns("jobs", JOBS)], calls: ["goals", "events"] },
  { every: SELDOM, lists: [...named(true), "map.kind"], calls: [] },
  { every: BELONGS, lists: [], calls: ["territory"] },
  { when: "turns", lists: [...columns("map", LAND), "tiles.wet", "tiles.ice"], calls: [] }, // the ground has changed
];

function table(name, columns) {
  return Object.fromEntries(columns.split(" ").map((column) => [column, `${name}.${column}`]));
}

function columns(name, all) {
  return all.map((column) => `${name}.${column}`);
}

/** The places in a list that hold more than nothing. */
function filled(list = []) {
  const all = [];
  for (let t = 0; t < list.length; t++) if (list[t] > 0) all.push(t);
  return all;
}

export class WorldView {
  constructor(engine) {
    this.engine = engine;
    this.selected = -1;
  }

  /** Call after the engine has begun a new island. */
  begin() {
    const map = Object.fromEntries(LAND.map((name) => [name, this.engine.get(`map.${name}`)]));
    const width = map.level.length ** 0.5;
    this.land = new Land({ width, height: width, ...map });
    this.shaped = this.engine.get("turns")[0];
    this.camera = new Camera(this.land);
    this.groups = new Groups(this.engine);
    this.moves = new Moves(this.land);
    Object.assign(this, { now: null, home: -1, family: -1, marked: -1, open: new Map(), layout: new Layout(this.land) });
    this.past = new Past(this.land, this.layout);
    this.arrows = new Arrows(this.land);
    this.fields = new Fields();
    this.standing = new Standing(this.land);
    this.burns = new Burns();
    Object.assign(this, { built: null, storm: 0, clear: 0, blend: 1 });
    this.look();
    this.select(-1);
  }

  /** Takes a new look at the world, some ticks after the last. */
  look() {
    const now = { tick: this.engine.get("tick")[0] };
    const last = this.now && now.tick > this.now.tick && Math.floor(now.tick / SELDOM) === Math.floor(this.now.tick / SELDOM) ? this.now : null;
    const read = (ours, theirs) => (last && SLOW.has(ours) ? last[ours] : this.engine.find(theirs));
    for (const [ours, theirs] of FOLLOWED) now[ours] = read(ours, theirs);
    for (const [ours, theirs] of PERHAPS) now[ours] = read(ours, theirs);
    // The tiles with a fire, with one that got away and with food on them. Most have none.
    now.places = { fire: filled(now.fire), blaze: filled(now.blaze), pile: filled(now.pile) };
    for (const [name, columns] of [["works", WORKS], ["arms", ARMS], ["villages", VILLAGES], ["jobs", JOBS]]) {
      const table = columns.map((column) => [column, this.engine.find(`${name}.${column}`)]);
      if (table[0][1]?.length) now[name] = Object.fromEntries(table);
    }
    this.readSites(SITES.map((name) => this.engine.find(`sites.${name}`)));
    // The ground and the waters are what people make of them.
    const shaped = this.engine.get("turns")[0];
    if (shaped !== this.shaped) {
      this.shaped = shaped;
      this.land.reshape(Object.fromEntries(LAND.map((name) => [name, this.engine.get(`map.${name}`)])));
      now.wet = this.engine.get("tiles.wet");
      now.ice = this.engine.get("tiles.ice");
      this.built = null; // homes have to level their ground again
    }
    // Woods that people cut become grass, and grass where trees were planted becomes a wood.
    if (!last) this.land.kind.set(this.engine.get("map.kind"));
    this.fields.read(now);
    this.burns.read(now);
    this.standing.read(now, this.sizes);
    now.goal = this.engine.goals();
    now.size = now.energy.map((_, i) => now.genes[i * GENES + SIZE_GENE]);
    this.before = this.now && now.tick - this.now.tick <= LONG ? this.now : now;
    this.gap = Math.max(1, now.tick - this.before.tick);
    this.now = now;
    this.groups.look(now);
    this.layout.read(now, this.moves.time, this.gap);
    this.past.look(this.before, now, this.moves.time, this.groups);
    for (const [i, at] of this.past.poured) this.moves.pour(now, i, at);
    this.dark = now.tick % DAY > DAWN_TO_DUSK * DAY;
    if (this.home >= 0 && !this.shelter(this.home)) this.home = -1;
    const h = this.home >= 0 ? now.home[this.home] : -1;
    this.family = h >= 0 && now.owner[h] >= 0 && !(now.stores?.[h] >= 0) ? now.housed[h] : -1;
    const s = this.selected;
    if (s >= 0 && (now.uid[s] !== this.uid || now.energy[s] <= 0)) this.select(-1);
    const plots = [...this.standing.all.values(), ...this.sites];
    const homes = plots.map(({ corner, wide, deep }) => `${corner} ${wide} ${deep}`).join();
    if (homes === this.built) return;
    this.built = homes;
    this.land.build(plots);
  }

  /** Other buildings than homes. The list is the same one until something about them changes. */
  readSites([what, corner, wide, deep, way]) {
    const all = Array.from(what ?? [], (_, k) => ({ what: what[k], corner: corner[k], wide: wide[k], deep: deep[k], way: way[k] })).filter((site) => site.wide > 0);
    const name = JSON.stringify(all);
    if (name === this.sited) return;
    Object.assign(this, { sites: all, sited: name });
  }

  /** Notes what happened between people: see EVENTS in names.js. */
  mark(events) {
    if (!events.length) return;
    const rows = new Map(Array.from(this.now.uid, (uid, i) => [uid, i]));
    this.moves.mark(events, this.now, rows);
    const where = (uid) => {
      const i = rows.get(uid);
      return i === undefined ? null : [this.now.px[i], this.now.py[i], i];
    };
    this.past.mark(events, this.now, this.moves.time, where);
    this.arrows.mark(events, this, rows);
  }

  select(i) {
    this.selected = i;
    this.uid = i >= 0 ? this.now.uid[i] : -1;
    this.follow = i >= 0;
  }

  /** One frame on. `blend`, 0 to 1, is how far the clock is from the last look but one to the last. */
  step(blend, dt) {
    this.blend = blend;
    this.moves.step(this, dt);
    this.arrows.step(this);
    this.standing.step(dt);
    const ease = 1 - Math.exp(-dt * OPENS);
    this.storm += ((this.now.weather[0] > 0 ? 1 : 0) - this.storm) * ease * 0.3;
    this.clear += ((this.selected >= 0 || this.home >= 0 ? 1 : 0) - this.clear) * ease;
    const { x, y } = this.camera.now;
    const looks = !this.still && this.camera.spans < SEES_IN;
    const watched = this.selected >= 0 ? this.under(this.land.tile(...this.where(this.selected))) : -1;
    for (const t of this.now.house) {
      const [cx, cy] = this.land.place(t);
      const near = looks && Math.hypot(cx - x, cy - y) < NEAR_MIDDLE;
      const goal = t === this.home || t === watched || near ? 1 : 0;
      const open = this.openness(t);
      this.open.set(t, open + (goal - open) * ease);
    }
    if (!this.follow) return;
    const [u, v] = this.where(this.selected);
    this.camera.fly({ x: u, y: v });
  }

  /** From 1 at midsummer to -1 at midwinter, as in the engine. */
  season() {
    const p = 2 * this.year;
    return p < 1 ? 4 * p * (1 - p) : -4 * (p - 1) * (2 - p);
  }

  /** How much of the year has passed, from 0 to 1. It begins in the middle of spring. */
  get year() {
    return (this.now.tick % YEAR) / YEAR;
  }

  /** C at the shore on these days. */
  get mean() {
    return this.now.climate[0] + SWING * this.season();
  }

  /** Whether forager i belongs to home h, as in the engine. */
  belongs(i, h) {
    const { owner, father, mother, dwells, house } = this.now;
    const parents = owner[h] >= 0 && (owner[h] === father[i] || owner[h] === mother[i]);
    return parents || dwells[i] === house[h];
  }

  /** Whether forager i is on its way to a home that others own, and close to it. */
  stalks(i) {
    const { goal, home, owner, px, py, strength } = this.now;
    const h = goal[i] >= 0 ? home[goal[i]] : -1;
    if (h < 0 || owner[h] < 0 || strength[h] < HUT || this.belongs(i, h)) return false;
    if (this.now.group[i] >= 0 && this.now.group[i] === this.groups.homes.get(goal[i])) return false;
    const [x, y] = this.land.centre(goal[i]);
    return Math.hypot(x - px[i], y - py[i]) < STALKS_FROM;
  }

  /** Whether there is a home on tile t. */
  shelter(t) {
    return this.now.strength[this.now.home[t]] > 0;
  }

  /** The tile that everything in the building on tile t lies on, or t itself. */
  under(t) {
    const h = this.now.home[t];
    return h >= 0 ? this.now.house[h] : t;
  }

  /** How far the roof over tile t is lifted, from 0 to 1. */
  openness(t) {
    return this.open.get(this.under(t)) ?? 0;
  }

  /** Everyone alive under each roof, by its tile. */
  guests() {
    const { now, land } = this;
    if (this.counted === now) return this.within;
    this.counted = now;
    const all = (this.within = new Map());
    for (let i = 0; i < now.px.length; i++) {
      const t = this.under(land.tile(now.px[i], now.py[i]));
      if (now.energy[i] <= 0 || now.carried[i] || !this.shelter(t)) continue;
      if (all.has(t)) all.get(t).push(i);
      else all.set(t, [i]);
    }
    return all;
  }

  /** Where forager i is at this moment. */
  where(i) {
    const { before: a, now: b, blend } = this;
    const far = Math.abs(a.px[i] - b.px[i]) + Math.abs(a.py[i] - b.py[i]) > 4 * this.gap;
    if (a.uid[i] !== b.uid[i] || far) return [b.px[i], b.py[i]];
    return [a.px[i] + (b.px[i] - a.px[i]) * blend, a.py[i] + (b.py[i] - a.py[i]) * blend];
  }

  /** The forager drawn closest to a point of the screen, or -1. Those under a roof cannot be seen. */
  at(sx, sy) {
    const { now, land } = this;
    let [best, near] = [-1, REACH];
    for (let i = 0; i < now.px.length; i++) {
      if (now.energy[i] <= 0) continue;
      const [x, y] = this.moves.place(i);
      const t = land.tile(x, y);
      const hidden = now.strength[now.home[t]] >= HUT;
      if (hidden && this.openness(t) < 0.5) continue;
      const [a, b] = this.camera.screen(x, land.at(x, y) + stature(now.age[i], now.size[i]) / 2, y);
      const far = Math.hypot(a - sx, b - sy);
      if (far < near) [best, near] = [i, far];
    }
    return best;
  }

  /** The tile of the home under a point of the screen, or -1. */
  homeAt(sx, sy) {
    const { land, now, camera } = this;
    const far = (t) => {
      const [x, y] = land.place(t);
      const [a, b, away] = camera.screen(x, land.at(x, y) + 0.4, y);
      return Math.hypot(a - sx, b - sy) - Math.max(REACH * 0.7, 0.75 / (camera.pixel * away));
    };
    const all = [...now.house].filter((_, h) => now.strength[h] > 0);
    const best = all.reduce((a, b) => (far(b) < far(a) ? b : a), all[0]);
    return best !== undefined && far(best) < 0 ? best : -1;
  }

  /** The ring around whoever is followed, or around the tile that was shaped last: where, how wide, and half as thick as its line. */
  ring() {
    const pixel = this.camera.pixel * this.camera.now.far;
    if (this.selected < 0 && this.marked >= 0) return [...this.land.centre(this.marked), 0.66, Math.max(0.03, 1.2 * pixel)];
    if (this.selected < 0) return [0, 0, -99, 1e-3];
    const [x, y] = this.moves.place(this.selected);
    return [x, y, Math.max(0.3, 9 * pixel), Math.max(0.02, 1.2 * pixel)];
  }

  /** What is being looked at, and how far the trees before it have made way, from 0 to 1. */
  interest() {
    if (this.selected >= 0) this.point = this.moves.place(this.selected);
    else if (this.home >= 0) this.point = this.land.place(this.home);
    return [...(this.point ?? [0, 0]), this.clear];
  }
}
