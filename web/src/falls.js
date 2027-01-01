// Waterfalls: white sheets of water where a river drops two levels or more, and the mist that stands at their foot.

import { LIT } from "./light.js";
import { FRESH } from "./names.js";
import { Program } from "./gl.js";

const DROP = 2; // levels from which on water falls
const ROWS = 8; // pieces of a sheet from its top to its foot
const PUFFS = 14; // of mist at each
const WIDE = 8; // numbers of a fall: where its top is and how high, which way it falls, how high its foot is, and two of chance

const HEAD = `
layout(location = 0) in vec4 top; // x, y, height, and chance
layout(location = 1) in vec4 falls; // the way it goes, the height of its foot, and how wide it is
uniform mat4 view;
uniform float time;`;

const SHEET = `${HEAD}
out vec3 at;
out vec3 facing;
out vec2 on;
void main() {
  int row = gl_VertexID / 6, corner = gl_VertexID % 6;
  float across = float(int[6](0, 1, 0, 0, 1, 1)[corner]), down = (float(row) + float(int[6](0, 0, 1, 1, 0, 1)[corner])) / ${ROWS}.0;
  vec2 way = falls.xy;
  vec2 spot = top.xy + way * (0.515 + 0.22 * sqrt(down)) + vec2(-way.y, way.x) * (across - 0.5) * falls.w;
  at = vec3(spot.x, mix(top.z, falls.z, down * down) + 0.01, spot.y);
  facing = normalize(vec3(way.x, 0.35, way.y));
  on = vec2(across * falls.w + top.w * 7.0, down * (top.z - falls.z));
  gl_Position = view * vec4(at, 1);
}`;
const SHEET_COLOUR = `
in vec3 at;
in vec3 facing;
in vec2 on;
out vec4 colour;
${LIT}
void main() {
  float streaks = noise(vec2(on.x * 9.0, on.y * 1.6 - time * 3.2)) + 0.6 * noise(vec2(on.x * 21.0, on.y * 3.0 - time * 5.0));
  vec3 water = mix(vec3(0.5, 0.78, 0.86), vec3(0.96, 0.99, 1.0), clamp(0.15 + 0.75 * streaks, 0.0, 1.0));
  colour = vec4(shine(water, at, normalize(facing), 1.0), 0.94);
}`;

const MIST = `${HEAD}
uniform vec3 eye;
uniform float pixel;
out float thick;
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
void main() {
  float puff = float(gl_VertexID) + top.w * 91.0;
  float age = fract(time * (0.22 + 0.12 * hash(puff)) + hash(puff + 0.4));
  vec2 side = vec2(-falls.y, falls.x);
  vec2 spot = top.xy + falls.xy * (0.8 + 0.5 * hash(puff + 0.1) + 0.5 * age) + side * (hash(puff + 0.2) - 0.5) * (falls.w + 0.4 * age);
  vec3 at = vec3(spot.x, falls.z + 0.1 + age * (0.35 + 0.3 * (top.z - falls.z)), spot.y);
  thick = sin(age * 3.14159) * 0.3;
  gl_PointSize = clamp((0.25 + 0.5 * age) / (pixel * distance(eye, at)), 1.0, 160.0);
  gl_Position = view * vec4(at, 1);
}`;
const MIST_COLOUR = `
uniform vec3 sunLight, skyLight;
in float thick;
out vec4 colour;
void main() {
  float r = length(gl_PointCoord * 2.0 - 1.0);
  colour = vec4(sqrt(min(vec3(1), sunLight + skyLight)), thick * smoothstep(1.0, 0.2, r));
}`;

export class Falls {
  constructor(gl) {
    this.gl = gl;
    this.sheet = new Program(gl, SHEET, SHEET_COLOUR);
    this.mist = new Program(gl, MIST, MIST_COLOUR);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    for (const k of [0, 1]) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 4, gl.FLOAT, false, WIDE * 4, k * 16);
      gl.vertexAttribDivisor(k, 1);
    }
    gl.bindVertexArray(null);
    this.count = 0;
  }

  /** Finds every place where water falls. Call it again when rivers have turned. */
  begin(land) {
    const { width: w, height: h, kind, level, waters } = land;
    const all = [];
    for (let t = 0; t < kind.length; t++) {
      if (kind[t] !== FRESH) continue;
      const [x, y] = [t % w, (t / w) | 0];
      for (const [a, b] of [[1, 0], [0, 1], [-1, 0], [0, -1]]) {
        const [u, v] = [x + a, y + b];
        if (u < 0 || v < 0 || u >= w || v >= h) continue;
        const n = v * w + u;
        if (kind[n] !== FRESH || level[t] - level[n] < DROP) continue;
        all.push(x + 0.5, y + 0.5, waters[t], (t % 97) / 97, a, b, waters[n], 1.04);
      }
    }
    this.count = all.length / WIDE;
    this.places = Array.from({ length: this.count }, (_, k) => [all[k * WIDE], all[k * WIDE + 1]]);
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(all), this.gl.STATIC_DRAW);
  }

  /** Call after everything that is solid and after the water. */
  draw(scene, sees) {
    const { gl } = this;
    if (!this.count || !this.places.some(([x, y]) => sees(x, y, 3))) return;
    gl.bindVertexArray(this.shape);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    this.sheet.use(scene);
    gl.drawArraysInstanced(gl.TRIANGLES, 0, 6 * ROWS, this.count);
    gl.depthMask(false);
    this.mist.use(scene);
    gl.drawArraysInstanced(gl.POINTS, 0, PUFFS, this.count);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    gl.bindVertexArray(null);
  }
}
