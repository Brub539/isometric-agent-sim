// Plots: ground that people work. A bed of dark, ridged earth with a low bank wherever it ends, so that
// one sees how far it goes. Beds side by side are one field. When nothing grows any more the bed lies
// bare, and grass takes it back.

import { Model, Rows } from "./gl.js";
import { DAY } from "./names.js";
import { Solid, own, programs } from "./solids.js";
import { mix, rgb } from "./theme.js";

const WIDE = 16;
export const TENDED = 0.08; // care from which a plant is part of a plot
const SOWN = -2; // where a plant comes from that somebody sowed, as in the engine
const BARE = 1.5 * DAY; // ticks after which grass has taken back a bed
export const RIDGES = [-1 / 3, 0, 1 / 3]; // across a tile, where the crops stand
export const RIDGE = 0.085; // tiles above the ground
const FURROW = 0.02;
const [DRY, WET] = ["#9c7a55", "#5f4530"].map(rgb);
const TURF = own("#ffffff");
const NEARBY = [50, 75]; // tiles from the eye between which beds sink into the colour of the ground
const CORNERS = [[-0.5, -0.5], [0.5, -0.5], [-0.5, 0.5], [0.5, 0.5]];
const BANK = 100; // parts from 100: the bank on each side: right, far, left, near

/** Whether people look after a plant: they sowed it, or they have tended it of late. */
export const kept = (now, k) => now.biomass[k] > 0 && (now.care[k] > TENDED || now.sown[k] === SOWN);

/** Which tiles are beds, and how much of each is left, from 1 while something is grown there to 0. */
export class Fields {
  constructor() {
    this.last = new Map();
  }

  read(now) {
    now.plant.forEach((t, k) => kept(now, k) && this.last.set(t, now.tick));
    now.trees?.tile.forEach((t, k) => now.trees.size[k] > 0 && this.last.set(t, now.tick));
    now.beds = new Map();
    for (const [t, tick] of this.last) {
      const left = 1 - (now.tick - tick) / BARE;
      if (left <= 0 || now.home[t] >= 0) this.last.delete(t);
      else now.beds.set(t, left);
    }
  }
}

/** How high the earth lies across a bed: ridges with furrows between them. */
const profile = (z) => FURROW + (RIDGE - FURROW) * (0.5 + 0.5 * Math.cos(z * 6 * Math.PI)) ** 0.8;

function bed() {
  const solid = new Solid();
  const [along, across] = [4, 18];
  const at = (i, j) => {
    const [x, z] = [-0.5 + i / along, j / across - 0.5];
    const slope = (profile(z + 0.01) - profile(z - 0.01)) / 0.02;
    const crumbs = 0.008 * Math.sin(i * 5.1 + j * 2.3) * (i % along ? 1 : 0);
    return [[x, profile(z) + crumbs, z], [0, 1 / Math.hypot(1, slope), -slope / Math.hypot(1, slope)]];
  };
  solid.weave(along, across, at, own());
  [[0.5, 0, 0], [0, -0.5, 1], [-0.5, 0, 0], [0, 0.5, 1]].forEach(([x, z, lies], k) => {
    const [a, b] = lies ? [[-0.54, 0, z], [0.54, 0, z]] : [[x, 0, -0.54], [x, 0, 0.54]];
    solid.part(BANK + k).rod(a, b, [0.07, 0.07], TURF, { sides: 7 });
  });
  return solid;
}

/** The bed follows the ground: beds side by side have the same height where they meet. A bank stands only
 * where the field ends. */
const LIES = `
layout(location = 6) in vec4 corners; // how high the ground is there: north-west, north-east, south-west, south-east
layout(location = 7) in vec4 more; // on which sides the field ends, how much is left, a bump in the middle
void main() {
  float far = smoothstep(${NEARBY[0]}.0, ${NEARBY[1]}.0, distance(eye, spot.xyz));
  vec3 p = point;
  int side = int(part) - ${BANK};
  if (side >= 0 && (int(more.x) >> side) % 2 == 0) p.y = -0.2;
  p.y = p.y * (1.0 - far) * (0.35 + 0.65 * more.y) - 0.12 * far - 0.09 * (1.0 - more.y);
  vec2 k = clamp(p.xz + 0.5, 0.0, 1.0);
  p.y += mix(mix(corners.x, corners.y, k.x), mix(corners.z, corners.w, k.x), k.y) + more.z * 16.0 * k.x * (1.0 - k.x) * k.y * (1.0 - k.y);
  vec2 rises = vec2(corners.y + corners.w - corners.x - corners.z, corners.z + corners.w - corners.x - corners.y) / 2.0;
  settle(p, normalize(facing - vec3(rises.x, 0, rises.y)), 1.0);
  if (side >= 0) tone = mix(dress.rgb, vec3(0.66, 0.66, 0.42), 0.6);
}`;

export class Plots {
  constructor(gl) {
    this.programs = programs(gl, LIES);
    this.model = new Model(gl, bed(), WIDE);
    this.rows = new Rows(WIDE);
  }

  gather({ now, land, camera }) {
    this.rows.clear();
    const w = land.width;
    if (!camera.distant)
      for (const [t, left] of now.beds) {
        const [x, y] = land.centre(t);
        if (!camera.sees(x, y)) continue;
        const earth = mix(DRY, WET, Math.min(1, now.moist[t] * 1.3)).map((c) => c / 255);
        const ends = [t + 1, t - w, t - 1, t + w].reduce((sum, n, k) => sum + (now.beds.has(n) ? 0 : 1 << k), 0);
        const high = land.at(x, y);
        const corners = CORNERS.map(([u, v]) => land.at(x + u, y + v) - high);
        // Where the ground swells between the corners, the bed does too.
        const [nw, ne, sw, se] = corners;
        const bump = Math.max(-(nw + ne + sw + se) / 4, ...CORNERS.map(([u, v]) => {
          const [a, b] = [0.5 + u / 2, 0.5 + v / 2];
          const flat = (nw * (1 - a) + ne * a) * (1 - b) + (sw * (1 - a) + se * a) * b;
          return (land.at(x + u / 2, y + v / 2) - high - flat) * 1.78;
        }));
        this.rows.add(x, high + 0.022, y, 1, ...earth, 0, ...corners, ends, left, Math.max(0, bump), 0);
      }
    this.model.load(this.rows);
  }

  draw(scene) {
    if (!this.model.copies) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use({ ...scene, snowy: 1 });
    this.model.draw();
  }
}
