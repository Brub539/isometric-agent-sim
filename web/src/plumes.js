// What rises into the air: steam over hot springs, the smoke and the stones of a volcano, and the dust of a quake or a
// slope that slid.

import { Program } from "./gl.js";
import { chance } from "./theme.js";

const SMOKES = 500; // ticks for which a volcano smokes before it breaks out, and for which it goes on, as in the engine
const ERUPTS = 240;
const DUSTY = 4; // seconds that dust hangs in the air
const WIDE = 12; // numbers of a puff: its place and chance; how large it is, how high it rises, how far the wind takes it and how fast; its colour and how thick it is
const [STEAM, SMOKE, FIRE, DUST] = [[0.93, 0.96, 0.97], [0.3, 0.27, 0.26], [1.0, 0.45, 0.12], [0.64, 0.53, 0.38]];
const WINDS = [[1, 0], [-1, 0], [0, 1], [0, -1]];

const VERTEX = `
layout(location = 0) in vec4 place;
layout(location = 1) in vec4 goes;
layout(location = 2) in vec4 tone;
uniform mat4 view;
uniform vec3 eye, sunLight, skyLight;
uniform float time, pixel;
out vec4 dress;
void main() {
  float age = fract(time * goes.w + place.w);
  bool glows = tone.r > 0.98;
  float up = glows ? goes.y * 4.0 * age * (1.0 - age) : goes.y * pow(age, 0.7);
  vec2 off = vec2(cos(place.w * 191.0), sin(place.w * 191.0)) * goes.x * (glows ? 9.0 * age : 0.5 + age);
  vec3 at = place.xyz + vec3(off.x + goes.z * age * age, up, off.y + 0.35 * goes.z * age * age);
  vec3 light = glows ? vec3(1) : sqrt(min(vec3(1), 0.8 * sunLight + 1.2 * skyLight));
  dress = vec4(tone.rgb * light, tone.a * (glows ? 1.0 - age : sin(min(1.0, age * 1.6 + 0.08) * 3.14159) * 0.9 + 0.1 * (1.0 - age)));
  gl_PointSize = clamp(goes.x * (glows ? 0.35 : 1.2 + 2.6 * age) / (pixel * distance(eye, at)), 1.0, 380.0);
  gl_Position = view * vec4(at, 1);
  // As if it were a little nearer, so that the ground before it doesn't cut it off.
  vec4 nearer = view * vec4(at + normalize(eye - at) * goes.x * 1.5, 1);
  gl_Position.z = nearer.z / nearer.w * gl_Position.w;
}`;
const FRAGMENT = `
in vec4 dress;
out vec4 colour;
void main() {
  float r = length(gl_PointCoord * 2.0 - 1.0);
  colour = vec4(dress.rgb, dress.a * smoothstep(1.0, 0.15, r));
}`;

/** How a volcano is at a tick: 0 asleep, up to 1 while it smokes more and more, and 2 while it breaks out. */
export function stirs({ volcano, tick }) {
  const since = volcano?.length ? tick - volcano[3] : -Infinity;
  return since >= ERUPTS || since < -SMOKES ? 0 : since < 0 ? 0.25 + 0.75 * (1 + since / SMOKES) : 2;
}

export class Plumes {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.shape = gl.createVertexArray();
    this.rows = gl.createBuffer();
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    for (const k of [0, 1, 2]) {
      gl.enableVertexAttribArray(k);
      gl.vertexAttribPointer(k, 4, gl.FLOAT, false, WIDE * 4, k * 16);
    }
    gl.bindVertexArray(null);
    this.begin();
  }

  begin() {
    [this.lies, this.pieces] = [undefined, []];
  }

  /** `dust`: where some hangs in the air: see WorldView.dust. */
  look(now, land, dust) {
    const stirred = stirs(now);
    const lies = `${Math.ceil(4 * stirred)} ${dust.length} ${dust[0]?.since}`;
    if (lies === this.lies) return;
    this.lies = lies;
    this.pieces = [];
    const all = [];
    const [wx] = WINDS[0];
    const piece = (x, y, reach, high, fill) => {
      const first = all.length / WIDE;
      fill();
      this.pieces.push({ x, y, reach, high, first, count: all.length / WIDE - first });
    };
    const puff = (x, high, y, [size, rises, drifts, fast], tone, thick) => all.push(x, high, y, chance(all.length, 7), size, rises, drifts, fast, ...tone, thick);
    for (const t of land.hot ?? []) {
      const [x, y] = land.centre(t);
      piece(x, y, 4, land.at(x, y), () => {
        for (let k = 0; k < 26; k++) {
          const [u, v] = [x + 3.4 * (chance(t, k) - 0.5), y + 3.4 * (chance(t, 40 + k) - 0.5)];
          puff(u, Math.max(land.at(u, v), land.surface(u, v)) + 0.05, v, [0.5, 2.2 + 1.6 * chance(t, 80 + k), 0.9 * wx, 0.13 + 0.06 * chance(t, 120 + k)], STEAM, 0.34);
        }
      });
    }
    if (stirred) {
      const [x, y] = now.volcano;
      const top = land.at(x, y);
      const out = stirred >= 2;
      piece(x, y, 34, top, () => {
        for (let k = 0; k < (out ? 130 : 12 + 40 * stirred); k++)
          puff(x + 2 * (chance(k, 1) - 0.5), top, y + 2 * (chance(k, 2) - 0.5), [out ? 1.5 : 0.7 + 0.4 * stirred, (out ? 24 : 5 + 8 * stirred) * (0.75 + 0.4 * chance(k, 3)), (out ? 15 : 6) * wx, (out ? 0.11 : 0.07) * (0.8 + 0.4 * chance(k, 4))], SMOKE, out ? 0.42 : 0.26);
        if (out) for (let k = 0; k < 46; k++) puff(x, top + 0.2, y, [0.55 + 0.5 * chance(k, 5), 4 + 6 * chance(k, 6), 0, 0.28 + 0.2 * chance(k, 8)], FIRE, 1);
      });
    }
    for (const { x, y, reach, much } of dust)
      piece(x, y, reach + 2, land.at(x, y), () => {
        for (let k = 0; k < much; k++) {
          const far = reach * chance(k, 11) ** 0.7;
          const [u, v] = [x + far * Math.cos(k * 2.4), y + far * Math.sin(k * 2.4)];
          if (land.at(u, v) > land.surface(u, v)) puff(u, land.at(u, v), v, [1.2, 1.9, 0.8, 0.24], DUST, 0.62);
        }
      });
    this.gl.bindBuffer(this.gl.ARRAY_BUFFER, this.rows);
    this.gl.bufferData(this.gl.ARRAY_BUFFER, new Float32Array(all), this.gl.DYNAMIC_DRAW);
  }

  /** Call after all that stands on the ground. */
  draw(scene, sees) {
    const { gl } = this;
    const seen = this.pieces.filter(({ x, y, reach, count }) => count && sees(x, y, reach));
    if (!seen.length) return;
    this.program.use(scene);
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

/** Dust where something came down: kept by the page for a few seconds. `when`: seconds on the page. */
export const settled = (dust, when) => dust.filter(({ since }) => when - since < DUSTY);
