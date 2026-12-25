// Fires: a few logs, flames that lick upwards and, in the dark, a glow around them.

import { COPY, STANDING, Solid, around, programs } from "./solids.js";
import { Model, Program, Rows } from "./gl.js";

const SIZE = 0.5; // of a flame, in tiles
const GLOW = 1.5; // reach of the glow around it

function logs() {
  const solid = new Solid();
  for (const [x, z] of around(4, 0.3, 0.4))
    solid.rod([x, 0.05, z], [-x * 0.4, 0.13, -z * 0.4], [0.055, 0.05], "#5d4332", { sides: 5 });
  return solid;
}

/** Three flames, one inside the other. Part: which. */
function flames() {
  const solid = new Solid();
  [["#ff7a2f", 0.3, 1], ["#ffb23a", 0.2, 0.74], ["#fff0b0", 0.11, 0.46]].forEach(([colour, wide, high], k) => {
    solid.part(k).ball([0, 0.12, 0], [wide, 0.12, wide], colour, { sides: 7, rows: 2, from: 0.5 });
    solid.rod([0, 0.12, 0], [0, high, 0], [wide, 0], colour, { sides: 7, caps: false });
  });
  return solid;
}

const LICKING = `
layout(location = 0) in vec3 point;
layout(location = 2) in vec4 paint;
layout(location = 3) in float part;
layout(location = 4) in vec4 spot;
uniform mat4 view;
uniform vec3 eye;
uniform float time, pixel;
out vec3 tone;
void main() {
  float size = max(spot.w, 5.0 * pixel * distance(eye, spot.xyz));
  float beat = time * 7.0 + spot.x * 3.0 + part;
  vec3 p = point;
  p.y *= 0.85 + 0.15 * sin(beat) + 0.08 * sin(beat * 2.3);
  p.xz += p.y * p.y * 0.22 * vec2(sin(beat * 0.9), cos(beat * 1.1));
  // The inner flames stand a little nearer to the eye, so that they show.
  vec3 at = spot.xyz + p * size + normalize(eye - spot.xyz) * part * 0.12 * size;
  tone = paint.rgb;
  gl_Position = view * vec4(at, 1);
}`;
const PLAIN = `
in vec3 tone;
out vec4 colour;
void main() { colour = vec4(tone, 1); }`;

const HALO = `
layout(location = 0) in vec3 point;
layout(location = 4) in vec4 spot;
uniform mat4 view;
uniform vec3 eye;
out vec2 off;
void main() {
  vec3 way = normalize(eye - spot.xyz);
  vec3 right = normalize(vec3(way.z, 0, -way.x)), up = cross(way, right);
  off = point.xy;
  vec3 at = spot.xyz + vec3(0, 0.25, 0) + way * 0.6;
  gl_Position = view * vec4(at + (right * point.x + up * point.y) * ${GLOW}, 1);
}`;
const SOFT = `
in vec2 off;
uniform float dark, time;
out vec4 colour;
void main() {
  float near = max(0.0, 1.0 - length(off));
  colour = vec4(vec3(1.0, 0.55, 0.2) * near * near * dark * (0.12 + 0.01 * sin(time * 8.0)), 0);
}`;

export class Fires {
  constructor(gl) {
    this.gl = gl;
    this.programs = programs(gl, STANDING);
    this.flame = new Program(gl, LICKING, PLAIN);
    this.halo = new Program(gl, HALO, SOFT);
    const square = [[-1, -1, 0], [1, -1, 0], [1, 1, 0], [-1, 1, 0]];
    this.logs = new Model(gl, logs(), COPY);
    this.flames = new Model(gl, flames(), COPY);
    this.glow = new Model(gl, new Solid().face(square, "#ffffff"), COPY);
    this.rows = new Rows(COPY);
  }

  gather(view) {
    const { now, land } = view;
    this.rows.clear();
    now.fire.forEach((left, t) => {
      if (left <= 0) return;
      const [x, y] = land.centre(t);
      this.rows.add(x, land.at(x, y), y, SIZE, 1, 1, 1, t);
    });
    [this.logs, this.flames, this.glow].forEach((model) => model.load(this.rows));
  }

  draw(scene) {
    if (scene.shading) return;
    this.programs.lit.use({ ...scene, sway: 0, nearby: 1e4, clearing: [0, 0, 1, 0], snowy: 0 });
    this.logs.draw();
    this.flame.use(scene);
    this.flames.draw();
  }

  /** Call after everything else: the glow lies over what is behind it. */
  shine(scene) {
    if (scene.dark < 0.05) return;
    const { gl } = this;
    this.halo.use(scene);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    gl.depthMask(false);
    this.glow.draw();
    gl.depthMask(true);
    gl.disable(gl.BLEND);
  }
}
