// The ground as one mesh. Its corners know only where they are; the heights come from a picture, so
// that levelling the ground under a new home changes a few numbers and no geometry.

import { LIT } from "./light.js";
import { HELD } from "./groups.js";
import { FINE } from "./land.js";
import { Picture, Program, Surface, pieces } from "./gl.js";

const UNDER = 3; // tiles of sea floor drawn beyond the coast. Farther out the sea hides it
const COARSE = 2; // steps between two corners in the mesh that only casts shadows

/** Reads the picture of heights at a corner of the mesh. */
export const HEIGHTS = `
uniform sampler2D heights;
float height(ivec2 p) {
  return texelFetch(heights, clamp(p, ivec2(0), textureSize(heights, 0) - 1), 0).r;
}
`;

const VERTEX = `
layout(location = 0) in vec2 place;
uniform mat4 view;
out vec3 at, normal;
out float open;
${HEIGHTS}
void main() {
  ivec2 p = ivec2(place);
  float h = height(p);
  at = vec3(place.x, h * ${FINE}.0, place.y) / ${FINE}.0;
  gl_Position = view * vec4(at, 1);
#ifndef SHADE
  vec2 near = vec2(height(p - ivec2(1, 0)) - height(p + ivec2(1, 0)),
                   height(p - ivec2(0, 1)) - height(p + ivec2(0, 1)));
  normal = normalize(vec3(near.x, 2.0 / ${FINE}.0, near.y));
  // A hollow sees less of the sky than a hilltop.
  float wide = height(p - ivec2(5, 0)) + height(p + ivec2(5, 0))
             + height(p - ivec2(0, 5)) + height(p + ivec2(0, 5));
  open = clamp(1.0 + (h - wide / 4.0) * 0.55, 0.55, 1.1);
#endif
}`;

// The squares for a building: see grid.js for what the four bytes of each say.
const GRID = `
/** Near a line, from 1 to 0. \`per\`: lines on a tile. */
float ruled(vec2 p, float per, float wide) {
  vec2 off = abs(fract(p * per + 0.5) - 0.5) / per;
  vec2 pixels = max(fwidth(p), vec2(1e-4));
  vec2 near = 1.0 - smoothstep(vec2(wide), wide + pixels, off);
  return max(near.x, near.y);
}
vec4 square(vec2 p) { return floor(texelFetch(squares, clamp(ivec2(floor(p)), ivec2(0), textureSize(squares, 0) - 1), 0) * 255.0 + 0.5); }
vec3 gridded(vec3 seen, vec2 p) {
  const vec3 FITS = vec3(0.25, 0.85, 0.42), ROOM = vec3(0.9, 0.86, 0.35), TAKEN = vec3(0.98, 0.45, 0.16), UNFIT = vec3(0.23, 0.27, 0.4);
  vec4 q = square(p);
  int state = int(q.r), mark = int(q.a);
  float close = 1.0 - smoothstep(18.0, 34.0, far * 0.5);
  // Stripes besides colour, for whoever cannot tell the colours apart.
  float stripe = step(0.5, fract((p.x + p.y) * 2.0));
  if (state == 1) seen = mix(seen, FITS, 0.42);
  else if (state == 2) seen = mix(seen, ROOM, 0.3);
  else if (state == 3) seen = mix(seen, TAKEN, 0.42 + 0.2 * stripe);
  else if (state == 4) seen = mix(seen, UNFIT, 0.5);
  else if (state == 5) seen = mix(seen, vec3(1.0, 0.93, 0.75), 0.4);
  // The 16 small squares of each: those that don't carry are dotted.
  ivec2 small = ivec2(floor(fract(p) * 4.0));
  int k = small.y * 4 + small.x;
  int soft = k < 8 ? (int(q.g) >> k) & 1 : (int(q.b) >> (k - 8)) & 1;
  float dot_ = 1.0 - smoothstep(0.24, 0.32, length(fract(p * 4.0) - 0.5));
  if (soft == 1) seen = mix(seen, UNFIT, close * (0.25 + 0.6 * dot_));
  seen = mix(seen, vec3(1), 0.16 * close * ruled(p, 4.0, 0.0));
  seen = mix(seen, vec3(1), (0.25 + 0.3 * close) * ruled(p, 1.0, 0.01));
  if (mark == 0) return seen;
  vec3 tint = mark == 1 ? vec3(1) : mark == 2 ? vec3(0.95, 0.12, 0.16) : vec3(1);
  if (mark == 3) return mix(seen, tint, 0.55 * dot_);
  // The outline runs where the next square is not marked the same.
  vec2 u = fract(p);
  float edge = 1.0;
  if (int(square(p + vec2(1, 0)).a) != mark) edge = min(edge, 1.0 - u.x);
  if (int(square(p - vec2(1, 0)).a) != mark) edge = min(edge, u.x);
  if (int(square(p + vec2(0, 1)).a) != mark) edge = min(edge, 1.0 - u.y);
  if (int(square(p - vec2(0, 1)).a) != mark) edge = min(edge, u.y);
  seen = mix(seen, tint, mark == 1 ? 0.25 : 0.4);
  return mix(seen, tint, 1.0 - smoothstep(0.07, 0.07 + fwidth(p.x) + fwidth(p.y), edge));
}`;

const FRAGMENT = `
in vec3 at, normal;
in float open;
out vec4 colour;
uniform sampler2D claims, rivals;
uniform float claiming;
uniform sampler2D squares;
uniform float gridding;
${LIT}
${GRID}
const vec3 STONE = vec3(0.66, 0.63, 0.585), WHITE = vec3(0.95, 0.965, 0.98);
void main() {
  vec3 up = normalize(normal);
  vec4 cover = texture(ground, at.xz / size);
  float grain = noise(at.xz * 2.3) * 0.6 + noise(at.xz * 7.0) * 0.4;
  vec3 seen = cover.rgb * (0.97 + 0.06 * grain);
  float steep = 1.0 - smoothstep(0.54, 0.74, up.y + 0.06 * grain);
  vec3 stone = STONE * (0.9 + 0.12 * noise(vec2(at.y * 9.0, (at.x + at.z) * 0.7)));
  seen = mix(seen, stone, steep * 0.85);
  seen = mix(seen, WHITE, cover.a * smoothstep(0.62, 0.86, up.y + 0.1 * grain));
  // Whose land it is: the more of it they have the more of their colour, and a line where it is theirs. Where
  // two are after it their colours lie side by side in stripes, the wider the more somebody has.
  vec4 held = texture(claims, at.xz / size), rival = texture(rivals, at.xz / size);
  float line = 1.0 - smoothstep(0.03, 0.06, abs(held.a - ${HELD}));
  vec3 theirs = held.rgb / max(held.a, 0.01);
  float share = rival.a / max(held.a + rival.a, 0.01);
  float stripe = step(fract((at.x + at.z) * 0.7), share) * smoothstep(0.04, 0.1, rival.a);
  theirs = mix(theirs, rival.rgb / max(rival.a, 0.01), stripe);
  float much = 0.55 * smoothstep(0.04, 0.8, held.a) + 0.25 * smoothstep(0.04, 0.1, rival.a);
  seen = mix(seen, theirs, claiming * max(much, 0.6 * line));
  if (gridding > 0.0) seen = gridded(seen, at.xz);
  // Where water was poured it is dark until that dries.
  seen *= 1.0 - 0.45 * smoothstep(0.15, 0.55, texture(state, at.xz / size).a + 0.3 * (grain - 0.5));
  seen = shine(seen, at, up, open);
  float edge = abs(distance(at.xz, ring.xy) - ring.z) - ring.w;
  colour = vec4(mix(seen, vec3(1), 1.0 - smoothstep(0.0, ring.w * 0.5, edge)), 1);
}`;

export class Terrain {
  constructor(gl) {
    this.gl = gl;
    this.lit = new Program(gl, VERTEX, FRAGMENT);
    this.shade = new Program(gl, `#define SHADE\n${VERTEX}`, "void main() {}");
  }

  /** Lays the mesh over an island. */
  begin(land) {
    this.land = land;
    this.heights?.drop();
    this.heights = new Picture(this.gl, 2, land.side, land.rows, { heights: true });
    const [corners, triangles, numbers] = [[], [], new Map()];
    const corner = (u, v) => {
      const at = v * land.side + u;
      if (!numbers.has(at)) numbers.set(at, corners.push(u, v) / 2 - 1);
      return numbers.get(at);
    };
    const mesh = (step) => pieces(land, triangles, (x, y) => this.tile(x, y, step, corner, triangles));
    [this.fine, this.coarse] = [mesh(1), mesh(COARSE)];
    this.surface = new Surface(this.gl, [2], corners, triangles);
    this.level();
  }

  /** `step`: how many heights lie between two corners. */
  tile(x, y, step, corner, triangles) {
    if (this.land.offshore[y * this.land.width + x] > UNDER) return;
    for (let v = y * FINE; v < (y + 1) * FINE; v += step)
      for (let u = x * FINE; u < (x + 1) * FINE; u += step) {
        const [r, w] = [u + step, v + step];
        const [a, b, c, d] = [corner(u, v), corner(r, v), corner(u, w), corner(r, w)];
        triangles.push(a, c, b, b, c, d);
      }
  }

  /** Call after the heights have changed. */
  level() {
    this.heights.load(this.land.heights);
  }

  /** `sees` says whether a round piece of land is in sight. */
  draw(scene, sees) {
    (scene.shading ? this.shade : this.lit).use(scene);
    this.surface.drawPieces(scene.shading || scene.distant ? this.coarse : this.fine, sees);
  }
}
