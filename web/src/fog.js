// Banks of fog: soft pale puffs that lie over the water and the land beside it from before dawn until the sun is up.

import { DAY } from "./names.js";
import { Program } from "./gl.js";
import { chance } from "./theme.js";

const HOURS = [-0.1, 0.2]; // when it comes up and is gone, in days from dawn on, as in the engine
const EACH = 7; // square tiles to a puff
const WIDE = 5; // numbers of a puff: its place, how large it is, and chance

const VERTEX = `
layout(location = 0) in vec3 place;
layout(location = 1) in vec2 puff;
uniform mat4 view;
uniform vec3 eye;
uniform float time, pixel;
out float edge;
void main() {
  vec3 at = place;
  at.xz += 0.8 * vec2(sin(time * 0.07 + puff.y * 40.0), cos(time * 0.05 + puff.y * 71.0));
  edge = puff.x;
  gl_PointSize = clamp((4.0 + 3.0 * puff.y) / (pixel * distance(eye, at)), 1.0, 420.0);
  gl_Position = view * vec4(at, 1);
  // As if it were nearer by its own size, so that the ground before it doesn't cut it off.
  vec4 nearer = view * vec4(at + normalize(eye - at) * 5.0, 1);
  gl_Position.z = nearer.z / nearer.w * gl_Position.w;
}`;
const FRAGMENT = `
uniform vec3 sunLight, skyLight;
uniform float thick;
in float edge;
out vec4 colour;
void main() {
  float r = length(gl_PointCoord * 2.0 - 1.0);
  vec3 light = sqrt(min(vec3(1), 0.75 * sunLight + 1.25 * skyLight));
  colour = vec4(mix(light, vec3(dot(light, vec3(0.33))), 0.6), 0.2 * thick * edge * smoothstep(1.0, 0.0, r));
}`;

/** How thick it is at a tick, from 0 to 1. */
export function thickness(tick) {
  const part = (tick % DAY) / DAY;
  const hour = part > 0.5 ? part - 1 : part;
  const ramp = (v) => Math.max(0, Math.min(1, v));
  return ramp((hour - HOURS[0]) / 0.06) * ramp((HOURS[1] - hour) / 0.07);
}

export class Fog {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    for (const [k, n, from] of [[0, 3, 0], [1, 2, 3]]) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, n, gl.FLOAT, false, WIDE * 4, from * 4);
    }
    gl.bindVertexArray(null);
    this.begin();
  }

  begin() {
    [this.lies, this.banks, this.tick] = ["", [], 0];
  }

  look({ fogs, tick }, land) {
    this.tick = tick;
    const lies = fogs?.join() ?? "";
    if (lies === this.lies) return;
    this.lies = lies;
    this.banks = [];
    const all = [];
    for (let b = 0; b < fogs.length; b += 3) {
      const [x, y, reach] = fogs.subarray(b, b + 3);
      const first = all.length / WIDE;
      const some = Math.ceil((Math.PI * reach * reach) / EACH);
      for (let k = 0; k < some; k++) {
        const far = Math.sqrt((k + 0.5) / some);
        const [u, v] = [x + far * reach * Math.cos(k * 2.4), y + far * reach * Math.sin(k * 2.4)];
        const ground = Math.max(land.at(u, v), land.surface(u, v));
        all.push(u, ground + 0.7 + 0.5 * chance(k, b), v, Math.min(1, 2.2 * (1 - far)) * (0.35 + 0.9 * chance(k, b + 2)), chance(k, b + 1));
      }
      this.banks.push({ x, y, reach, first, count: some });
    }
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(all), this.gl.DYNAMIC_DRAW);
  }

  /** Call after everything else that stands on the ground. */
  draw(scene, sees) {
    const { gl } = this;
    const thick = thickness(this.tick);
    const seen = thick > 0 ? this.banks.filter(({ x, y, reach }) => sees(x, y, reach)) : [];
    if (!seen.length) return;
    this.program.use({ ...scene, thick });
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.bindVertexArray(this.shape);
    for (const { first, count } of seen) gl.drawArrays(gl.POINTS, first, count);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
