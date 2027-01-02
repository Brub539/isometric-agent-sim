// Currents of the sea: pale streaks that drift along with the water, longer and brighter where it is faster.

import { SEA_LEVEL } from "./land.js";
import { LIT } from "./light.js";
import { SEA } from "./names.js";
import { PIECE, Program, runs } from "./gl.js";

const FASTEST = 0.045; // tiles a tick, as in the engine
const FELT = 0.2; // of that: slower water shows none
const EVERY = 3; // tiles of sea to a streak
const SKIPS = 300; // streaks that are sooner drawn unseen than left out by one more call
const WIDE = 4; // numbers of a streak: its place, and the way and speed of the water

const VERTEX = `
layout(location = 0) in vec4 streak;
uniform mat4 view;
uniform float time, pixel;
uniform vec3 eye;
out vec2 across;
out vec3 at;
out float bright;
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
void main() {
  float speed = length(streak.zw);
  vec2 way = streak.zw / speed;
  float turn = hash(streak.x * 0.37 + streak.y * 1.71);
  float age = fract(time * 0.16 + turn);
  vec2 corner = vec2(int[6](0, 1, 0, 0, 1, 1)[gl_VertexID], int[6](0, 0, 1, 1, 0, 1)[gl_VertexID]);
  across = corner * 2.0 - 1.0;
  vec2 spot = streak.xy + way * (age - 0.5) * 4.0 * speed;
  float thick = max(0.06, 1.7 * pixel * distance(eye, vec3(spot.x, ${SEA_LEVEL}, spot.y)));
  spot += way * across.x * (0.4 + 0.7 * speed) + vec2(-way.y, way.x) * across.y * thick;
  at = vec3(spot.x, ${SEA_LEVEL} + 0.015, spot.y);
  bright = sin(age * 3.14159) * (0.35 + 0.65 * speed);
  gl_Position = view * vec4(at, 1);
}`;

const FRAGMENT = `
in vec2 across;
in vec3 at;
in float bright;
out vec4 colour;
${LIT}
void main() {
  float ends = 1.0 - across.x * across.x;
  float edge = 1.0 - across.y * across.y;
  colour = vec4(shine(vec3(0.93, 0.98, 1.0), at, vec3(0, 1, 0), 1.0), 0.7 * bright * ends * edge);
}`;

export class Currents {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribDivisor(0, 1);
    gl.bindVertexArray(null);
    this.pieces = [];
  }

  /** Strews streaks over the sea, piece by piece, so that only those in sight are drawn. */
  begin(land) {
    const { width: w, height: h, kind, driftx, drifty } = land;
    this.pieces = [];
    if (!driftx?.length) return;
    const all = [];
    for (let y0 = 0; y0 < h; y0 += PIECE)
      for (let x0 = 0; x0 < w; x0 += PIECE) {
        const first = all.length / WIDE;
        for (let y = y0; y < Math.min(h, y0 + PIECE); y++)
          for (let x = x0; x < Math.min(w, x0 + PIECE); x++) {
            const t = y * w + x;
            const [fx, fy] = [driftx[t] / FASTEST, drifty[t] / FASTEST];
            const dice = Math.imul(t + 1, 2654435761) >>> 8;
            if (kind[t] !== SEA || dice % EVERY || Math.hypot(fx, fy) < FELT) continue;
            all.push(x + 0.5 + ((dice >> 4) % 16) / 16 - 0.5, y + 0.5 + ((dice >> 8) % 16) / 16 - 0.5, fx, fy);
          }
        const count = all.length / WIDE - first;
        if (count) this.pieces.push({ x: x0 + PIECE / 2, y: y0 + PIECE / 2, first, count });
      }
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(all), this.gl.STATIC_DRAW);
  }

  /** Call after the sea. `sees` says whether a round piece of land is in sight. */
  draw(scene, sees) {
    const { gl } = this;
    const seen = runs(this.pieces, ({ x, y }) => sees(x, y, PIECE), SKIPS);
    if (!seen.length) return;
    this.program.use(scene);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    for (const { first, count } of seen) {
      gl.vertexAttribPointer(0, WIDE, gl.FLOAT, false, 0, first * WIDE * 4);
      gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, count);
    }
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
