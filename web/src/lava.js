// Lava: a dark crust with fire in its cracks, over the ground and down the steps that it ran over.

import { Program } from "./gl.js";
import { LIT } from "./light.js";

const LIES = 0.05; // tiles above the ground
const WIDE = 4; // numbers of a corner: its place, and whether it is on a face that it runs down

const VERTEX = `
layout(location = 0) in vec3 place;
layout(location = 1) in float steep;
uniform mat4 view;
out vec3 at;
out float falls;
void main() {
  at = place;
  falls = steep;
  gl_Position = view * vec4(at, 1);
}`;
const FRAGMENT = `
in vec3 at;
in float falls;
out vec4 colour;
${LIT}
void main() {
  // Down a face it runs fast, on the level it creeps.
  vec2 on = falls > 0.5 ? vec2((at.x + at.z) * 2.2, at.y * 1.4 + time * 0.55) : at.xz * 1.9 + vec2(time * 0.05, time * 0.03);
  float plates = noise(on) + 0.5 * noise(on * 2.3 + 7.0);
  float crack = 1.0 - smoothstep(0.0, 0.2, abs(plates - 0.72));
  float glow = clamp(0.25 + 0.9 * crack + (falls > 0.5 ? 0.45 : 0.0) + 0.12 * sin(time * 1.7 + plates * 9.0), 0.0, 1.0);
  // From afar its cracks are finer than a pixel.
  glow = mix(0.5, glow, smoothstep(140.0, 50.0, distance(eye, at)));
  vec3 crust = shine(vec3(0.17, 0.13, 0.12), at, vec3(0, 1, 0), 1.0).rgb;
  vec3 fire = mix(vec3(0.85, 0.2, 0.04), vec3(1.0, 0.78, 0.25), glow * glow);
  colour = vec4(mix(crust, fire, smoothstep(0.2, 0.75, glow)), 1);
}`;

export class Lava {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    for (const [k, n, from] of [[0, 3, 0], [1, 1, 12]]) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, n, gl.FLOAT, false, WIDE * 4, from);
    }
    gl.bindVertexArray(null);
    this.begin();
  }

  begin() {
    [this.lies, this.count] = ["", 0];
  }

  look({ molten = [] }, land) {
    const lies = molten.join();
    if (lies === this.lies) return;
    this.lies = lies;
    const all = [];
    const w = land.width;
    for (const t of molten) {
      const [x, z] = [t % w, (t / w) | 0];
      const y = land.tops[t] + LIES;
      for (const [a, b] of [[0, 0], [1, 0], [1, 1], [1, 1], [0, 1], [0, 0]]) all.push(x + a, y, z + b, 0);
      for (const [a, b, i, j, n, dx, dz] of [[1, 0, 1, 1, t + 1, 1, 0], [0, 1, 0, 0, t - 1, -1, 0], [1, 1, 0, 1, t + w, 0, 1], [0, 0, 1, 0, t - w, 0, -1]]) {
        const foot = Math.max(land.tops[n] ?? 0, land.waters[n] ?? 0);
        if (foot > y - 0.1) continue;
        const [u, v] = [dx * 0.02, dz * 0.02];
        for (const [p, q, h] of [[a, b, y], [i, j, y], [i, j, foot], [i, j, foot], [a, b, foot], [a, b, y]]) all.push(x + p + u, h, z + q + v, 1);
      }
    }
    this.count = all.length / WIDE;
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(all), this.gl.DYNAMIC_DRAW);
  }

  draw(scene) {
    if (!this.count) return;
    const { gl } = this;
    this.program.use(scene);
    gl.bindVertexArray(this.shape);
    gl.drawArrays(gl.TRIANGLES, 0, this.count);
    gl.bindVertexArray(null);
  }
}
