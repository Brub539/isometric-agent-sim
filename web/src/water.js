// The sea, and rivers and ponds as full as they are. The surface sinks into its bed as a pool dries up.

import { DROP } from "./ground.js";
import { FINE, SEA_LEVEL } from "./land.js";
import { LIT } from "./light.js";
import { FRESH, SEA } from "./names.js";
import { PIECE, Program, Surface } from "./gl.js";
import { HEIGHTS } from "./terrain.js";

const OPEN = 2; // tiles from the coast from which on the sea is drawn in whole tiles
const BEYOND = 260; // tiles that the sea goes on past the map
const AROUND = 2; // tiles from one that has turned to the farthest whose waters look different, see `reshape` in land.js
const WIDE = 6; // numbers of a corner

const VERTEX = `
layout(location = 0) in vec4 place; // x, y, height, and how fresh it is
layout(location = 1) in vec2 flows;
uniform mat4 view;
uniform vec2 size;
uniform sampler2D state;
out vec3 at;
out vec2 flow;
out float deep, fresh, ice;
${HEIGHTS}
void main() {
  vec4 here = vec4(0);
  for (int k = 0; k < 4; k++) here += 0.25 * texture(state, (place.xy + vec2(k & 1, k >> 1) - 0.5) / size);
  at = vec3(place.x, place.z - here.g * ${DROP} * place.w, place.y);
  bool inside = all(greaterThanEqual(place.xy, vec2(0))) && all(lessThanEqual(place.xy, size));
  deep = inside ? at.y - height(ivec2(round(place.xy * ${FINE}.0))) : 3.0;
  flow = flows;
  fresh = place.w;
  ice = here.b * place.w;
  gl_Position = view * vec4(at, 1);
}`;

const FRAGMENT = `
in vec3 at;
in vec2 flow;
in float deep, fresh, ice;
out vec4 colour;
${LIT}
const vec3 SHALLOW = vec3(0.44, 0.73, 0.75), DEEP = vec3(0.13, 0.44, 0.555);
const vec3 RIVER = vec3(0.42, 0.75, 0.83), FROZEN = vec3(0.87, 0.93, 0.955);
void main() {
  if (deep < 0.0) discard;
  vec3 salt = mix(SHALLOW, DEEP, smoothstep(0.05, 1.05, deep));
  vec3 seen = mix(salt, RIVER, fresh);
  float speed = length(flow);
  vec2 way = speed > 0.01 ? flow / speed : vec2(0.8, 0.6);
  vec2 along = vec2(dot(at.xz, way), dot(at.xz, vec2(-way.y, way.x)));
  float hurry = mix(0.35, 1.3, min(1.0, speed));
  float waves = noise(vec2(along.x * mix(1.5, 1.1, fresh) - time * hurry, along.y * mix(2.0, 5.0, fresh)));
  waves += 0.5 * noise(at.xz * 4.0 + time * 0.3) - 0.75;
  float calm = (1.0 - ice) * (1.0 - smoothstep(0.6, 1.2, distance(at, eye) / far));
  seen += waves * mix(0.05, 0.1, fresh * min(1.0, speed)) * calm;
  seen = mix(seen, FROZEN, ice);
  vec3 up = normalize(vec3(waves * 0.06 * calm, 1, waves * 0.04 * calm));
  float foam = (1.0 - smoothstep(0.03, 0.075, deep + 0.03 * waves)) * (1.0 - ice) * mix(0.55, 0.25, fresh);
  seen = shine(mix(seen, vec3(0.95, 0.98, 0.98), foam), at, up, 1.0);
  float cover = mix(smoothstep(-0.02, 0.5, deep) * 0.5 + 0.5, 0.96, ice);
  colour = vec4(seen, cover * smoothstep(0.0, 0.025, deep));
}`;

export class Water {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
  }

  begin(land) {
    this.surface?.drop();
    this.surface = new Surface(this.gl, [4, 2], [], []);
    const far = { corners: [], triangles: [] }; // the open sea around the map, which is always drawn
    const { width: w, height: h } = land;
    const long = w + 2 * BEYOND;
    for (const strip of [
      [-BEYOND, -BEYOND, long, BEYOND],
      [-BEYOND, h, long, BEYOND],
      [-BEYOND, 0, BEYOND, h],
      [w, 0, BEYOND, h],
    ])
      sheet(far, strip, 1, () => [SEA_LEVEL, 0, 0, 0]);
    this.parts = new Map([[-1, packed(far)]]);
    for (let y = 0; y < h; y += PIECE) for (let x = 0; x < w; x += PIECE) this.lay(land, x, y);
    this.join();
  }

  /** Lays the waters anew around the tiles where the land says that they have turned. */
  turn(land) {
    const { width: w, height: h, turned } = land;
    const pieces = new Set();
    const first = (at) => at - (at % PIECE);
    for (const t of turned) {
      const [x, y] = [t % w, (t / w) | 0];
      for (const v of [Math.max(0, y - AROUND), Math.min(h - 1, y + AROUND)])
        for (const u of [Math.max(0, x - AROUND), Math.min(w - 1, x + AROUND)]) pieces.add(first(v) * w + first(u));
    }
    turned.clear();
    for (const t of pieces) this.lay(land, t % w, (t / w) | 0);
    this.join();
  }

  /** The waters of the piece of land that begins at a tile. */
  lay(land, x0, y0) {
    const { width: w, height: h } = land;
    const net = { corners: [], triangles: [] };
    for (let y = y0; y < Math.min(h, y0 + PIECE); y++)
      for (let x = x0; x < Math.min(w, x0 + PIECE); x++) {
        if (land.offshore[y * w + x] >= OPEN) sheet(net, [x, y, 1, 1], 1, () => [SEA_LEVEL, 0, 0, 0]);
        else if (wetNear(land, x, y)) sheet(net, [x, y, 1, 1], FINE, (u, v) => full(land, u, v));
      }
    this.parts.set(y0 * w + x0, { x: x0 + PIECE / 2, y: y0 + PIECE / 2, ...packed(net) });
  }

  /** Makes one surface of all pieces, with the sea beyond the map last. */
  join() {
    const parts = [...this.parts.values()];
    parts.push(parts.shift());
    const long = (name) => parts.reduce((n, part) => n + part[name].length, 0);
    const [corners, triangles] = [new Float32Array(long("corners")), new Uint32Array(long("triangles"))];
    let [corner, first] = [0, 0];
    this.pieces = [];
    for (const part of parts) {
      corners.set(part.corners, corner * WIDE);
      for (let k = 0; k < part.triangles.length; k++) triangles[first + k] = part.triangles[k] + corner;
      this.pieces.push({ x: part.x, y: part.y, first, count: part.triangles.length });
      corner += part.corners.length / WIDE;
      first += part.triangles.length;
    }
    this.beyond = this.pieces.pop().first;
    this.pieces = this.pieces.filter(({ count }) => count);
    this.surface.load(corners, triangles);
  }

  /** `sees` says whether a round piece of land is in sight. */
  draw(scene, sees) {
    const { gl, surface } = this;
    this.program.use(scene);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    surface.drawPieces(this.pieces, sees);
    surface.draw(this.beyond, surface.count - this.beyond);
    gl.disable(gl.BLEND);
  }
}

const packed = ({ corners, triangles }) => ({ corners: new Float32Array(corners), triangles: new Uint32Array(triangles) });

/** Whether there is water on a tile or on one that touches it. */
function wetNear({ width, height, kind }, x, y) {
  for (let v = Math.max(0, y - 1); v <= Math.min(height - 1, y + 1); v++)
    for (let u = Math.max(0, x - 1); u <= Math.min(width - 1, x + 1); u++)
      if ([SEA, FRESH].includes(kind[v * width + u])) return true;
  return false;
}

/** Height, freshness and flow of the water at a point, when there is as much as there can be. */
function full(land, x, y) {
  const at = (y * FINE * land.side + x * FINE) * 4;
  return land.water.subarray(at, at + 4);
}

/** Adds a piece of water, cut into `n` parts along each side. */
function sheet({ corners, triangles }, [x, y, wide, high], n, at) {
  const first = corners.length / WIDE;
  for (let j = 0; j <= n; j++)
    for (let i = 0; i <= n; i++) {
      const [u, v] = [x + (i * wide) / n, y + (j * high) / n];
      corners.push(u, v, ...at(u, v));
    }
  for (let j = 0; j < n; j++)
    for (let i = 0; i < n; i++) {
      const a = first + j * (n + 1) + i;
      triangles.push(a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2);
    }
}
