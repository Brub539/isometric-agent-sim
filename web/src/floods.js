// High water: the brown flood that lies over low land beside the great rivers in late spring.

import { RISE } from "./land.js";
import { LIT } from "./light.js";
import { FRESH } from "./names.js";
import { Program } from "./gl.js";

const LIES = 0.09; // tiles above the ground
const ACROSS = 4; // tiles of the river beside it that have risen as high
const WIDE = 4; // numbers of a corner: its place, and how thick the water looks

const VERTEX = `
layout(location = 0) in vec3 place;
layout(location = 1) in float edge;
uniform mat4 view;
out vec3 at;
out float deep;
void main() {
  at = place;
  deep = edge;
  gl_Position = view * vec4(at, 1);
}`;

const FRAGMENT = `
in vec3 at;
in float deep;
out vec4 colour;
${LIT}
void main() {
  float waves = noise(vec2(at.x * 1.7 - time * 0.5, at.z * 2.3 + time * 0.2)) + 0.5 * noise(at.xz * 5.0 + time * 0.4) - 0.75;
  vec3 seen = mix(vec3(0.62, 0.66, 0.55), vec3(0.42, 0.6, 0.62), smoothstep(0.2, 1.0, deep)) + waves * 0.07;
  vec3 up = normalize(vec3(waves * 0.08, 1, waves * 0.05));
  colour = vec4(shine(seen, at, up, 1.0), 0.85 * smoothstep(0.0, 0.8, deep + 0.08 * waves * min(1.0, 4.0 * deep)));
}`;

const RISES = 0.3; // seconds between two looks at which land is under water

export class Floods {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, WIDE * 4, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 1, gl.FLOAT, false, WIDE * 4, 12);
    gl.bindVertexArray(null);
    this.count = 0;
  }

  begin() {
    [this.seen, this.count] = [undefined, 0];
  }

  /** Lays the water out anew when other tiles are under it. */
  look(now, land, chores) {
    if (now.wet === this.seen || (this.seen && !chores.turn("flood", RISES))) return;
    this.seen = now.wet;
    const { width: w, kind, tops, level } = land;
    // The river itself has risen as high, as far as it lies beside flooded land.
    const high = new Map();
    let edge = [];
    for (let t = 0; t < kind.length; t++) if (kind[t] > FRESH && now.wet[t]) edge.push(t);
    for (const t of edge) high.set(t, tops[t] + LIES);
    for (let far = 0; far < ACROSS; far++) {
      const next = [];
      for (const t of edge)
        for (const n of [t - 1, t + 1, t - w, t + w])
          if (kind[n] === FRESH && now.wet[n] && !high.has(n) && level[n] === level[t]) {
            high.set(n, level[n] * RISE + LIES);
            next.push(n);
          }
      edge = next;
    }
    const all = [];
    for (const [t, y] of high) {
      const [x, z] = [t % w, (t / w) | 0];
      for (const [a, b] of [[0, 0], [1, 0], [1, 1], [1, 1], [0, 1], [0, 0]]) all.push(x + a, y, z + b, 1);
      // Down to the river or to lower ground, where nothing of the flood lies beside it.
      for (const [a, b, i, j, n] of [[1, 0, 1, 1, t + 1], [0, 1, 0, 0, t - 1], [1, 1, 0, 1, t + w], [0, 0, 1, 0, t - w]]) {
        const foot = high.get(n) ?? Math.max(tops[n] ?? 0, land.waters[n] ?? 0);
        if (foot > y - 0.01) continue;
        for (const [u, v, h] of [[a, b, y], [i, j, y], [i, j, foot], [i, j, foot], [a, b, foot], [a, b, y]]) all.push(x + u, h, z + v, 0.6);
      }
    }
    this.count = all.length / WIDE;
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(all), this.gl.DYNAMIC_DRAW);
  }

  draw(scene) {
    const { gl } = this;
    if (!this.count) return;
    this.program.use(scene);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.bindVertexArray(this.shape);
    gl.drawArrays(gl.TRIANGLES, 0, this.count);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
