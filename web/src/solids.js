// Solid shapes put together from balls, rods and boxes, and how all of them are drawn: many copies of
// one solid in a single call, each with its own place, size, heading and colour.

import { Program } from "./gl.js";
import { CORNER } from "./lighter.js";
import { LIT } from "./light.js";
import { rgb } from "./theme.js";

/** What something is made of, which shows from near by: straw in layers, the grain of wood, stone, leaves, fur, and what
 * shines by itself in the dark. */
export const [OF_PAINT, OF_STRAW, OF_WOOD, OF_STONE, OF_LEAVES, OF_FUR, OF_LIGHT] = Array(7).keys();
/** Painted in the colour of each copy, `share` of it, over a tone of its own. What it is made of goes along with that. */
export const own = (tone = "#ffffff", share = 1, stuff = OF_PAINT) => [...rgb(tone).map((c) => c / 255), share + 2 * stuff];
/** In a colour of its own, and made of something. */
export const made = (tone, stuff) => own(tone, 0, stuff);
/** Colours that stand for a stuff wherever something is built of it. */
const STUFFS = new Map([
  ...["#a97c4f", "#c49a68", "#6f5038", "#9a7350", "#b58a5a", "#80593a", "#9b7047", "#b58a59", "#7b583a", "#c39a69", "#b88d5c", "#a47c52", "#b88f62", "#8a6748", "#b08a5c", "#a67f53", "#8a6742"].map((tone) => [tone, OF_WOOD]),
  ...["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95", "#a9a6a0", "#bab6ae", "#98958f"].map((tone) => [tone, OF_STONE]),
  ...["#e6d3a3", "#d3bd87", "#dcc68f", "#cbb37a", "#c0a86e", "#c9b07a", "#b99f68", "#8f8579", "#80766b"].map((tone) => [tone, OF_STRAW]),
]);
const CUT = own("#d6b07c", 0); // the end of a log
const paint = (colour) => (typeof colour === "string" ? own(colour, 0, STUFFS.get(colour) ?? OF_PAINT) : colour);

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
    this.nets = []; // where its round faces lie among the points, so that they can be taken with fewer corners: see lighter()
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
    if (corners.length > 5) this.nets.push({ at: this.points.length, fan: corners.length });
    const normal = unit(cross(minus(corners[1], corners[0]), minus(corners[2], corners[0])));
    for (let k = 2; k < corners.length; k++)
      for (const p of [corners[0], corners[k - 1], corners[k]]) this.corner(p, normal, paint(colour));
    return this;
  }

  /** A grid of round faces. `at(i, j)` gives the place and normal of a corner. */
  weave(columns, rows, at, colour) {
    this.nets.push({ at: this.points.length, columns, rows });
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

  /** A ball that is not quite round, as if made by hand: `seed` says where its bumps are. */
  clump([x, y, z], [rx, ry, rz], colour, seed, { sides = 7, rows = 5, rough = 0.12, to = 1 } = {}) {
    const bump = ([a, b, c]) => 1 + rough * (Math.sin(3.1 * a + seed) * Math.cos(2.7 * c - seed * 1.7) + 0.6 * Math.sin(4.3 * b + 2.1 * seed + 2 * a));
    const spot = (i, j) => {
      const n = onBall((i % sides) / sides + (j % 2 ? 0.5 / sides : 0), (to * j) / rows);
      const k = bump(n);
      return [x + rx * n[0] * k, y + ry * n[1] * k, z + rz * n[2] * k];
    };
    const at = (i, j) => {
      const place = spot(i, j);
      return [place, unit([(place[0] - x) / rx ** 2, (place[1] - y) / ry ** 2, (place[2] - z) / rz ** 2])];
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
      const wood = typeof colour === "string" && STUFFS.get(colour) === OF_WOOD && Math.max(ra, rb) > 0.035;
      if (Math.hypot(...minus(rim[0], end)) > 1e-6) this.face(j ? rim.toReversed() : rim, wood ? CUT : colour);
    }
    return this;
  }

  /** Turned on a lathe: `rings` from below, each [radius, height] and, where it changes, the colour from there on.
   * `deep`: how much thinner it is from front to back, `off` where its middle stands. */
  turned(rings, colour, { sides = 8, deep = 1, off = [0, 0] } = {}) {
    const n = rings.length;
    const slope = (j) => {
      const [[r0, y0], [r1, y1]] = [rings[Math.max(0, j - 1)], rings[Math.min(n - 1, j + 1)]];
      return [y1 - y0, r0 - r1];
    };
    const at = (i, j) => {
      const angle = (i / sides) * 2 * Math.PI;
      const [out, up] = slope(j);
      const [s, c] = [Math.sin(angle), Math.cos(angle)];
      return [[off[0] + rings[j][0] * s, rings[j][1], off[1] + rings[j][0] * c * deep], unit([out * s * deep, up, out * c])];
    };
    this.nets.push({ at: this.points.length, columns: sides, rows: n - 1, upward: true });
    for (let j = 0, now = colour; j < n - 1; j++) {
      now = rings[j][2] ?? now;
      for (let i = 0; i < sides; i++) {
        const [a, b, c, d] = [at(i, j + 1), at(i + 1, j + 1), at(i, j), at(i + 1, j)];
        for (const [place, normal] of [a, c, b, b, c, d]) this.corner(place, normal, paint(now));
      }
    }
    return this;
  }

  /** A box between two corners whose edges are cut off, `by` so much: light catches on them. */
  block([x0, y0, z0], [x1, y1, z1], colour, by = 0.02) {
    const [cx, cz] = [(x0 + x1) / 2, (z0 + z1) / 2];
    const ring = (y, less) => {
      const [hx, hz] = [(x1 - x0) / 2 - less, (z1 - z0) / 2 - less];
      const k = Math.min(by, hx * 0.5, hz * 0.5);
      return [[hx - k, hz], [hx, hz - k], [hx, k - hz], [hx - k, -hz], [k - hx, -hz], [-hx, k - hz], [-hx, hz - k], [k - hx, hz]].map(([x, z]) => [cx + x, y, cz + z]);
    };
    const all = [ring(y0, 0), ring(y1 - by, 0), ring(y1, by)];
    for (let j = 0; j < 2; j++) for (let k = 0; k < 8; k++) this.face([all[j][k], all[j][(k + 1) % 8], all[j + 1][(k + 1) % 8], all[j + 1][k]], colour);
    return this.face(all[2], colour);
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
out vec2 grain; // across and up the face that a corner belongs to
flat out float stuff;
float share() { return mod(paint.a, 2.0); } // of the colour of the copy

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
  tone = paint.rgb * mix(vec3(1), dress.rgb, share());
  stuff = floor(paint.a * 0.5);
  grain = vec2(dot(point.xz, normalize(vec2(facing.z, -facing.x) + 1e-4)), point.y);
  open = 0.66 + 0.34 * clamp(p.y * 1.5, 0.0, 1.0);
  fade = 0.0;
  gl_Position = view * vec4(at, 1);
}
`;

const FRAGMENT = `
in vec3 at, normal, tone;
in float open, fade;
in vec2 grain;
flat in float stuff;
uniform float snowy;
#ifndef SHADE
out vec4 colour;
#endif
${LIT}
/** How a stuff looks from near by: how much lighter or darker it is there. From farther off it is even. */
vec3 worked(vec3 seen, vec3 up) {
  int kind = int(stuff + 0.5);
  if (kind == 0) return seen;
  float per = max(fwidth(grain.x), fwidth(grain.y)) + 1e-5; // of it on a pixel
  if (kind == ${OF_STRAW}) {
    float strands = noise(vec2(grain.x * 46.0, grain.y * 5.0)) - 0.5;
    float row = fract(grain.y * 6.5 + 0.35 * noise(vec2(grain.x * 9.0, floor(grain.y * 6.5))));
    float fine = 1.0 - smoothstep(0.006, 0.02, per), rough = 1.0 - smoothstep(0.03, 0.09, per);
    return seen * (1.0 + 0.34 * strands * fine - (0.3 * smoothstep(0.35, 0.0, row) - 0.1 * row) * rough);
  }
  if (kind == ${OF_WOOD}) return seen * (1.0 + (1.0 - smoothstep(0.008, 0.025, per)) * (0.3 * (noise(vec2(grain.x * 4.0, grain.y * 60.0)) - 0.5) + 0.14 * (noise(at.xz * 5.0) - 0.5)));
  if (kind == ${OF_STONE}) return seen * (1.0 + (1.0 - smoothstep(0.01, 0.04, per)) * (0.2 * noise(grain * 22.0) + 0.16 * noise(grain * 7.0) - 0.18));
  if (kind == ${OF_LEAVES}) {
    // Light comes through at the top, and leaves show as dabs of a brush.
    float dabs = noise(vec2(at.x * 8.0 + at.y * 6.0, at.z * 8.0 - at.y * 7.0)) * 0.55 + noise(vec2(at.x - at.z + at.y * 0.3, at.y + 0.5 * at.x) * 15.0) * 0.45;
    float fine = 1.0 - smoothstep(0.015, 0.05, per);
    return seen * (0.96 + 0.1 * up.y) * (1.0 + 0.4 * (dabs - 0.5) * fine) + vec3(0.03, 0.02, 0.0) * max(0.0, up.y);
  }
  if (kind == ${OF_FUR}) return seen * (1.0 + 0.24 * (1.0 - smoothstep(0.008, 0.03, per)) * (noise(vec2(grain.x * 14.0, grain.y * 40.0)) - 0.5));
  return seen;
}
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
  seen = worked(seen, up);
  float snow = snowy * texture(ground, at.xz / size).a * smoothstep(0.35, 0.75, up.y);
  colour = vec4(shine(mix(seen, vec3(0.95, 0.965, 0.98), snow), at, up, open), 1);
  if (stuff > ${OF_LIGHT - 0.5}) colour.rgb = mix(colour.rgb, tone * 1.1, dark);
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
  // Leaves are never quite still.
  if (paint.a > ${2 * OF_LEAVES - 0.5} && paint.a < ${2 * OF_LEAVES + 1.5}) p += sway * 0.016 * (1.0 + length(wind)) * sin(time * 2.6 + spot.xzx * 3.0 + point.zxy * 9.0);
  settle(p, facing, size);
}`;
