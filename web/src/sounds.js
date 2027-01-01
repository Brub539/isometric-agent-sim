// Alarms that one can see: rings that run over the land as far as a horn or a log drum is heard, and a mark over
// everybody for whom it is news.

import { FACTS, sounds } from "./cores.js";
import { Model, Rows } from "./gl.js";
import { stature } from "./moves.js";
import { EVENTS } from "./names.js";
import { Solid, own, programs } from "./solids.js";

const WIDE = 12;
const DASHES = 72; // to a ring
const RINGS = 3; // to a call, one after another
const APART = 0.45; // seconds between them
const LASTS = 2.6; // seconds that a ring takes to the edge of what it reaches
const NEWS = 40; // ticks for which one sees who has just heard it
const HORN = [1.5, 1.25, 0.6];
const DRUM = [1.45, 1.0, 0.6];

/** A piece of a ring: it lies flat across its way, and thins out. */
const DASH = `
layout(location = 6) in vec4 size4; // length, width, and how much of it is gone
void main() {
  settle(point * vec3(size4.x, 1.0, size4.y), facing, 1.0);
  fade = size4.z;
}`;
const MARK = `
layout(location = 6) in vec4 size4;
void main() {
  vec3 p = point;
  p.y += 0.12 * abs(sin(time * 7.0));
  settle(p, facing, visible(spot.w, 13.0));
}`;

function mark() {
  const solid = new Solid();
  solid.rod([0, 0.28, 0], [0, 0.95, 0], [0.09, 0.16], own(), { sides: 6 });
  return solid.ball([0, 0.08, 0], [0.12, 0.12, 0.12], own(), { sides: 6, rows: 4 });
}

export class Sounds {
  constructor(gl) {
    this.gl = gl;
    this.dash = programs(gl, DASH, { veils: true });
    this.dashes = new Model(gl, new Solid().face([[-0.5, 0, 0.5], [0.5, 0, 0.5], [0.5, 0, -0.5], [-0.5, 0, -0.5]], own()), WIDE);
    this.sign = programs(gl, MARK);
    this.marks = new Model(gl, mark(), WIDE);
    [this.rings, this.heads] = [new Rows(WIDE), new Rows(WIDE)];
  }

  gather({ now, land, moves, camera, alarms }) {
    this.rings.clear();
    this.heads.clear();
    for (const { x, y, reach, colour, born } of alarms)
      for (let k = 0; k < RINGS; k++) {
        const part = (moves.time - born - k * APART) / LASTS;
        if (part <= 0 || part >= 1) continue;
        const r = Math.max(0.6, reach * part);
        const gone = 0.5 + 0.5 * part * part;
        for (let d = 0; d < DASHES; d++) {
          const angle = (d * 2 * Math.PI) / DASHES;
          const [u, v] = [x + r * Math.sin(angle), y + r * Math.cos(angle)];
          if (u < 0 || v < 0 || u >= land.width || v >= land.height || !camera.sees(u, v)) continue;
          this.rings.add(u, Math.max(land.at(u, v), 0) + 0.45, v, 1, ...colour, angle, (2 * Math.PI * r) / DASHES , 0.2 + 0.14 * Math.sqrt(r), gone, 0);
        }
      }
    if (now.alarm_new && !camera.distant)
      for (let i = 0; i < now.px.length; i++) {
        if (now.energy[i] <= 0 || now.asleep[i] || now.tick - now.alarm_new[i] > NEWS) continue;
        const [x, y] = moves.place(i);
        if (camera.sees(x, y)) this.heads.add(x, land.at(x, y) + stature(now.age[i], now.size[i]) + 0.12, y, 0.3, 1.3, 0.62, 0.15, 0, 0, 0, 0, 0);
      }
    this.dashes.load(this.rings);
    this.marks.load(this.heads);
  }

  draw(scene) {
    if (scene.shading || !this.heads.length) return;
    this.sign.lit.use({ ...scene, snowy: 0 });
    this.marks.draw(scene);
  }

  /** Call after everything that is solid. */
  veil(scene) {
    if (!this.rings.length) return;
    const { gl } = this;
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    this.dash.lit.use({ ...scene, snowy: 0 });
    this.dashes.draw(scene);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}

/** The calls among what happened: from where, how far they reach, and since when. */
export function called(events, now, time, where) {
  const all = [];
  for (const [kind, who] of events) {
    if (EVENTS[kind] !== "alarm") continue;
    const at = where(who);
    if (!at) continue;
    const loud = sounds(now, at[2]) === 2;
    all.push({ x: at[0], y: at[1], reach: loud ? FACTS.hornReach : FACTS.drumReach, colour: loud ? HORN : DRUM, born: time });
  }
  return all;
}
export const calling = ({ born }, time) => time - born < LASTS + RINGS * APART;
