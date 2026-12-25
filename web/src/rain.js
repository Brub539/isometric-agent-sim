// Rain: streaks that fall around the point looked at.

import { Program } from "./gl.js";

const DROPS = 700;

const VERTEX = `
uniform mat4 view;
uniform vec3 middle;
uniform float time, span;
float hash(float n) { return fract(sin(n * 12.9898) * 43758.5453); }
void main() {
  float drop = float(gl_VertexID / 2), end = float(gl_VertexID % 2);
  vec3 p = vec3(hash(drop), fract(hash(drop + 0.5) - time * (1.1 + 0.4 * hash(drop + 0.7))), hash(drop + 0.3));
  p = (p * 2.0 - 1.0) * span * vec3(1.0, 0.6, 1.0);
  p.y += span * 0.4;
  p += end * span * vec3(0.006, 0.05, 0.004);
  gl_Position = view * vec4(middle + p, 1);
}`;
const FRAGMENT = `
uniform float storm;
out vec4 colour;
void main() { colour = vec4(vec3(0.85, 0.92, 0.96), 0.32 * storm); }`;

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
    gl.drawArrays(gl.LINES, 0, DROPS * 2);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
