// Plots: ground that people work. A bed of dark, ridged earth with a low bank wherever it ends, so that
// one sees how far it goes. Beds side by side are one field. When nothing grows any more the bed lies
// bare, and grass takes it back.

import { Model, Rows } from "./gl.js";
import { FINE } from "./land.js";
import { DAY } from "./names.js";
import { Solid, own, programs } from "./solids.js";
import { HEIGHTS } from "./terrain.js";
import { clamp, mix, rgb } from "./theme.js";

const WIDE = 12;
export const TENDED = 0.08; // care from which a plant is part of a plot
const SOWN = -2; // where a plant comes from that somebody sowed, as in the engine
const BARE = 1.5 * DAY; // ticks after which grass has taken back a bed
export const RIDGES = [-1 / 3, 0, 1 / 3]; // across a tile, where the crops stand
export const RIDGE = 0.085; // tiles above the ground
const FURROW = 0.02;
const [DRY, WET] = ["#9c7a55", "#6b4e36"].map(rgb);
const TURF = own("#ffffff");
const NEARBY = [85, 110]; // tiles from the eye between which beds sink into the colour of the ground
const BANK = 100; // parts from 100: the bank on each side: right, far, left, near

export const WORKED = 0.1; // how loose the earth is from which on it is a plot
const LOOSE = 0.5; // and from which on it is a bed in good order
const TIRED = 0.35; // what is left in the soil below which it turns pale
const PALE = rgb("#b9a27c");

/** Whether people look after a plant: they sowed it, or they have tended it of late. */
const kept = (now, k) => now.biomass[k] > 0 && (now.care[k] > TENDED || now.sown[k] === SOWN);

/** Which tiles are beds, and how much of each is left, from 1 while it is worked to 0. */
export class Fields {
  constructor() {
    this.last = new Map();
  }

  read(now) {
    if (now.tilled) {
      if (now.tilled !== this.tilled) {
        this.tilled = now.tilled;
        this.beds = new Map();
        now.tilled.forEach((loose, t) => loose > WORKED && now.home[t] < 0 && this.beds.set(t, Math.min(1, loose / LOOSE)));
      }
      now.beds = this.beds;
      return;
    }
    // A world that does not know worked ground: a bed is where something is looked after, and for a while after.
    now.plant.forEach((t, k) => kept(now, k) && this.last.set(t, now.tick));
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
  const [along, across] = [FINE, 6 * FINE]; // its corners lie on those of the ground
  const at = (i, j) => {
    const [x, z] = [i / along - 0.5, j / across - 0.5].map((v) => v * 1.012); // a hair wider, so that no gap shows
    const slope = (profile(z + 0.01) - profile(z - 0.01)) / 0.02;
    const crumbs = 0.008 * Math.sin(i * 5.1 + j * 2.3) * (i % along ? 1 : 0);
    return [[x, profile(z) + crumbs, z], [0, 1 / Math.hypot(1, slope), -slope / Math.hypot(1, slope)]];
  };
  solid.weave(along, across, at, own());
  [[0.5, 0, 0], [0, -0.5, 1], [-0.5, 0, 0], [0, 0.5, 1]].forEach(([x, z, lies], k) => {
    solid.part(BANK + k);
    for (let n = 0; n < FINE; n++) {
      const [a, b] = [n, n + 1].map((m) => (m === 0 ? -0.54 : m === FINE ? 0.54 : m / FINE - 0.5));
      const ends = lies ? [[a, 0, z], [b, 0, z]] : [[x, 0, a], [x, 0, b]];
      solid.rod(...ends, [0.07, 0.07], TURF, { sides: 7, caps: n === 0 || n === FINE - 1 });
    }
  });
  return solid;
}

/** The bed lies on the ground wherever that goes. A bank stands only where the field ends. */
const LIES = `
layout(location = 6) in vec4 more; // on which sides the field ends, how much is left
uniform sampler2D ground;
uniform vec2 size;
${HEIGHTS}
/** The ground as terrain.js draws it, in two triangles for each of its squares. */
float below(vec2 place) {
  vec2 u = place * ${FINE}.0, k = fract(u);
  ivec2 p = ivec2(floor(u));
  float a = height(p), b = height(p + ivec2(1, 0)), c = height(p + ivec2(0, 1)), d = height(p + 1);
  return k.x + k.y < 1.0 ? a + (b - a) * k.x + (c - a) * k.y : d + (c - d) * (1.0 - k.x) + (b - d) * (1.0 - k.y);
}
void main() {
  float far = smoothstep(${NEARBY[0]}.0, ${NEARBY[1]}.0, distance(eye, spot.xyz));
  vec3 p = point;
  int side = int(part) - ${BANK};
  if (side >= 0 && (int(more.x) >> side) % 2 == 0) p.y = -0.2;
  p.y = p.y * (1.0 - far) * (0.35 + 0.65 * more.y) - 0.12 * far - 0.09 * (1.0 - more.y);
  vec2 here = spot.xz + p.xz;
  float floor_ = below(here);
  p.y += floor_ - spot.y;
  vec2 rises = vec2(below(here + vec2(0.1, 0)), below(here + vec2(0, 0.1))) - floor_;
  settle(p, normalize(facing - vec3(rises.x, 0, rises.y) * 10.0), 1.0);
  if (side >= 0) tone = mix(dress.rgb, vec3(0.66, 0.66, 0.42), 0.6);
  // Snow lies in patches on worked earth, so that a field still shows as one.
  float patches = sin(here.x * 5.3 + 1.7 * sin(here.y * 3.1)) * sin(here.y * 4.7 + 1.9 * sin(here.x * 2.3));
  float snow = texture(ground, here / size).a * smoothstep(-0.75, 0.35, patches + 9.0 * (${RIDGE} - point.y));
  tone = mix(tone, vec3(0.95, 0.965, 0.98), snow * (side >= 0 ? 0.95 : 0.85));
}`;

export class Plots {
  constructor(gl) {
    this.programs = programs(gl, LIES);
    this.model = new Model(gl, bed(), WIDE);
    this.rows = new Rows(WIDE);
  }

  gather({ now, land, camera }, dt, still) {
    if (still) return;
    this.rows.clear();
    const w = land.width;
    if (camera.now.far < NEARBY[1])
      for (const [t, left] of now.beds) {
        const [x, y] = land.centre(t);
        if (!camera.sees(x, y)) continue;
        const wet = mix(DRY, WET, Math.min(1, now.moist[t] * 1.3 + (now.doused?.[t] ?? 0)));
        const earth = mix(wet, PALE, 0.8 * clamp(1 - (now.rich?.[t] ?? 1) / TIRED)).map((c) => c / 255);
        const ends = [t + 1, t - w, t - 1, t + w].reduce((sum, n, k) => sum + (now.beds.has(n) ? 0 : 1 << k), 0);
        this.rows.add(x, land.at(x, y), y, 1, ...earth, 0, ends, left, 0, 0);
      }
    this.model.load(this.rows, camera);
  }

  draw(scene) {
    if (!this.model.copies) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use({ ...scene, snowy: 0 });
    this.model.draw(scene);
  }
}
