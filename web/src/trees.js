// Forest: trees in groups wherever the ground is forest and nobody has built or dug. Scenery, but it stands
// for something real: wood to build with, and cover.

import { Model, Rows } from "./gl.js";
import { FOREST, MARSH } from "./names.js";
import { COPY, STANDING, Solid, own, programs } from "./solids.js";
import { chance, mix, rgb } from "./theme.js";

const SHORT = 0.3; // of their size while the grid shows
const WOOD = "#6b4f3a";
const TWIG = "#7d6655";
const COLD = 14; // C, yearly mean, below which firs grow
const [BARREN, LYING] = [2, 3]; // places of the leafless and of fallen trunks among the kinds of trees
const EACH = 3; // trees on a tile of forest, at most
const SAPLING = 0.2; // size of the youngest, next to a grown tree
const SMOULDERS = 4; // ticks after which they are looked at anew where trees were cut or burn
const LATELY = 0.5; // and seconds, however fast the clock runs
const FELLED = 0.15; // of the wood on a tile
const BROWN = rgb(TWIG).map((c) => c / 255);
const BLACK = [0.13, 0.11, 0.1]; // what fire leaves of them
const EVERY = 40; // ticks after which their leaves are coloured anew
const LIES = 0.05; // of the wood on a tile, from where on a trunk shows that fell
const AGED = 0.35; // how much larger the oldest are than the youngest that are full grown
const MOSS = rgb("#6d7355").map((c) => c / 255);
const CLEARED = 1.6; // tiles: how wide a view is opened towards what is being looked at
const LEAVES = [["#6f9f56", "#8fb35f"], ["#4a7a63", "#5b8a6c"]].map((pair) => pair.map(rgb));
const BARE = [0.63, 0.93]; // of the year: from when until when leaves are gone, give or take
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

// Where the boughs of a leafless tree end.
const BOUGHS = [[0.32, 1.02, 0.12], [-0.3, 1.08, 0.18], [-0.1, 0.98, -0.32], [0.05, 1.32, 0.03]];

/** Leafless, with twigs for whoever is near. */
function barren() {
  const solid = new Solid().rod([0, 0, 0], [0, 0.62, 0], [0.085, 0.055], own(), { sides: 5, caps: false });
  BOUGHS.forEach(([x, y, z], k) => {
    const [foot, thin] = [0.42 + 0.06 * k, { sides: 4, caps: false }];
    solid.rod([0, foot, 0], [x, y, z], [0.042, 0.01], own(), thin);
    const fork = [x * 0.5, (foot + y) / 2, z * 0.5];
    solid.rod(fork, [x * 0.55 - z * 0.6, y + 0.04, z * 0.55 + x * 0.6], [0.026, 0.006], own(), thin);
    solid.rod(fork, [x * 1.25 + z * 0.3, y - 0.22, z * 1.25 - x * 0.3], [0.022, 0.006], own(), thin);
  });
  return solid;
}

/** A trunk that fell, with stumps of its boughs. */
function trunk() {
  const solid = new Solid().rod([-0.52, 0.09, 0], [0.5, 0.06, 0.05], [0.095, 0.05], own(), { sides: 6 });
  solid.rod([0.05, 0.08, 0], [0.24, 0.3, 0.14], [0.035, 0.012], own(), { sides: 4, caps: false });
  solid.rod([0.22, 0.07, 0.02], [0.42, 0.12, -0.24], [0.03, 0.01], own(), { sides: 4, caps: false });
  return solid.rod([-0.52, 0.0, 0], [-0.6, 0.16, 0], [0.13, 0.1], own("#d9c9ae"), { sides: 5 });
}

function trunkFar() {
  return new Solid().rod([-0.52, 0.08, 0], [0.5, 0.06, 0.05], [0.1, 0.06], own(), { sides: 3, caps: false });
}

function barrenFar() {
  const thin = { sides: 3, caps: false };
  const solid = new Solid().rod([0, 0, 0], [0, 0.62, 0], [0.09, 0.07], own(), thin);
  for (const [x, y, z] of BOUGHS) solid.rod([0, 0.48, 0], [x, y, z], [0.06, 0.015], own(), thin);
  return solid;
}

/** The same from afar, where nobody could count the leaves: a quarter of the corners. */
function shapes() {
  const far = new Solid().rod([0, 0, 0], [0, 0.6, 0], [0.09, 0.07], WOOD, { sides: 3, caps: false });
  far.ball([0, 0.86, 0], [0.5, 0.48, 0.5], own("#f3f5f1"), { sides: 6, rows: 3 });
  const fir = new Solid().rod([0, 0, 0], [0, 0.3, 0], [0.08, 0.07], WOOD, { sides: 3, caps: false });
  for (const [low, wide, high] of [[0.22, 0.4, 1.0], [0.75, 0.27, 1.4]])
    fir.rod([0, low, 0], [0, high, 0], [wide, 0], own(), { sides: 5, caps: false });
  return [far, fir, barrenFar(), trunkFar()];
}

/** The trees on a tile of forest: each has its place, and the more wood there is the more have grown. */
export function stands(land, t, wood = 1) {
  const number = Math.round(EACH * chance((t % land.width) >> 1, (t / land.width) >> 1) ** 0.7);
  return Array.from({ length: number }, (_, k) => ({
    at: land.centre(t).map((c, side) => c + chance(t, 10 + 2 * k + side) - 0.5),
    size: Math.min(1, Math.max(0, wood * number - k)),
  }));
}

/** The one that people planted on a tile. */
export const planted = (land, t, wood) => ({ at: land.centre(t), size: Math.min(1, wood) });

export class Trees {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    const simple = shapes();
    this.kinds = [broadleaf(), fir(), barren(), trunk()].map((solid, k) => ({
      near: new Model(gl, solid, COPY),
      far: new Model(gl, simple[k], COPY),
      rows: new Rows(COPY),
      all: [],
    }));
  }

  /** Only those that can be seen are drawn. */
  gather(view, dt, still) {
    // While somebody looks for a place to build they are cut short, so that one sees the squares.
    const short = view.grid?.low ? SHORT : 1;
    if (!this.plant(view) && still && this.short === short) return;
    this.short = short;
    for (const kind of this.kinds) {
      const { rows, all } = kind;
      kind.model = view.camera.distant ? kind.far : kind.near;
      rows.clear();
      for (const tree of all) if (view.camera.sees(tree[0], tree[2])) {
        const [x, high, y, size, ...rest] = tree;
        rows.add(x, high, y, size * short, ...rest);
      }
      kind.model.load(rows, view.camera);
    }
  }

  /** Works out anew where trees stand and in which colour, if anything has changed. Returns whether it has. */
  plant({ now, land, year, built: homes, moves }) {
    const known = this.land === land && this.homes === homes;
    const since = Math.abs(now.tick - this.tick);
    const lately = since < SMOULDERS || moves.time - this.time < LATELY || now.trees === this.woods;
    if (known && since < EVERY && (lately || !this.felled(now))) return false;
    this.time = moves.time;
    // Not in the same frame in which the ground is painted.
    Object.assign(this, { land, homes, tick: known ? now.tick : now.tick - (EVERY >> 1) });
    const built = new Set(now.house.filter((_, h) => now.strength[h] > 0));
    const autumn = Math.max(0, 1 - Math.abs(year - 0.55) / 0.2);
    this.woods = now.trees;
    this.kinds.forEach((kind) => (kind.all = []));
    land.kind.forEach((kind, t) => {
      const wood = now.trees?.[t] ?? (kind === FOREST ? 1 : 0);
      if (built.has(t) || now.beds.has(t)) return;
      if (now.fallen?.[t] > LIES) this.lie(t, now.fallen[t]);
      if (kind === MARSH || !(wood > 0 || now.char.has(t))) return;
      const aged = 1 + AGED * (Math.min(1, now.old?.[t] ?? 0.5) - 0.5);
      const [dark, burnt] = [0.8 * (now.char.get(t) ?? 0), now.char.has(t)];
      if (kind === FOREST)
        stands(land, t, wood).forEach(({ at, size }, k) => {
          const large = (0.75 + 0.5 * chance(t, 30 + k)) * aged;
          if (size > SAPLING) this.stand(t, k, at, large * size, autumn, year, dark);
          else if (burnt) this.snag(t, k, at, large);
          else if (size > 0) this.stand(t, k, at, large * SAPLING, autumn, year);
        });
      else if (wood > 0) {
        const { at, size } = planted(land, t, wood);
        this.stand(t, 0, at, SAPLING + (1 - SAPLING) * size, autumn, year, dark);
      }
    });
    return true;
  }

  /** Whether somewhere much less stands than at the last look: people cut it, or it burns. */
  felled({ trees }) {
    return trees?.some((wood, t) => wood < this.woods[t] - FELLED) ?? false;
  }

  /** What lies on tile t of trees that fell: the longer it has lain the smaller and the greener. */
  lie(t, much) {
    const [x, y] = this.land.centre(t).map((c, side) => c + 0.5 * (chance(t, 90 + side) - 0.5));
    const size = 0.5 + 0.6 * Math.min(1, much);
    this.kinds[LYING].all.push([x, this.land.at(x, y), y, size, ...mix(MOSS, BROWN, Math.min(1, 1.5 * much)), chance(t, 92) * 6]);
  }

  /** What a fire leaves of a tree. */
  snag(t, k, [x, y], size) {
    this.kinds[BARREN].all.push([x, this.land.at(x, y) - 0.03, y, size * 0.85, ...BLACK, chance(t, 70 + k) * 6]);
  }

  /** One tree, the k-th on its tile. `dark`: how much soot is on it. */
  stand(t, k, [x, y], size, autumn, year, dark = 0) {
    const { land } = this;
    const kind = land.warmth[t] < COLD ? 1 : 0;
    const leaf = mix(...LEAVES[kind], chance(t, 40 + k));
    const turns = kind ? 0 : autumn * (0.5 + 0.5 * chance(t, 50 + k));
    const colour = mix(leaf, mix(...AUTUMN, chance(t, 60 + k)), turns).map((c) => c / 255);
    const shift = 0.05 * (chance(t, 80 + k) - 0.5); // not all on one day
    const bare = !kind && year > BARE[0] + shift && year < BARE[1] + shift;
    this.kinds[bare ? BARREN : kind].all.push([x, land.at(x, y) - 0.03, y, size, ...mix(bare ? BROWN : colour, BLACK, dark), chance(t, 70 + k) * 6]);
  }

  draw(scene) {
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    const clearing = [...scene.interest.slice(0, 2), CLEARED, scene.interest[2]];
    program.use({ ...scene, snowy: 1, sway: 1, nearby: 1e4, clearing });
    this.kinds.forEach(({ model }) => model.draw(scene));
  }
}
