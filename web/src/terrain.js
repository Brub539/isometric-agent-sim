// The ground as blocks: for every tile a flat top, and a side wherever what lies beside it is lower.

import { LIT } from "./light.js";
import { HELD } from "./groups.js";
import { BANK, RISE } from "./land.js";
import { PATH } from "./lanes.js";
import { Patches, Program } from "./gl.js";
import { FRESH, SEA } from "./names.js";

const UNDER = 3; // tiles of sea floor drawn beyond the coast. Farther out the sea hides it
const RIM = 0.12; // tiles: how thick the bank is that holds water above lower ground beside it
/** The tiles around one: first those on its sides, along x, y, -x and -y, then those at its corners. */
const AROUND = [[1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-1, 1], [-1, -1], [1, -1]];

const VERTEX = `
layout(location = 0) in vec3 place;
layout(location = 1) in vec4 face; // which way it looks: 0 up, 1 to 4 to its sides; what is around it; and its tile
layout(location = 2) in vec2 span; // from where to where a side reaches
uniform mat4 view;
out vec3 at;
flat out vec4 lies;
flat out vec2 reach;
void main() {
  at = place;
  lies = face;
  reach = span;
  gl_Position = view * vec4(at, 1);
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
in vec3 at;
flat in vec4 lies;
flat in vec2 reach;
out vec4 colour;
uniform sampler2D claims, rivals;
uniform float claiming;
uniform sampler2D squares, plague;
uniform float gridding, ailing;
uniform sampler2D paths;
${LIT}
${GRID}
${PATH}
const vec3 STONE = vec3(0.66, 0.63, 0.585), WHITE = vec3(0.95, 0.965, 0.98), EARTH = vec3(0.68, 0.52, 0.37);
const float EDGE = 0.1, SHADES = 0.42; // tiles from the edge of a top that is worn round, and in the corner below a side
/** What lies around the tile: bits 0 to 7 say where it is lower, and 8 to 15 where it is higher. */
float is(int bit) { return float((int(lies.y) >> bit) & 1); }
uniform vec4 pit; // where one looks into a cellar
void main() {
  if (at.x > pit.x && at.z > pit.y && at.x < pit.z && at.z < pit.w) discard;
  // The place on its own tile, so that colours and lines end where the block does.
  vec2 u = clamp(at.xz - lies.zw, 0.002, 0.998), here = lies.zw + u;
  int side = int(lies.x);
  vec4 cover = texture(ground, (side == 0 ? at.xz : mix(here, lies.zw + 0.5, 0.35)) / size);
  float grain = noise(at.xz * 2.3) * 0.6 + noise(at.xz * 7.0) * 0.4;
  float near = 1.0 - smoothstep(26.0, 60.0, far * 0.5);
  // No two blocks are quite alike.
  float block = 0.985 + 0.03 * hash(lies.zw + 3.0);
  float thin = 0.02 + 0.5 * (fwidth(at.x) + fwidth(at.z));
  vec3 seen, up = vec3(0, 1, 0);
  float open = 1.0, trodden = 0.0;
  if (side == 0) {
    // Laid on with a brush: patches that are a little lighter or warmer, and short strokes near by.
    float patches = smoothstep(0.42, 0.58, noise(at.xz * 0.9 + 3.0)), strokes = noise(vec2(at.x * 17.0 + at.z * 6.0, at.z * 9.0 - at.x * 3.0));
    float green = smoothstep(0.02, 0.16, cover.g - max(cover.r, cover.b) * 0.93);
    seen = cover.rgb * (0.95 + 0.06 * grain) * block * mix(vec3(0.985, 1.0, 0.97), vec3(1.035, 1.02, 0.99), patches);
    seen *= 1.0 + (0.05 + 0.1 * green) * (strokes - 0.5) * (1.0 - smoothstep(0.02, 0.07, fwidth(at.x) + fwidth(at.z)));
    trodden = path(here, u) * (1.0 - 0.7 * cover.a);
    seen = mix(seen, TROD * (0.9 + 0.2 * grain), 0.85 * trodden);
    seen = mix(seen, WHITE, cover.a);
    // Edges are worn round, and catch the light.
    vec4 off = vec4(1.0 - u.x, 1.0 - u.y, u.x, u.y);
    vec4 worn = vec4(is(0), is(1), is(2), is(3)) * (1.0 - smoothstep(0.0, EDGE, off));
    up = normalize(vec3(worn.x - worn.z, 1.0, worn.y - worn.w));
    seen *= 1.0 + 0.13 * max(max(worn.x, worn.y), max(worn.z, worn.w));
    // Below a side less of the sky is seen.
    vec4 below = vec4(is(8), is(9), is(10), is(11)) * (1.0 - smoothstep(0.0, SHADES, off));
    vec4 corner = vec4(is(12), is(13), is(14), is(15)) * (1.0 - smoothstep(vec4(0), vec4(SHADES), sqrt(off.xzzx * off.xzzx + off.yyww * off.yyww)));
    vec4 shut = below * below, nook = corner * corner;
    open = 1.0 - 0.38 * max(max(max(shut.x, shut.y), max(shut.z, shut.w)), max(max(nook.x, nook.y), max(nook.z, nook.w)));
    // The seam between two blocks of one height.
    vec4 seam = 1.0 - smoothstep(0.0, thin, off);
    seen *= 1.0 - 0.03 * near * max(max(seam.x, seam.y), max(seam.z, seam.w));
  } else {
    float k = side == 1 ? 1.0 : side == 3 ? -1.0 : 0.0, m = side == 2 ? 1.0 : side == 4 ? -1.0 : 0.0;
    up = vec3(k, 0, m);
    float along = at.x * abs(m) + at.z * abs(k);
    // Turf hangs over the edge. Below it lies earth in layers, or stone under bare rock and on tall faces.
    float bright = max(cover.r, max(cover.g, cover.b)), dull = bright - min(cover.r, min(cover.g, cover.b));
    float rocky = max(1.0 - smoothstep(0.07, 0.2, dull), smoothstep(${(1.5 * RISE).toFixed(2)}, ${(2.4 * RISE).toFixed(2)}, reach.x - reach.y));
    float layer = noise(vec2(along * 1.1 + 7.0, at.y * 9.0));
    vec3 soil = mix(EARTH, cover.rgb * 0.8, 0.3), stone = mix(STONE, cover.rgb * 0.95, 0.4);
    seen = mix(soil, stone, rocky) * (0.84 + 0.2 * layer) * block;
    float blocks = abs(fract(at.y / ${RISE.toFixed(2)} + 0.5) - 0.5) * ${RISE.toFixed(2)};
    seen *= 1.0 - 0.16 * near * (1.0 - smoothstep(0.012, 0.03, blocks)) * step(0.05, reach.x - at.y);
    // Stones sit in the earth, each lit from above.
    vec2 q = vec2(along * 3.1, at.y * 4.6), cell = floor(q), in_ = fract(q) - 0.5 + 0.3 * (vec2(hash(cell + 9.0), hash(cell + 21.0)) - 0.5);
    float pebble = step(0.72, hash(cell + 5.0)) * (1.0 - smoothstep(0.2, 0.27, length(in_ * vec2(1.0, 1.25))));
    seen = mix(seen, STONE * (0.95 + 0.5 * in_.y), 0.8 * pebble * near * (1.0 - rocky));
    float turf = 0.05 + 0.07 * noise(vec2(along * 5.0, 1.0)) + 0.025 * noise(vec2(along * 17.0, 4.0));
    float hangs = 1.0 - smoothstep(turf, turf + 0.015, reach.x - at.y);
    seen *= 1.0 - 0.3 * near * (1.0 - smoothstep(turf, turf + 0.07, reach.x - at.y));
    seen = mix(seen, mix(cover.rgb * 0.92, WHITE, cover.a), hangs);
    open = 1.0 + 0.5 * smoothstep(0.0, 0.45, at.y - reach.y) + 0.5 * (1.0 - near);
  }
  // Whose land it is: the more of it they have the more of their colour, and a line where it is theirs. Where
  // two are after it their colours lie side by side in stripes, the wider the more somebody has.
  vec4 held = texture(claims, here / size), rival = texture(rivals, here / size);
  float line = 1.0 - smoothstep(0.03, 0.06, abs(held.a - ${HELD}));
  vec3 theirs = held.rgb / max(held.a, 0.01);
  float share = rival.a / max(held.a + rival.a, 0.01);
  float stripe = step(fract((at.x + at.z) * 0.7), share) * smoothstep(0.04, 0.1, rival.a) * smoothstep(0.35, 0.6, claiming); // seen from afar
  theirs = mix(theirs, rival.rgb / max(rival.a, 0.01), stripe);
  // Only a wash of it: the roofs have the same colour and should stand out, and fields should show.
  float much = 0.32 * smoothstep(0.04, 0.8, held.a) + 0.25 * smoothstep(0.04, 0.1, rival.a);
  seen = mix(seen, theirs, max(claiming * much, (0.25 + 0.35 * claiming) * line) * (side == 0 ? 1.0 - 0.65 * trodden : 0.6));
  if (ailing > 0.0) {
    // Fouled ground in violet with stripes, the smell of the dead in yellow; all else steps back.
    vec2 ill = texture(plague, here / size).rg;
    seen = mix(seen, vec3(dot(seen, vec3(0.3, 0.55, 0.15))), 0.55);
    float bars = smoothstep(0.35, 0.5, abs(fract((at.x - at.z) * 1.5) - 0.5) * 2.0);
    seen = mix(seen, mix(vec3(0.62, 0.16, 0.66), vec3(0.4, 0.06, 0.46), bars), 0.85 * smoothstep(0.03, 0.4, ill.r));
    seen = mix(seen, vec3(0.93, 0.86, 0.12), 0.75 * smoothstep(0.02, 0.5, ill.g));
  }
  if (gridding > 0.0 && side == 0) seen = gridded(seen, here);
  // Where water was poured it is dark until that dries.
  seen *= 1.0 - 0.45 * smoothstep(0.15, 0.55, texture(state, here / size).a + 0.3 * (grain - 0.5));
  seen = shine(seen, at, up, open);
  float edge = abs(distance(at.xz, ring.xy) - ring.z) - ring.w;
  colour = vec4(mix(seen, vec3(1), side == 0 ? 1.0 - smoothstep(0.0, ring.w * 0.5, edge) : 0.0), 1);
}`;

export class Terrain {
  constructor(gl) {
    this.lit = new Program(gl, VERTEX, FRAGMENT);
    this.shade = new Program(gl, VERTEX, "void main() {}");
    this.patches = new Patches(gl, [3, 4, 2], (net, t, x, y) => this.block(net, t, x, y));
  }

  /** Lays the blocks of an island. */
  begin(land) {
    this.land = land;
    this.patches.begin(land);
  }

  /** The top of a tile, and its sides. */
  block({ corners }, t, x, y) {
    const { width: w, height: h, tops, kind, offshore, waters } = this.land;
    if (offshore[t] > UNDER) return;
    const top = tops[t];
    const beside = ([i, j]) => (x + i < 0 || y + j < 0 || x + i >= w || y + j >= h ? -1 : t + j * w + i);
    let around = 0;
    AROUND.forEach((step, k) => {
      const n = beside(step);
      if (n < 0) return;
      if (tops[n] < top - 1e-3) around |= 1 << k;
      if (tops[n] > top + 1e-3) around |= 256 << k;
    });
    const quad = (look, places, high, low) => {
      for (const [u, v, up] of places) corners.push(x + u, up, y + v, look, around, x, y, high, low);
    };
    const flat = (u0, v0, u1, v1, up) => quad(0, [[u0, v0, up], [u0, v1, up], [u1, v1, up], [u1, v0, up]], up, up);
    const wall = (k, from, to, high, low) => quad(k + 1, [[...from, high], [...from, low], [...to, low], [...to, high]], high, low);
    flat(0, 0, 1, 1, top);
    for (let k = 0; k < 4; k++) {
      const n = beside(AROUND[k]);
      const low = n < 0 ? top - 1 : tops[n];
      if (low < top - 1e-3) wall(k, ...ENDS[k], top, low);
      // Where dry ground beside water lies lower than that, a bank holds it.
      if (kind[t] !== FRESH || n < 0 || kind[n] === FRESH || kind[n] === SEA || tops[n] >= waters[t]) continue;
      const high = waters[t] + BANK;
      const inner = ENDS[k].map(([u, v]) => [u - AROUND[k][0] * RIM, v - AROUND[k][1] * RIM]);
      wall(k, ...ENDS[k], high, top);
      wall((k + 2) % 4, inner[1], inner[0], high, top);
      const all = [...ENDS[k], ...inner];
      const [us, vs] = [0, 1].map((c) => all.map((p) => p[c]));
      flat(Math.min(...us), Math.min(...vs), Math.max(...us), Math.max(...vs), high);
    }
  }

  /** Call after the ground has changed on these tiles. */
  renew(tiles) {
    this.patches.renew(this.land, tiles);
  }

  /** `sees` says whether a round piece of land is in sight. */
  draw(scene, sees) {
    (scene.shading ? this.shade : this.lit).use(scene);
    this.patches.draw(sees);
  }
}

/** Where the side of a tile that looks along x, y, -x and -y begins and ends, as seen from before it from left to right. */
const ENDS = [
  [[1, 1], [1, 0]],
  [[0, 1], [1, 1]],
  [[0, 0], [0, 1]],
  [[1, 0], [0, 0]],
];
