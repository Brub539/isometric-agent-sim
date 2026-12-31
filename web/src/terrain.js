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

const FRAGMENT = `
in vec3 at, normal;
in float open;
out vec4 colour;
uniform sampler2D claims, rivals;
uniform float claiming;
${LIT}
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
