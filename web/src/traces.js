// Splinters, boards, crumbs and dust: what a blow throws up and what stays on the ground.

import { Model, Rows } from "./gl.js";
import { DRIES, DUST_LASTS, FALLS } from "./past.js";
import { Solid, own, programs } from "./solids.js";

const WIDE = 12;
const CRUMB = 0.05; // tiles across

const CHIP = `
layout(location = 6) in vec4 size4; // length, thickness, spin while it flies, how much of it is left
void main() {
  vec3 p = point * vec3(size4.y, size4.y * 0.6, size4.x);
  float s = sin(size4.z), c = cos(size4.z);
  p.yz = vec2(p.y * c - p.z * s, p.z * c + p.y * s);
  vec3 n = vec3(facing.x, facing.y * c - facing.z * s, facing.z * c + facing.y * s);
  settle(p, n, size4.w);
}`;

/** A cloud is never too small to be seen from afar, and thins out as it grows. */
const CLOUD = `
layout(location = 6) in vec4 age; // how old, from 0 to 1, and its least size in pixels
void main() {
  float grows = 1.0 - pow(1.0 - age.x, 3.0);
  vec3 p = point * (0.35 + 0.65 * grows);
  p.y += 0.5 * grows;
  settle(p, facing, age.y > 0.0 ? visible(spot.w, age.y) : spot.w);
  fade = 0.62 + 0.38 * age.x;
}`;

/** Ground that is dark with water, and dries. */
const STAIN = `
layout(location = 6) in vec4 age;
void main() {
  settle(point, facing, spot.w);
  fade = 1.0 - 0.34 * (1.0 - age.x);
}`;

function puff() {
  const solid = new Solid();
  for (const [x, y, z, r] of [[0, 0, 0, 0.62], [0.55, -0.1, 0.2, 0.42], [-0.45, 0.05, 0.35, 0.45], [0.05, 0.1, -0.55, 0.4]])
    solid.ball([x, y, z], [r, r * 0.85, r], own(), { sides: 7, rows: 4 });
  return solid;
}

export class Traces {
  constructor(gl) {
    this.gl = gl;
    const both = (solid, shape, how) => ({
      programs: programs(gl, shape, how),
      model: new Model(gl, solid, WIDE),
      rows: new Rows(WIDE),
    });
    this.chips = both(new Solid().box([-0.5, -0.5, -0.5], [0.5, 0.5, 0.5], own()), CHIP);
    this.clouds = both(puff(), CLOUD, { veils: true });
    const pool = new Solid().ball([0, 0.012, 0], [0.62, 0.012, 0.5], "#2c2f33", { sides: 13, rows: 1, to: 0.5 });
    this.stains = both(pool.ball([0.38, 0.012, 0.3], [0.24, 0.01, 0.2], "#2c2f33", { sides: 9, rows: 1, to: 0.5 }), STAIN, { veils: true });
    this.all = [this.chips, this.clouds, this.stains];
  }

  gather({ past, moves, now, camera }) {
    this.chips.rows.clear();
    this.clouds.rows.clear();
    this.stains.rows.clear();
    for (const b of past.bits) {
      const t = Math.min(moves.time - b.born, b.airs);
      const flies = t < b.airs;
      const x = b.x + b.fly[0] * t;
      const y = b.y + b.fly[2] * t;
      if (!camera.sees(x, y)) continue;
      const thick = b.long ? 0.03 + 0.12 * b.long : CRUMB;
      const high = flies ? b.start + b.fly[1] * t - (FALLS / 2) * t * t : b.rest.ground + thick * 0.3;
      const left = Math.min(1, ((b.lasts - now.tick + b.since) / b.lasts) * 6); // small at the end
      this.chips.rows.add(x, high, y, 1, ...b.colour, b.turn, b.long || CRUMB, thick, flies ? t * 14 : 0, left);
    }
    for (const d of past.dust) {
      if (moves.time >= d.born && camera.sees(d.x, d.y))
        this.clouds.rows.add(d.x, past.land.at(d.x, d.y) + d.up, d.y, d.size, ...d.colour, d.turn, (moves.time - d.born) / DUST_LASTS, d.shows ? 9 : 0, 0, 0);
    }
    for (const { t, since } of past.stains) {
      const [x, y] = past.land.centre(t);
      if (camera.sees(x, y)) this.stains.rows.add(x, past.land.at(x, y) + 0.01, y, 1, 1, 1, 1, t, (now.tick - since) / DRIES, 0, 0, 0);
    }
    for (const { model, rows } of this.all) model.load(rows);
  }

  draw(scene) {
    const { programs: pair, model } = this.chips;
    if (!model.copies) return;
    (scene.shading ? pair.shade : pair.lit).use({ ...scene, snowy: 0 });
    model.draw();
  }

  /** Call after everything that is solid. */
  veil(scene) {
    const { gl } = this;
    if (!this.clouds.model.copies && !this.stains.model.copies) return;
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    for (const { programs: pair, model } of [this.stains, this.clouds]) {
      if (!model.copies) continue;
      pair.lit.use({ ...scene, snowy: 0 });
      model.draw();
    }
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
