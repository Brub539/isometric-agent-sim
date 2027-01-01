// Rain, or snow where it is cold: streaks or flakes that fall around the point looked at.

import { Program } from "./gl.js";

const DROPS = 700;

const VERTEX = `
uniform mat4 view;
uniform vec3 middle;
uniform float time, span;
uniform vec2 wind;
uniform float snows;
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
void main() {
  int ends = snows > 0.0 ? 1 : 2;
  float drop = float(gl_VertexID / ends), end = float(gl_VertexID % ends);
  float falls = time * (1.1 + 0.4 * hash(drop + 0.7)) * (snows > 0.0 ? 0.17 : 1.0);
  vec3 p = vec3(hash(drop), fract(hash(drop + 0.5) - falls), hash(drop + 0.3));
  if (snows > 0.0) p.xz += 0.02 * sin(time + drop + vec2(0.0, 1.6));
  p = (p * 2.0 - 1.0) * span * vec3(1.0, 0.6, 1.0);
  p.y += span * 0.4;
  p += end * span * vec3(-0.012 * wind.x, 0.05, -0.012 * wind.y);
  p.xz += wind * (0.4 - p.y / span) * span * 0.2; // slanting
  gl_PointSize = 2.0 + 3.0 * hash(drop + 0.9);
  gl_Position = view * vec4(middle + p, 1);
}`;
const FRAGMENT = `
uniform float storm;
uniform float snows;
out vec4 colour;
void main() { colour = vec4(vec3(0.85, 0.92, 0.96), (snows > 0.0 ? 0.85 : 0.32) * storm); }`;

export class Rain {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.nothing = gl.createVertexArray();
  }

  draw(scene) {
    if (scene.storm < 0.02) return;
    const { gl } = this;
    this.program.use(scene);
    gl.bindVertexArray(this.nothing);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    gl.drawArrays(scene.snows ? gl.POINTS : gl.LINES, 0, DROPS * (scene.snows ? 1 : 2));
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
