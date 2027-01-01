// Fish: shoals that swim under the surface of open water and leap out of it now and then, with gulls above them by
// which people find them; and the ones that somebody pulls out into a boat.

import { Model, Rows } from "./gl.js";
import { Solid, own, programs } from "./solids.js";
import { chance, clamp, rgb } from "./theme.js";

/** As in the engine: what each kind is called in the sea and in fresh water, and how long and what colour it is here. */
const KINDS = [
  { names: ["Herring", "Roach"], long: 0.17, colour: "#a9c2cf" },
  { names: ["Cod", "Pike"], long: 0.3, colour: "#8d9468" },
  { names: ["Tuna", "Sturgeon"], long: 0.62, colour: "#3f6488" },
];
const THIN = 0.12; // below this share of its fish a shoal draws no gulls
const FISH = 9; // of a full shoal that show
const GULLS = 2;
const WIDE = 12; // numbers for each shoal
const TAKES = 0.7; // seconds that a caught fish is in the air
const NEAR = 1.7; // tiles from the middle of a shoal within which a tap means it

function shoal() {
  const solid = new Solid();
  for (let k = 0; k < FISH; k++) {
    solid.part(k).ball([0, 0, 0], [0.12, 0.17, 0.5], own("#ffffff", 0.95), { sides: 7, rows: 6 });
    solid.ball([0, -0.045, 0.02], [0.1, 0.13, 0.44], "#e9eef0", { sides: 7, rows: 5 });
    for (const flip of [1, -1]) {
      const tail = [[0, 0, -0.42], [0, 0.2, -0.68], [0, 0.02, -0.56], [0, -0.17, -0.66]];
      const fin = [[0, 0.13, 0.12], [0, 0.3, -0.08], [0, 0.13, -0.18]];
      for (const flat of [tail, fin]) solid.face(flip > 0 ? flat : flat.toReversed(), own("#c9d4d8", 0.9));
    }
  }
  for (let k = 0; k < GULLS; k++) {
    solid.part(20 + k).ball([0, 0, 0], [0.045, 0.04, 0.12], "#fbfbf8", { sides: 6, rows: 4 });
    solid.rod([0, 0, 0.11], [0, -0.01, 0.17], [0.014, 0.004], "#e2a33c", { sides: 4 });
    for (const side of [-1, 1]) {
      solid.part(30 + 10 * (side > 0) + k);
      const wing = [[0, 0.01, 0.06], [0, 0.01, -0.05], [side * 0.3, 0.01, -0.07], [side * 0.17, 0.01, 0.05]];
      solid.face(side > 0 ? wing.toReversed() : wing, "#f2f3f1");
      solid.face((side > 0 ? wing : wing.toReversed()).map(([x, y, z]) => [x, y - 0.006, z]), "#c9cdd0");
    }
  }
  return solid;
}

const SHAPE = `
layout(location = 6) in vec4 how; // how long a fish is, how many show, a number of its own, and how many gulls; or -1 for one that is pulled out
float mixed(float n) { return fract(sin(n * 12.9898 + how.z * 7.31) * 43758.5453); }
void main() {
  vec3 p = point, n = facing;
  float k = mod(part, 10.0);
  bool gull = part > 19.5;
  if (how.w < 0.0) {
    // Out of the water and into the boat.
    p *= part < 0.5 ? how.x : 0.0;
    float bend = 0.5 * sin(time * 22.0);
    p.yz = spin(p.yz, how.y);
    n.yz = spin(n.yz, how.y);
    p.x += bend * p.z * p.z;
  } else if (gull) {
    bool flies = k < how.w;
    float side = part > 39.5 ? 1.0 : part > 29.5 ? -1.0 : 0.0;
    float flap = 0.45 * sin(time * (6.0 + k) + k * 2.0) * (0.35 + 0.65 * step(0.0, sin(time * 0.7 + k * 1.9 + how.z)));
    p *= 0.62;
    if (side != 0.0) { p.y += abs(p.x) * flap; }
    float turn = time * (0.5 + 0.09 * k) + k * 2.1 + how.z;
    float far = 0.7 + 0.3 * k + 0.2 * sin(time * 0.3 + k);
    float bank = 0.35;
    p.xy = vec2(p.x * cos(bank) - p.y * sin(bank), p.y * cos(bank) + p.x * sin(bank));
    p.xz = spin(p.xz, turn + 1.5708);
    n.xz = spin(n.xz, turn + 1.5708);
    p += vec3(far * sin(turn), 1.35 + 0.28 * k + 0.12 * sin(time * 0.9 + k * 3.0), far * cos(turn));
    if (!flies) p = vec3(0);
  } else {
    // Round and round, backs just out of the water, and one after another leaps.
    float turn = time * (0.32 + 0.2 * mixed(k)) * (mod(how.z, 1.0) < 0.5 ? 1.0 : -1.0) + k * 2.399;
    float far = 0.25 + 0.95 * sqrt(mixed(k + 3.0));
    float ahead = mod(how.z, 1.0) < 0.5 ? turn + 1.5708 : turn - 1.5708;
    float leap = fract(time * 0.11 + mixed(k + 9.0)) * 7.0, up = clamp(leap, 0.0, 1.0);
    p.x += 0.12 * sin(time * 9.0 + k * 2.0 + p.z * 4.0) * (0.5 - p.z);
    float pitch = leap < 1.0 ? 1.1 - 2.2 * up : 0.0;
    p.yz = spin(p.yz, -pitch);
    n.yz = spin(n.yz, -pitch);
    p *= how.x;
    p.xz = spin(p.xz, ahead);
    n.xz = spin(n.xz, ahead);
    p += vec3(far * sin(turn), how.x * (4.0 * up * (1.0 - up) * 1.3 - 0.06), far * cos(turn));
    if (k >= how.y) p = vec3(0);
  }
  settle(p, n, spot.w);
}`;

export class Fishes {
  constructor(gl) {
    this.programs = programs(gl, SHAPE);
    this.model = new Model(gl, shoal(), WIDE);
    this.rows = new Rows(WIDE);
    Object.assign(this, { seen: new Map(), air: [], out: [], time: 0 });
  }

  gather({ now, before, blend, fleet, land, camera }, dt) {
    this.rows.clear();
    this.time += dt;
    const { shoals, boats } = now;
    if (shoals && !camera.distant) {
      for (let s = 0; s < shoals.x.length; s++) {
        if (!(shoals.full[s] > 0) || shoals.fish[s] < 1) continue;
        const was = before.shoals?.x.length === shoals.x.length ? before.shoals : shoals;
        const at = (of) => was[of][s] + (shoals[of][s] - was[of][s]) * blend;
        const [x, y, share] = [at("x"), at("y"), shoals.fish[s] / shoals.full[s]];
        // Under the ice nobody sees them.
        if (!camera.sees(x, y) || now.ice?.[land.tile(x, y)]) continue;
        const { long, colour } = KINDS[shoals.kind[s]];
        const show = Math.max(1, Math.round(FISH * clamp(share) * [1, 0.8, 0.45][shoals.kind[s]]));
        this.rows.add(x, land.surface(x, y), y, 1, ...paint(colour), 0, long, show, chance(s, 5) * 6, share > THIN ? 1 + Math.round(clamp(share)) : 0);
      }
    }
    if (boats) this.landed(boats, fleet, camera, land);
    if (now.holes) this.pulled(now.holes, camera, land);
    this.model.load(this.rows, camera);
  }

  /** What was pulled out since the last look flies into the boat. */
  landed(boats, fleet, camera, land) {
    for (const boat of fleet.rows) {
      if (!boat) continue;
      const last = boats.landed_at[boat.b];
      if (this.seen.has(boat.id) && last > this.seen.get(boat.id) && boats.landed[boat.b] >= 0) this.air.push({ boat, kind: boats.landed[boat.b], since: this.time, side: chance(boat.id, last) < 0.5 ? -1 : 1 });
      this.seen.set(boat.id, last);
    }
    this.air = this.air.filter(({ since }) => this.time - since < TAKES);
    for (const { boat, kind, since, side } of this.air) {
      const part = (this.time - since) / TAKES;
      const [s, c] = [Math.sin(boat.heading), Math.cos(boat.heading)];
      const off = side * 0.95 * (1 - part);
      const [x, y] = [boat.x + off * c, boat.y - off * s];
      if (!camera.sees(x, y)) continue;
      const height = land.surface(x, y) + 0.05 + 0.2 * part + 2.4 * part * (1 - part) * 0.45;
      this.rows.add(x, height, y, 1, ...paint(KINDS[kind].colour), boat.heading + side * 1.57, KINDS[kind].long * 1.15, 1.3 - 2.4 * part, 0, -1);
    }
  }

  /** The same out of a hole in the ice, onto the ice beside it. */
  pulled(holes, camera, land) {
    for (let k = 0; k < holes.tile.length; k++) {
      const [last, id] = [holes.landed_at[k], `hole ${k}`];
      if (this.seen.has(id) && last > this.seen.get(id) && holes.landed[k] >= 0) this.out.push({ t: holes.tile[k], kind: holes.landed[k], since: this.time, turn: chance(k, last) * 6 });
      this.seen.set(id, last);
    }
    this.out = this.out.filter(({ since }) => this.time - since < 2 * TAKES);
    for (const { t, kind, since, turn } of this.out) {
      if (t < 0) continue;
      const part = Math.min(1, (this.time - since) / TAKES);
      const [cx, cy] = land.centre(t);
      const [x, y] = [cx + 0.5 * part * Math.sin(turn), cy + 0.5 * part * Math.cos(turn)];
      if (!camera.sees(x, y)) continue;
      const height = land.surface(x, y) + 0.04 + 1.3 * part * (1 - part);
      this.rows.add(x, height, y, 1, ...paint(KINDS[kind].colour), turn, KINDS[kind].long * 1.15, 1.3 * (1 - part), 0, -1);
    }
  }

  draw(scene) {
    if (!this.model.copies) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use(scene);
    this.model.draw(scene);
  }
}

const paint = (hex) => rgb(hex).map((c) => c / 255);

/** What there is to say about the shoal around a point of the island, or null. */
export function aboutFish({ shoals }, x, y) {
  if (!shoals) return null;
  for (let s = 0; s < shoals.x.length; s++) {
    if (!(shoals.full[s] > 0) || shoals.fish[s] < 1 || Math.hypot(shoals.x[s] - x, shoals.y[s] - y) > NEAR) continue;
    const share = shoals.fish[s] / shoals.full[s];
    const { names } = KINDS[shoals.kind[s]];
    const many = share < 0.35 ? "Few are left. They take a year or two to grow back" : share < 0.75 ? "Fewer than there could be" : "Plenty of them";
    return [`${names[shoals.fresh[s] ? 1 : 0]}, ${["small", "middling", "large"][shoals.kind[s]]} fish`, many];
  }
  return null;
}
