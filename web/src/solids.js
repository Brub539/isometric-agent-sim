// Solid shapes put together from balls, rods and boxes, and how all of them are drawn: many copies of
// one solid in a single call, each with its own place, size, heading and colour.

import { Program } from "./gl.js";
import { LIT } from "./light.js";
import { rgb } from "./theme.js";

/** Painted in the colour of each copy, `share` of it, over a tone of its own. */
export const own = (tone = "#ffffff", share = 1) => [...rgb(tone).map((c) => c / 255), share];
const paint = (colour) => (typeof colour === "string" ? own(colour, 0) : colour);

export const CORNER = 11; // numbers for each: place, normal, paint and part
const minus = (a, b) => a.map((c, k) => c - b[k]);
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const unit = (v) => v.map((c) => c / (Math.hypot(...v) || 1));

/** Points in a circle around the middle, each [x, z]. */
export const around = (n, reach, turn = 0) =>
  Array.from({ length: n }, (_, k) => {
    const angle = turn + (k * 2 * Math.PI) / n;
    return [reach * Math.sin(angle), reach * Math.cos(angle)];
  });

/** A point of the unit ball: `round` and `down`, from 0 to 1, are how far around and down it lies. */
function onBall(round, down) {
  const [a, b] = [round * 2 * Math.PI, down * Math.PI];
  return [Math.sin(b) * Math.sin(a), Math.cos(b), Math.sin(b) * Math.cos(a)];
}

/** Corners in threes, each with its place, normal, paint and the part of the body it belongs to. */
export class Solid {
  constructor() {
    this.points = [];
    this.which = 0;
  }

  /** What follows belongs to part `k`, which the shader may move by itself. */
  part(k) {
    this.which = k;
    return this;
  }

  /** Makes everything painted in a colour part `k`. */
  mark(colour, k) {
    const wanted = paint(colour);
    for (let at = 0; at < this.points.length; at += CORNER)
      if (wanted.every((c, n) => c === this.points[at + 6 + n])) this.points[at + CORNER - 1] = k;
  }

  corner(place, normal, colour) {
    this.points.push(...place, ...normal, ...colour, this.which);
  }

  /** A flat face with three or four corners, counterclockwise from outside. */
  face(corners, colour) {
    const normal = unit(cross(minus(corners[1], corners[0]), minus(corners[2], corners[0])));
    for (let k = 2; k < corners.length; k++)
      for (const p of [corners[0], corners[k - 1], corners[k]]) this.corner(p, normal, paint(colour));
    return this;
  }

  /** A grid of round faces. `at(i, j)` gives the place and normal of a corner. */
  weave(columns, rows, at, colour) {
    for (let j = 0; j < rows; j++)
      for (let i = 0; i < columns; i++) {
        const [a, b, c, d] = [at(i, j), at(i + 1, j), at(i, j + 1), at(i + 1, j + 1)];
        for (const [place, normal] of [a, c, b, b, c, d]) this.corner(place, normal, paint(colour));
      }
    return this;
  }

  /** A ball, or an egg with a radius for each axis. `from` and `to`, 0 to 1, cut it at top and bottom. */
  ball([x, y, z], [rx, ry, rz], colour, { sides = 8, rows = 5, from = 0, to = 1 } = {}) {
    const at = (i, j) => {
      const n = onBall(i / sides, from + ((to - from) * j) / rows);
      const place = [x + rx * n[0], y + ry * n[1], z + rz * n[2]];
      return [place, unit([n[0] / rx, n[1] / ry, n[2] / rz])];
    };
    return this.weave(sides, rows, at, colour);
  }

  /** A ball drawn out upwards: round ends around `low` and `high`, straight between them. */
  capsule(low, high, [rx, ry, rz], colour, { sides, rows }) {
    const at = (i, j) => {
      const upper = j <= rows;
      const n = onBall(i / sides, (upper ? j : j - 1) / (2 * rows));
      const place = [rx * n[0], (upper ? high : low) + ry * n[1], rz * n[2]];
      return [place, unit([n[0] / rx, n[1] / ry, n[2] / rz])];
    };
    return this.weave(sides, 2 * rows + 1, at, colour);
  }

  /** A rod from one point to another, thinner or thicker at its end: a radius of 0 makes a cone. */
  rod(a, b, [ra, rb], colour, { sides = 6, caps = true } = {}) {
    const way = unit(minus(b, a));
    const side = unit(cross(way, Math.abs(way[1]) > 0.9 ? [0, 0, 1] : [0, 1, 0]));
    const over = cross(side, way);
    const long = Math.hypot(...minus(b, a));
    const at = (i, j) => {
      const angle = -(i / sides) * 2 * Math.PI;
      const out = side.map((c, k) => c * Math.cos(angle) + over[k] * Math.sin(angle));
      const [end, r] = j ? [a, ra] : [b, rb];
      const normal = unit(out.map((c, k) => c * long + way[k] * (ra - rb)));
      return [end.map((c, k) => c + out[k] * r), normal];
    };
    this.weave(sides, 1, at, colour);
    if (!caps) return this;
    for (const [end, j] of [[b, 0], [a, 1]]) {
      const rim = Array.from({ length: sides }, (_, i) => at(i, j)[0]);
      if (Math.hypot(...minus(rim[0], end)) > 1e-6) this.face(j ? rim.toReversed() : rim, colour);
    }
    return this;
  }

  /** A box between two corners. */
  box([x0, y0, z0], [x1, y1, z1], colour) {
    const p = (k) => [k & 1 ? x1 : x0, k & 2 ? y1 : y0, k & 4 ? z1 : z0];
    const sides = [[1, 3, 7, 5], [4, 6, 2, 0], [2, 6, 7, 3], [0, 1, 5, 4], [4, 5, 7, 6], [1, 0, 2, 3]];
    for (const side of sides) this.face(side.map(p), colour);
    return this;
  }
}

/** The start of every shader that draws copies of a solid. */
export const VERTEX = `
layout(location = 0) in vec3 point;
layout(location = 1) in vec3 facing;
layout(location = 2) in vec4 paint;
layout(location = 3) in float part;
layout(location = 4) in vec4 spot; // x, height, y and size
layout(location = 5) in vec4 dress; // colour and heading
uniform mat4 view;
uniform vec3 eye;
uniform float time, pixel;
out vec3 at, normal, tone;
out float open, fade;

vec2 spin(vec2 p, float angle) {
  float s = sin(angle), c = cos(angle);
  return vec2(p.x * c + p.y * s, p.y * c - p.x * s);
}

/** Never smaller on screen than so many pixels. */
float visible(float size, float least) {
  return max(size, least * pixel * distance(eye, spot.xyz));
}

/** Puts a corner, moved as its solid moves, in its place in the world. */
void settle(vec3 p, vec3 n, float size) {
  p.xz = spin(p.xz, dress.w);
  n.xz = spin(n.xz, dress.w);
  at = spot.xyz + p * size;
  normal = n;
  tone = paint.rgb * mix(vec3(1), dress.rgb, paint.a);
  open = 0.72 + 0.28 * clamp(p.y * 1.6, 0.0, 1.0);
  fade = 0.0;
  gl_Position = view * vec4(at, 1);
}
`;

const FRAGMENT = `
in vec3 at, normal, tone;
in float open, fade;
uniform float snowy;
#ifndef SHADE
out vec4 colour;
#endif
${LIT}
void main() {
#ifdef FADES
  if (hash(gl_FragCoord.xy) < fade) discard;
#endif
#ifndef SHADE
  vec3 up = normalize(normal), seen = tone;
  if (!gl_FrontFacing) {
    up = -up; // the inside of something hollow
    seen *= 0.6;
  }
  float snow = snowy * texture(ground, at.xz / size).a * smoothstep(0.35, 0.75, up.y);
  colour = vec4(shine(mix(seen, vec3(0.95, 0.965, 0.98), snow), at, up, open), 1);
#ifdef PLAIN
  colour = vec4(tone, 1);
#endif
#ifdef VEILS
  colour.a = 1.0 - fade;
#endif
#endif
}`;

/**
 * The two programs of a kind of solid: one to see it, one for its shadow. `shape` is a main for the
 * corners that ends in settle(). A solid that `fades` lets go of single pixels; through one that `veils`
 * one sees what is behind it, if it is drawn last and blended. A `plain` one is a sign, in its colour whatever the light.
 */
export function programs(gl, shape, { fades = false, veils = false, plain = false } = {}) {
  const shade = fades ? `#define SHADE\n#define FADES\n${FRAGMENT}` : "void main() {}";
  return {
    lit: new Program(gl, VERTEX + shape, (fades ? "#define FADES\n" : veils ? "#define VEILS\n" : plain ? "#define PLAIN\n" : "") + FRAGMENT),
    shade: new Program(gl, VERTEX + shape, shade),
  };
}

export const COPY = 8; // numbers for each copy of a solid that stands still: its spot and its dress

/** For solids that stand still. Leaves sway: the higher, the more. A size below 0 is one that does not
 * go away in the distance. */
export const STANDING = `
uniform float sway, nearby;
uniform vec2 wind;
uniform vec4 clearing;
void main() {
  float gone = spot.w < 0.0 ? 0.0 : smoothstep(nearby * 0.75, nearby, distance(eye, spot.xyz));
  float size = abs(spot.w) * (1.0 - gone);
  // Whatever stands between the eye and what is being looked at makes way.
  vec2 way = normalize(eye.xz - clearing.xy), off = spot.xz - clearing.xy;
  float before = dot(off, way), beside = abs(dot(off, vec2(-way.y, way.x)));
  float r = clearing.z;
  float hides = smoothstep(-0.8, 0.1, before) * (1.0 - smoothstep(r * 3.0, r * 5.0, before));
  size *= 1.0 - clearing.w * hides * (1.0 - smoothstep(r * 0.9, r * 1.3, beside));
  vec3 p = point;
  // They lean with the wind, and gusts run through them.
  vec2 lean = spin(wind, -dress.w);
  p.xz += sway * p.y * p.y * (0.03 * sin(time * 1.4 + spot.xz * 0.7) + 0.035 * lean * (1.0 + 0.8 * sin(time * 2.1 - (spot.x + spot.z) * 0.5)));
  settle(p, facing, size);
}`;
