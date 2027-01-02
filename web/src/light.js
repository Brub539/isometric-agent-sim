// Sun, moon and shade: where the light comes from at each hour, and how it falls on everything drawn.

import { DAY, DAWN_TO_DUSK } from "./names.js";
import { look, multiply, parallel } from "./matrix.js";
import { clamp, mix } from "./theme.js";

const NOON = [1.0, 0.9, 0.73];
const LOW = [1.05, 0.6, 0.3]; // the sun near the horizon
const MOON = [0.3, 0.38, 0.6];
const DAY_SKY = [0.3, 0.37, 0.47];
const NIGHT_SKY = [0.115, 0.17, 0.36];
const EVENING = [0.36, 0.27, 0.4]; // while the sun is low
const STORM = [0.25, 0.28, 0.32];
const MOON_WAY = [-0.45, 0.75, 0.48];
const LOWEST = 0.16; // the sun is never drawn lower: shadows would be longer than they are of use

/**
 * The light at a tick. `season` runs from -1 at midwinter to 1 at midsummer; `storm` from 0 to 1.
 * As in the engine, the sun rises where x grows and y shrinks, and stands for DAWN_TO_DUSK of a day.
 */
export function light(tick, season, storm) {
  const at = (tick % DAY) / DAY / DAWN_TO_DUSK;
  const up = at < 1 ? Math.sin(at * Math.PI) : 0;
  const day = clamp(up * 2.6);
  const lean = 0.62 - 0.27 * season; // of the sun's path away from straight overhead
  const [east, south, high] = [Math.cos(at * Math.PI), up * Math.sin(lean), up * Math.cos(lean)];
  const way = [(east + south) * 0.707, Math.max(LOWEST, high), (south - east) * 0.707];
  const night = at < 1 ? 0 : clamp(Math.min(at - 1, 1 / DAWN_TO_DUSK - at) * 12);
  const clear = 1 - 0.75 * storm;
  const sun = mix(LOW, NOON, clamp(up * 1.5)).map((c) => c * day * clear);
  const low = at < 1 ? clamp(1 - up / 0.42) * clamp(up * 9) : 0;
  const sky = mix(mix(mix(NIGHT_SKY, DAY_SKY, day), EVENING, 0.7 * low), STORM.map((c) => c * (0.55 + 0.8 * day)), storm * 0.6);
  return {
    sunWay: unit(at < 1 ? way : MOON_WAY),
    sunLight: at < 1 ? sun : MOON.map((c) => c * night * clear),
    skyLight: sky,
    dark: 1 - day,
  };
}

const unit = (v) => v.map((c) => c / Math.hypot(...v));

const DEEP = 60; // tiles before and behind the middle that can cast a shadow
const STEPS = 1.25;

/** The world as the sun sees it, around a point. Moves by whole pixels, so that edges stand still. */
export function sunView(way, [x, height, y], reach, size) {
  const wide = STEPS ** Math.ceil(Math.log(reach) / Math.log(STEPS));
  const turned = look([0, 0, 0], way.map((c) => -c));
  const pixel = (2 * wide) / size;
  const snap = (k) => {
    const v = turned[k] * x + turned[k + 4] * height + turned[k + 8] * y;
    return k < 2 ? Math.round(v / pixel) * pixel : v;
  };
  [0, 1, 2].forEach((k) => (turned[k + 12] = -snap(k)));
  return { sunView: multiply(parallel(wide, DEEP), turned), shadePixel: pixel };
}

/** Declared by everything that is lit. */
export const LIT = `
uniform vec3 eye, sunWay, sunLight, skyLight, haze;
uniform vec4 ring;
uniform vec2 size;
uniform mat4 sunView;
uniform float time, shadePixel, far, dark, quiet;
uniform sampler2D ground, state;
uniform sampler2DShadow shade;

float hash(vec2 p) {
  p = fract(p * vec2(0.1031, 0.1030));
  p += dot(p, p.yx + 33.33);
  return fract((p.x + p.y) * p.x);
}

float noise(vec2 p) {
  vec2 cell = floor(p), k = fract(p);
  k = k * k * (3.0 - 2.0 * k);
  float a = mix(hash(cell), hash(cell + vec2(1, 0)), k.x);
  return mix(a, mix(hash(cell + vec2(0, 1)), hash(cell + vec2(1, 1)), k.x), k.y);
}

/** The share of the sun that reaches a point. */
float sunlit(vec3 at, vec3 normal) {
  vec3 p = (sunView * vec4(at + normal * shadePixel * 1.6, 1)).xyz * 0.5 + 0.5;
  if (max(abs(p.x - 0.5), abs(p.y - 0.5)) > 0.495 || p.z > 1.0) return 1.0; // nobody looked so far for shade
  vec2 step = 0.75 / vec2(textureSize(shade, 0));
  float sum = 0.0;
  for (int k = 0; k < 4; k++) {
    vec2 off = vec2(k & 1, k >> 1) * 2.0 - 1.0;
    sum += texture(shade, vec3(p.xy + off * step, p.z - 0.0008));
  }
  return sum / 4.0;
}

/** Light of the fires nearby. It comes from the side where the ground is brighter. */
vec3 firelight(vec3 at, vec3 normal) {
  float flicker = 0.92 + 0.08 * sin(time * 9.0 + at.x * 2.0) * sin(time * 6.3 + at.z);
  float glow = texture(state, at.xz / size).r;
  if (glow < 0.02) return vec3(0);
  float east = texture(state, (at.xz + vec2(0.7, 0)) / size).r - texture(state, (at.xz - vec2(0.7, 0)) / size).r;
  float south = texture(state, (at.xz + vec2(0, 0.7)) / size).r - texture(state, (at.xz - vec2(0, 0.7)) / size).r;
  float facing = dot(normal, normalize(vec3(east, 0.16, south)));
  glow *= 0.62 + 0.55 * max(0.0, facing);
  return vec3(1.0, 0.58, 0.25) * glow * (0.35 + 0.65 * glow) * (0.18 + 0.85 * dark) * flicker;
}

/** A colour as it looks in this light, with the haze of the distance. \`open\`: how much sky it sees. Shade is cool
 * and full of sky from above, and warm with what the ground throws back from below; edges catch a little of the sky. */
vec3 shine(vec3 colour, vec3 at, vec3 normal, float open) {
  float lively = step(5.0, open); // what a view colours: all else steps back while one is on
  open -= 10.0 * lively;
  float sun = clamp(dot(normal, sunWay) * 0.88 + 0.12, 0.0, 1.0);
  if (sun > 0.0) sun *= sunlit(at, normal);
  vec3 above = skyLight * vec3(1.0, 1.04, 1.12), below = skyLight * vec3(1.0, 0.8, 0.62) + sunLight * vec3(0.1, 0.075, 0.045);
  vec3 sky = mix(below, above, 0.5 + 0.5 * normal.y) * open;
  float edge = 1.0 - max(0.0, dot(normal, normalize(eye - at)));
  vec3 light = sunLight * 1.12 * sun + sky * (1.0 + 0.9 * edge * edge * edge) + firelight(at, normal);
  light = mix(light, vec3(0.66 + 0.42 * sun * (1.0 - dark) + 0.24 * normal.y) * mix(vec3(1), vec3(0.8, 0.86, 1.0), dark), quiet * 0.9);
  vec3 seen = colour * sqrt(light);
  // Like paint: a little more colour than there is in the world.
  seen = max(vec3(0), mix(vec3(dot(seen, vec3(0.3, 0.55, 0.15))), seen, 1.14));
  seen = mix(seen, mix(vec3(dot(seen, vec3(0.3, 0.59, 0.11))), vec3(0.95, 0.92, 0.85), 0.46), quiet * 0.9 * (1.0 - lively));
  return mix(seen, haze, smoothstep(far * 1.6, far * 3.4, distance(at, eye)));
}
`;
