// The walls of the island, tile by tile: what each one joins, which of them are towers, and which doors
// stand open. Nothing here is a plan: it only looks at what stands beside what.

import { rgb } from "./theme.js";

const LIFT = 0.27; // tiles that each load raises a wall, as in works.js
const RAIL = 0.125; // loads in a piece of a pen, as in the engine
const CLIFF = 1; // levels between two tiles that can be walked
const TOWER = 3; // loads from which a tile can be a tower, and how far it stands above its neighbours
const ABOVE = 2;
const TREMBLES = 0.4; // seconds after a blow
const RESTS = 0.25; // seconds between two looks at which walls there are, however fast the clock runs
const PASSES = 0.8; // seconds that a door stays open for someone
const [SIDES, CORNERS] = [[[1, 0], [0, 1], [-1, 0], [0, -1]], [[1, 1], [-1, 1], [-1, -1], [1, -1]]];

const heading = ([dx, dy]) => Math.atan2(-dy, dx);

export class Layout {
  constructor(land) {
    Object.assign(this, { land, all: [], by: new Map(), known: [] });
  }

  /** After every look, `gap` ticks after the last. */
  read(now, time, gap, chores) {
    const { works } = now;
    if (!works?.tile.length && !this.all.length) return;
    const { tile = [], wood = [], stone = [], gate = [], door = [], struck = [] } = works ?? {};
    const rows = [];
    for (let k = 0; k < tile.length; k++) if (wood[k] + stone[k] > 0) rows.push(k);
    if ((!this.built || chores.turn("walls", RESTS)) && this.changed(now, rows)) this.build(now, rows);
    this.built = true;
    this.all.forEach((piece) => {
      if (tile[piece.row] !== piece.t) return; // there is another one by now, or none
      piece.door = door[piece.row];
      [piece.wood, piece.stone] = [wood[piece.row], stone[piece.row]];
      if (struck[piece.row] > now.tick - gap) piece.blow = time;
    });
  }

  /** Whether other walls stand than at the last look, or others homes beside them. How worn they are joins nothing. */
  changed({ house, strength, works: { tile, wood, stone, gate } = {} }, rows) {
    const known = [this.land.raised];
    for (const k of rows) known.push(k, tile[k], Math.ceil(wood[k] + stone[k] - 1e-6), gate[k]);
    for (let h = 0; h < house.length; h++) if (strength[h] > 0) known.push(house[h]);
    const same = known.length === this.known.length && known.every((v, k) => v === this.known[k]);
    this.known = known;
    return !same;
  }

  /** Works out anew what joins what. */
  build(now, rows) {
    const { land } = this;
    const { tile, stone, gate, rails } = now.works;
    // Split rails are less than a load, and make a whole fence.
    const wood = now.works.wood.map((much, k) => (rails?.[k] ? Math.min(1, much / RAIL) : much));
    const before = this.by;
    this.by = new Map(rows.map((k) => [tile[k], k]));
    this.high = new Map(rows.map((k) => [tile[k], Math.ceil(wood[k] + stone[k] - 1e-6)]));
    const kept = new Map(this.all.map((piece) => [piece.t, piece]));
    this.all = rows.map((row) => {
      const t = tile[row];
      const [x, y] = land.centre(t);
      const arms = this.arms(now, t);
      const loads = this.high.get(t);
      const beside = [...SIDES, ...CORNERS].map(([dx, dy]) => this.high.get(this.at(t, dx, dy)) ?? 0);
      const straight = arms.length === 2 && Math.abs(Math.cos(arms[0][0] - arms[1][0]) + 1) < 1e-3;
      const { swing = 0, blow = -9, passed = -9 } = (before.has(t) && kept.get(t)) || {};
      return {
        ring: gate[row] ? this.ring(t, (n) => gate[this.by.get(n)]) : null,
        t, row, x, y, wood: wood[row], stone: stone[row], gate: gate[row], arms, straight,
        tower: !gate[row] && loads >= TOWER && loads >= ABOVE + Math.max(...beside.filter((v) => v)), swing, blow, passed,
      };
    });
  }

  at(t, dx, dy) {
    const { width, height } = this.land;
    const [x, y] = [(t % width) + dx, ((t / width) | 0) + dy];
    return x < 0 || y < 0 || x >= width || y >= height ? -1 : y * width + x;
  }

  /**
   * Where the arms of a wall go, each with its heading and length: to every raised tile beside it, to one
   * at a corner if nothing else joins them, and to homes and cliffs, since those close the way too. A
   * wall fills its tile, so one that would end in the middle goes on to the far side.
   */
  arms(now, t) {
    const raised = (dx, dy) => this.by.has(this.at(t, dx, dy));
    const closed = (dx, dy) => {
      const n = this.at(t, dx, dy);
      if (n < 0) return false;
      return now.home[n] >= 0 || Math.abs(this.land.level[n] - this.land.level[t]) > CLIFF;
    };
    const arms = SIDES.filter((side) => raised(...side) || closed(...side)).map((side) => [heading(side), 1]);
    for (const [dx, dy] of CORNERS) {
      const joined = raised(dx, 0) || raised(0, dy) || closed(dx, 0) || closed(0, dy);
      if (!joined && (raised(dx, dy) || closed(dx, dy))) arms.push([heading([dx, dy]), Math.SQRT2]);
    }
    if (!arms.length) arms.push([this.land.outlook(t), 1]);
    if (arms.length === 1) arms.push([arms[0][0] + Math.PI, arms[0][1]]);
    return arms;
  }

  /**
   * What has a door goes around its tile, on all four sides. In a line of walls it is a passage with a
   * door at both ends, and on its own it has one, downhill. Between two such tiles one side is enough.
   */
  ring(t, gated) {
    const beside = SIDES.map(([dx, dy]) => this.at(t, dx, dy));
    const line = beside.findIndex((n) => this.by.has(n) && !gated(n));
    const out = this.land.outlook(t);
    const doors = line < 0 ? SIDES.map(([dx, dy]) => dx * Math.sin(out) + dy * Math.cos(out) > 0.9) : SIDES.map((_, k) => k % 2 !== line % 2);
    return SIDES.map((side, k) => ({ side, door: doors[k] && !this.by.has(beside[k]), n: beside[k] })).filter(
      ({ n }) => !(this.by.has(n) && gated(n) && n < t),
    );
  }

  /** Somebody went through the gate on tile t. */
  pass(t, time) {
    if (this.by.has(t)) this.all.find((piece) => piece.t === t).passed = time;
  }

  /** The pieces as they are at this moment. */
  look({ now, moves, groups }, dt) {
    for (const piece of this.all) {
      const goal = moves.time - piece.passed < PASSES ? 1 : 0;
      piece.swing += (goal - piece.swing) * (1 - Math.exp(-dt * 8));
      piece.open = piece.swing;
      const age = (moves.time - piece.blow) / TREMBLES;
      piece.jolt = age < 1 ? 0.12 * (1 - age) * Math.sin(age * 24) : 0;
      if (piece.tower) piece.colour = rgb(groups.colour(groups.holder(piece.t, this.land.width))).map((c) => c / 255);
    }
    return this.all;
  }

  /** How high a wall on tile t reaches, or 0. */
  top(t) {
    return (this.high?.get(t) ?? 0) * LIFT;
  }

  /** How high above the ground somebody on tile t stands, in tiles. */
  deck(t) {
    const row = this.by.get(t);
    if (row === undefined || this.all.find((piece) => piece.t === t).gate) return 0;
    return this.high.get(t) * LIFT;
  }
}
