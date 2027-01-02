// The reeds of a swamp: tall tufts with brown heads, thinner where people cut them.

import { Model, Rows } from "./gl.js";
import { MARSH } from "./names.js";
import { COPY, STANDING, Solid, own, programs } from "./solids.js";
import { chance, mix, rgb } from "./theme.js";

const [GREEN, STRAW, WITHERED] = ["#7f9a4a", "#b3a45c", "#b8a46b"].map(rgb);
const TUFTS = 3; // on a tile
const FAR = 6; // pixels to a tile below which one larger tuft stands for all of them
const SPARSE = 0.12; // how much has to stand for any to be drawn
const BLADES = 8;
const CUT = 0.15; // tiles around a short one that it takes

function tuft() {
  const solid = new Solid();
  for (let k = 0; k < BLADES; k++) {
    const [turn, far] = [k * 2.4, 0.05 + 0.15 * Math.sqrt(k / BLADES)];
    const [x, z] = [far * Math.cos(turn), far * Math.sin(turn)];
    const high = 0.72 + 0.36 * ((k * 5) % 7) / 7;
    const top = [2.1 * x, high, 2.1 * z];
    solid.rod([x, 0, z], top, [0.022, 0.006], own("#f4f3e6"), { sides: 3, caps: false });
    if (k % 3 === 0) solid.rod([1.9 * x, high * 0.8, 1.9 * z], [2.1 * x, high * 1.02, 2.1 * z], [0.03, 0.026], "#6b4a2e", { sides: 4 });
  }
  return solid;
}

export class Reeds {
  constructor(gl) {
    this.programs = programs(gl, STANDING);
    this.model = new Model(gl, tuft(), COPY);
    this.rows = new Rows(COPY);
  }

  gather({ now, land, camera, year, room }, dt, still) {
    if (!land.bog?.length || still) return;
    this.rows.clear();
    // Green in summer, straw from autumn on.
    const dry = Math.max(0, Math.min(1, year > 0.4 ? (year - 0.45) / 0.15 : (0.1 - year) / 0.08));
    const few = 1 / (camera.pixel * camera.now.far) < FAR;
    for (const t of land.bog) {
      const much = now.trees?.[t] ?? 1;
      if (land.kind[t] !== MARSH || much < SPARSE || now.home[t] >= 0) continue;
      const [cx, cy] = land.centre(t);
      if (!camera.sees(cx, cy)) continue;
      for (let k = 0; k < (few ? 1 : Math.ceil(TUFTS * much)); k++) {
        const [x, y] = [cx + 0.86 * (chance(t, 120 + k) - 0.5), cy + 0.86 * (chance(t, 130 + k) - 0.5)];
        // Beside a home they are kept short, and nowhere do they stand in the way to a door.
        const yard = room.near(x, y).length > 0;
        if (yard && (k > 0 || room.blocks(x, y, CUT) || room.far(x, y) < CUT)) continue;
        const green = mix(mix(GREEN, STRAW, 0.6 * chance(t, 140 + k)), WITHERED, dry);
        this.rows.add(x, land.at(x, y) - 0.02, y, (few ? 1.3 : yard ? 0.35 : 0.75) + (yard ? 0.15 : 0.45) * chance(t, 150 + k), ...green.map((c) => c / 255), chance(t, 160 + k) * 6.28);
      }
    }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (!this.rows.length) return;
    const program = scene.shading ? this.programs.shade : this.programs.lit;
    const [x, y, clear, wide = 0.8] = scene.interest;
    const clearing = [x, y, wide, clear];
    program.use({ ...scene, sway: 1.6, nearby: 90, clearing });
    this.model.draw(scene);
  }
}
