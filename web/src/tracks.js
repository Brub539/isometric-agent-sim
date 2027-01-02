// Carts, and the tracks on which they bring ore from a mine to the store of its village. What is below ground of them, the
// rails, is drawn in below.js.

import { TONES, cart, lumps } from "./below.js";
import { Model, Rows } from "./gl.js";
import { RISE } from "./land.js";
import { COPY, STANDING, Solid, programs } from "./solids.js";

const HEAD = 14; // numbers of a mine before those of its track: see `tracks` in the engine
const [NAMES, CARRIES] = ["village mouth step out hauled made cell along way lode load by drawn".split(" "), 0.25];
const [WOOD, DARK, IRON, PEG] = ["#8a6a48", "#6b4f37", "#8b8f96", "#d8c49a"];
const NEARBY = 90;
const GAUGE = 0.13; // from the middle of the track to either rail
const OFF = 0.05; // of a tile that a ramp begins before the edge of the higher ground
const EASES = 9; // how fast a cart gets to where it is, for each second

/** What the engine tells about all mines, as objects. */
export function tracksOf(numbers) {
  const all = [];
  for (let k = 0; numbers && k + HEAD <= numbers.length; ) {
    const line = Object.fromEntries(NAMES.map((name, n) => [name, numbers[k + n]]));
    const many = numbers[k + HEAD - 1];
    line.path = Array.from({ length: many }, (_, n) => ({ t: numbers[k + HEAD + 2 * n], sound: numbers[k + HEAD + 2 * n + 1] }));
    all.push(line);
    k += HEAD + 2 * many;
  }
  return all;
}

/** Where one is so many tiles along a track, and how high. It stays on the higher ground up to its edge, and a ramp leads down from there. */
export function spot(land, path, along) {
  const n = Math.max(0, Math.min(path.length - 1, Math.floor(along)));
  const s = Math.max(0, Math.min(1, along - n));
  const [a, b] = [path[n].t, path[Math.min(n + 1, path.length - 1)].t];
  const [[ax, ay], [bx, by]] = [land.centre(a), land.centre(b)];
  const [x, y] = [ax + (bx - ax) * s, ay + (by - ay) * s];
  const [from, to] = [land.at(ax, ay), land.at(bx, by)];
  const edge = from > to ? 0.5 - OFF : 0.5 + OFF;
  const k = from > to ? Math.max(0, s - edge) / (1 - edge) : Math.min(1, s / edge);
  return { x, y, high: Math.max(land.at(x, y), from + (to - from) * k), way: Math.atan2(bx - ax, by - ay) };
}

/** Rails on sleepers, as far as they are laid, on posts where a ramp stands off the ground, and pegs where they are still to come. */
function track(land, path, [ox, oy], low) {
  const solid = new Solid();
  const put = (along, side = 0, up = 0) => {
    const { x, y, high, way } = spot(land, path, along);
    return [x - ox + side * Math.cos(way), high - low + up, y - oy - side * Math.sin(way)];
  };
  const last = path.length - 1;
  const laid = (along) => path[Math.round(along)].sound >= CARRIES;
  const PIECE = 0.25;
  for (let s = 0; s < last - 1e-6; s += PIECE) {
    const mid = s + PIECE / 2;
    if (!laid(mid)) {
      if (s % 0.5 === 0) for (const side of [-0.2, 0.2]) solid.rod(put(mid, side, 0), put(mid, side, 0.13), [0.016, 0.012], PEG, { sides: 4 });
      continue;
    }
    for (const side of [-GAUGE, GAUGE]) solid.rod(put(s, side, 0.055), put(s + PIECE, side, 0.055), [0.02, 0.02], IRON, { sides: 4, caps: false });
    for (const at of [s + 0.06, s + 0.185]) solid.rod(put(at, -0.22, 0.022), put(at, 0.22, 0.022), [0.028, 0.028], at > mid ? WOOD : DARK, { sides: 4 });
    const here = spot(land, path, mid);
    const off = here.high - land.at(here.x, here.y);
    if (off > 0.06) for (const side of [-0.15, 0.15]) solid.rod(put(mid, side, -off), put(mid, side, 0), [0.026, 0.026], DARK, { sides: 4, caps: false });
  }
  return solid;
}

/** Two shafts, from the cart to the animal before it. */
function shafts() {
  const solid = new Solid();
  for (const x of [-0.17, 0.17]) solid.rod([x, 0.2, 0.25], [x * 1.1, 0.42, 1.0], [0.018, 0.016], WOOD, { sides: 5 });
  return solid;
}

export class Tracks {
  constructor(gl) {
    Object.assign(this, { gl, programs: programs(gl, STANDING), ways: new Map(), rolled: new Map(), then: 0 });
    this.things = Object.entries({ cart: cart(), lumps: lumps(), shafts: shafts() }).map(([name, solid]) => [name, { model: new Model(gl, solid, COPY), rows: new Rows(COPY) }]);
    this.rows = Object.fromEntries(this.things.map(([name, { rows }]) => [name, rows]));
  }

  gather(view) {
    const { now, land, camera, stack } = view;
    this.things.forEach(([, { rows }]) => rows.clear());
    const since = Math.min(0.25, Math.max(0, view.moves.time - this.then));
    this.then = view.moves.time;
    const lines = now.lines ?? [];
    for (const key of this.ways.keys()) if (!lines.some((line) => line.mouth === key)) this.ways.delete(key);
    for (const line of lines) {
      if (!stack?.on) this.lay(view, line);
      if (line.made >= 1) this.roll(view, line, since);
    }
    if (stack?.on) for (const { rows, model } of this.ways.values()) (rows.clear(), model.load(rows, camera));
    this.things.forEach(([, { model, rows }]) => model.load(rows, camera));
  }

  /** The track itself is made anew when something about it has changed. */
  lay({ land, camera }, { mouth, path }) {
    if (path.length < 2) return this.ways.delete(mouth);
    const name = path.map(({ t, sound }) => `${t}${sound >= CARRIES ? "+" : ""}${land.at(...land.centre(t)).toFixed(2)}`).join();
    let way = this.ways.get(mouth);
    const middle = land.centre(path[path.length >> 1].t);
    if (way?.name !== name) {
      way = { name, low: land.at(...middle), rows: new Rows(COPY) };
      way.model = new Model(this.gl, track(land, path, middle, way.low), COPY);
      this.ways.set(mouth, way);
    }
    way.rows.clear();
    way.rows.add(middle[0], way.low, middle[1], -1, 1, 1, 1, 0);
    way.model.load(way.rows);
  }

  /** The cart, where somebody pushes it, an ox pulls it or it was left. */
  roll(view, line, since) {
    const { land, camera, stack, now, moves } = view;
    const { cell, by, load, lode } = line;
    const put = (x, high, y, way, size = 1) => {
      this.rows.cart.add(x, high, y, -size, 1, 1, 1, way);
      if (load > 0) this.rows.lumps.add(x, high + 0.3, y, 0.7 + 0.2 * Math.sqrt(load), ...(TONES[lode] ?? TONES[5]), way);
    };
    if (cell >= 0) {
      if (!stack?.on) return;
      const at = by >= 0 && now.below[by] === cell ? view.beneath(by) : null;
      if (at) {
        const way = moves.bodies[by]?.heading ?? 0;
        if (at.seen) put(at.x + 0.42 * Math.sin(way), at.high, at.y + 0.42 * Math.cos(way), way);
        return;
      }
      const [t, z] = stack.place(cell);
      if (z <= stack.cut && stack.cuts(t) && stack.top(t).high === z) put(land.centre(t)[0], z * RISE + 0.05, land.centre(t)[1], 0);
      return;
    }
    const path = line.path.length ? line.path : [{ t: line.mouth }];
    if (stack?.on && stack.cuts(line.mouth)) return;
    const was = this.rolled.get(line.mouth);
    const near = was !== undefined && Math.abs(was - line.along) < 3;
    const along = near ? was + (line.along - was) * Math.min(1, EASES * since) : line.along;
    this.rolled.set(line.mouth, along);
    const { x, y, high, way } = spot(land, path, along);
    if (!camera.sees(x, y)) return;
    const turn = line.way < 0 ? way + Math.PI : way;
    put(x, high + 0.045, y, turn);
    if (line.drawn > 0) this.rows.shafts.add(x, high + 0.045, y, -1, 1, 1, 1, turn);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    program.use({ ...scene, snowy: 0, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of this.ways.values()) if (model.copies) model.draw(scene);
    this.things.forEach(([, { model }]) => model.copies && model.draw(scene));
  }
}
