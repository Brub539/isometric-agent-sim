// Forest: trees in groups wherever the ground is forest and nobody has built. Scenery, but it stands
// for something real: wood to build with, and cover.

import { Model, Rows } from "./gl.js";
import { FOREST } from "./names.js";
import { COPY, STANDING, Solid, own, programs } from "./solids.js";
import { chance, mix, rgb } from "./theme.js";

const WOOD = "#6b4f3a";
const COLD = 14; // C, yearly mean, below which firs grow
const EACH = 3; // trees on a tile of forest, at most
const EVERY = 40; // ticks after which their leaves are coloured anew
const FAR = 62; // tiles of distance from which simple trees will do
const YARD = 1; // tiles around a home without trees
const CLEARED = 1.6; // tiles: how wide a view is opened towards what is being looked at
const LEAVES = [["#6f9f56", "#8fb35f"], ["#4a7a63", "#5b8a6c"]].map((pair) => pair.map(rgb));
const AUTUMN = ["#c9a24f", "#bd7c40"].map(rgb);

function broadleaf() {
  const solid = new Solid();
  solid.rod([0, 0, 0], [0, 0.6, 0], [0.09, 0.06], WOOD, { sides: 5, caps: false });
  solid.ball([0, 0.95, 0], [0.44, 0.42, 0.44], own(), { sides: 7, rows: 5 });
  solid.ball([0.24, 0.72, 0.14], [0.28, 0.24, 0.28], own("#e6ece2"), { sides: 6, rows: 4 });
  return solid.ball([-0.22, 0.78, -0.16], [0.27, 0.24, 0.27], own("#e6ece2"), { sides: 6, rows: 4 });
}

function fir() {
  const solid = new Solid();
  solid.rod([0, 0, 0], [0, 0.3, 0], [0.08, 0.07], WOOD, { sides: 5, caps: false });
  for (const [low, wide, high] of [[0.22, 0.4, 0.82], [0.58, 0.31, 1.1], [0.92, 0.21, 1.4]])
    solid.rod([0, low, 0], [0, high, 0], [wide, 0], own(), { sides: 7 });
  return solid;
}

/** The same from afar, where nobody could count the leaves: a quarter of the corners. */
function shapes() {
  const far = new Solid().rod([0, 0, 0], [0, 0.6, 0], [0.09, 0.07], WOOD, { sides: 3, caps: false });
  far.ball([0, 0.86, 0], [0.5, 0.48, 0.5], own("#f3f5f1"), { sides: 6, rows: 3 });
  const fir = new Solid().rod([0, 0, 0], [0, 0.3, 0], [0.08, 0.07], WOOD, { sides: 3, caps: false });
  for (const [low, wide, high] of [[0.22, 0.4, 1.0], [0.75, 0.27, 1.4]])
    fir.rod([0, low, 0], [0, high, 0], [wide, 0], own(), { sides: 5, caps: false });
  return [far, fir];
}

export class Trees {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const simple = shapes();
    this.kinds = [broadleaf(), fir()].map((solid, k) => ({
      near: new Model(gl, solid, COPY),
      far: new Model(gl, simple[k], COPY),
      rows: new Rows(COPY),
      all: [],
    }));
  }

  /** Only those that can be seen are drawn. */
  gather(view) {
    this.plant(view);
    for (const kind of this.kinds) {
      const { rows, all } = kind;
      kind.model = view.camera.now.far > FAR ? kind.far : kind.near;
      rows.clear();
      for (const tree of all) if (view.camera.sees(tree[0], tree[2])) rows.add(...tree);
      kind.model.load(rows);
    }
  }

  /** Works out anew where trees stand and in which colour, if anything has changed. */
  plant({ now, land, year }) {
    const homes = now.house.filter((_, h) => now.strength[h] > 0).join();
    const known = this.land === land && this.homes === homes;
    if (known && Math.abs(now.tick - this.tick) < EVERY) return;
    Object.assign(this, { land, homes, tick: now.tick });
    const built = new Set(now.house.filter((_, h) => now.strength[h] > 0));
    const autumn = Math.max(0, 1 - Math.abs(year - 0.55) / 0.2);
    this.kinds.forEach((kind) => (kind.all = []));
    land.kind.forEach((kind, t) => {
      if (kind === FOREST && !this.yard(t, built)) this.grow(t, autumn);
    });
  }

  /** Whether a tile lies around a home. */
  yard(t, built) {
    for (let y = -YARD; y <= YARD; y++)
      for (let x = -YARD; x <= YARD; x++) {
        if (built.has(t + y * this.land.width + x)) return true;
      }
    return false;
  }

  grow(t, autumn) {
    const { land } = this;
    const kind = land.warmth[t] < COLD ? 1 : 0;
    const number = Math.round(EACH * chance((t % land.width) >> 1, (t / land.width) >> 1) ** 0.7);
    for (let k = 0; k < number; k++) {
      const [x, y] = land.centre(t).map((c, side) => c + chance(t, 10 + 2 * k + side) - 0.5);
      const size = 0.75 + 0.5 * chance(t, 30 + k);
      const leaf = mix(...LEAVES[kind], chance(t, 40 + k));
      const turns = kind ? 0 : autumn * (0.5 + 0.5 * chance(t, 50 + k));
      const colour = mix(leaf, mix(...AUTUMN, chance(t, 60 + k)), turns).map((c) => c / 255);
      this.kinds[kind].all.push([x, land.at(x, y) - 0.03, y, size, ...colour, chance(t, 70 + k) * 6]);
    }
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    const clearing = [...scene.interest.slice(0, 2), CLEARED, scene.interest[2]];
    program.use({ ...scene, sway: 1, nearby: 1e4, clearing });
    this.kinds.forEach(({ model }) => model.draw());
  }
}
