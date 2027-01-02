// The tide: pale shoals along some shores, which stand out of the sea as wet sand at low water.

import { SEA_LEVEL } from "./land.js";
import { LIT } from "./light.js";
import { PIECE, Program, runs } from "./gl.js";

export const BARED = 0.05; // tiles that they lie above the sea then
const WIDE = 4; // numbers of a corner: its place, and how much of it one sees
const SHOAL = 0.2; // under water
const CORNERS = [[0, 0], [1, 0], [1, 1], [1, 1], [0, 1], [0, 0]];

const VERTEX = `
layout(location = 0) in vec4 place;
uniform mat4 view;
out vec3 at;
out float seen;
void main() {
  at = place.xyz;
  seen = place.w;
  gl_Position = view * vec4(at, 1);
}`;

const FRAGMENT = `
in vec3 at;
in float seen;
out vec4 colour;
${LIT}
void main() {
  float ripples = noise(vec2(at.x * 2.0 + at.z * 1.3, at.z * 9.0 - at.x * 5.0)) - 0.5;
  vec3 sand = mix(vec3(0.66, 0.58, 0.43), vec3(0.8, 0.72, 0.55), noise(at.xz * 1.7)) + 0.09 * ripples;
  colour = vec4(shine(sand, at, vec3(0, 1, 0), 1.0), seen);
}`;

export class Tides {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, WIDE, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
  }

  begin() {
    [this.seen, this.last, this.pieces] = [undefined, undefined, []];
  }

  /** Lays it out anew when the sea has bared or covered some of it. */
  look({ firm }, land) {
    if (!land.flats?.length || !firm?.length || firm === this.last) return;
    this.last = firm;
    if (this.seen && land.flats.every((t) => firm[t] === this.seen[t])) return;
    this.seen = firm;
    const w = land.width;
    const squares = new Map();
    for (const t of land.flats) {
      const [x, y] = [t % w, (t / w) | 0];
      const at = ((y / PIECE) | 0) * 1000 + ((x / PIECE) | 0);
      if (!squares.has(at)) squares.set(at, { x: x - (x % PIECE) + PIECE / 2, y: y - (y % PIECE) + PIECE / 2, all: [] });
      const [high, much] = firm[t] ? [SEA_LEVEL + BARED, 1] : [SEA_LEVEL + 0.01, SHOAL];
      for (const [a, b] of CORNERS) squares.get(at).all.push(x + a, high, y + b, much);
    }
    let first = 0;
    this.pieces = [...squares.values()].map(({ x, y, all }) => ({ x, y, all, count: all.length / WIDE, first: (first += all.length / WIDE) - all.length / WIDE }));
    const corners = new Float32Array(first * WIDE);
    for (const piece of this.pieces) corners.set(piece.all, piece.first * WIDE);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, corners, this.gl.DYNAMIC_DRAW);
  }

  /** Call after the sea. `sees` says whether a round piece of land is in sight. */
  draw(scene, sees) {
    const { gl } = this;
    const seen = runs(this.pieces, ({ x, y }) => sees(x, y, PIECE), 1200);
    if (!seen.length) return;
    this.program.use(scene);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.bindVertexArray(this.shape);
    for (const { first, count } of seen) gl.drawArrays(gl.TRIANGLES, first, count);
    gl.bindVertexArray(null);
    gl.disable(gl.BLEND);
  }
}
