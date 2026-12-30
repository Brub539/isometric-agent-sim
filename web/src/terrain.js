// The ground as one mesh. Its corners know only where they are; the heights come from a picture, so
// that levelling the ground under a new home changes a few numbers and no geometry.

import { LIT } from "./light.js";
import { FINE } from "./land.js";
import { Picture, Program, Surface } from "./gl.js";

const UNDER = 3; // tiles of sea floor drawn beyond the coast. Farther out the sea hides it
const BLOCK = 10; // tiles along the side of the pieces that are left out when out of sight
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
uniform sampler2D claims;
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
  // Whose land it is: a breath of their colour, and a soft line where it ends.
  vec4 held = texture(claims, at.xz / size);
  float line = smoothstep(0.3, 0.5, held.a) * (1.0 - smoothstep(0.55, 0.8, held.a));
  seen = mix(seen, held.rgb / max(held.a, 0.01), claiming * (0.3 * smoothstep(0.4, 0.7, held.a) + 0.55 * line));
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
    const mesh = (step) => {
      const blocks = [];
      for (let y = 0; y < land.height; y += BLOCK)
        for (let x = 0; x < land.width; x += BLOCK) {
          const first = triangles.length;
          this.block(x, y, step, corner, triangles);
          const count = triangles.length - first;
          if (count) blocks.push({ x: x + BLOCK / 2, y: y + BLOCK / 2, first, count });
        }
      return blocks;
    };
    [this.fine, this.coarse] = [mesh(1), mesh(COARSE)];
    this.surface = new Surface(this.gl, [2], corners, triangles);
    this.level();
  }

  block(x0, y0, step, corner, triangles) {
    const { land } = this;
    for (let y = y0; y < Math.min(land.height, y0 + BLOCK); y++)
      for (let x = x0; x < Math.min(land.width, x0 + BLOCK); x++) {
        if (land.offshore[y * land.width + x] > UNDER) continue;
        for (let v = y * FINE; v < (y + 1) * FINE; v += step)
          for (let u = x * FINE; u < (x + 1) * FINE; u += step) {
            const [r, w] = [u + step, v + step];
            const [a, b, c, d] = [corner(u, v), corner(r, v), corner(u, w), corner(r, w)];
            triangles.push(a, c, b, b, c, d);
          }
      }
  }

  /** Call after the heights have changed. */
  level() {
    this.heights.load(this.land.heights);
  }

  /** Draws the blocks that `sees` says are in sight; blocks side by side go in one call. */
  draw(scene, sees) {
    (scene.shading ? this.shade : this.lit).use(scene);
    let run = null;
    for (const { x, y, first, count } of [...(scene.shading || scene.distant ? this.coarse : this.fine), { count: 0 }]) {
      const seen = count && sees(x, y, BLOCK * 0.75);
      if (seen && run) run.count += count;
      else if (seen) run = { first, count };
      if (seen || !run) continue;
      this.surface.draw(run.first, run.count);
      run = null;
    }
  }
}
