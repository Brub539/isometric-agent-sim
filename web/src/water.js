// The sea, and rivers and ponds as full as they are. Water lies flat on every tile, and where the next one lies
// lower it falls. The surface sinks into its bed as a pool dries up.

import { DROP } from "./ground.js";
import { BANK, SEA_LEVEL } from "./land.js";
import { LIT } from "./light.js";
import { FRESH, SEA } from "./names.js";
import { Patches, Program } from "./gl.js";

const BEYOND = 260; // tiles that the sea goes on past the map
const DEEP = 3; // tiles that open water counts as deep
const SIDES = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const CORNERS = [[0, 0], [0, 1], [1, 1], [1, 0]];

const VERTEX = `
layout(location = 0) in vec4 place; // x, y, height, and the kind of water: 0 the sea, 1 fresh, 2 one that falls
layout(location = 1) in vec3 flows; // which way, and how deep it is
layout(location = 2) in vec3 cell; // the tile that it belongs to, and on which of its sides there is land
uniform mat4 view;
uniform vec2 size;
uniform sampler2D state;
out vec3 at;
out vec3 flow;
flat out vec3 lies;
out float ice;
flat out int kind;
void main() {
  vec4 here = place.w > 0.0 ? texelFetch(state, ivec2(cell.xy), 0) : vec4(0);
  at = vec3(place.x, place.z - here.g * ${DROP}, place.y);
  flow = flows;
  lies = cell;
  ice = here.b;
  kind = int(place.w);
  gl_Position = view * vec4(at, 1);
}`;

const FRAGMENT = `
in vec3 at;
in vec3 flow;
flat in vec3 lies;
in float ice;
flat in int kind;
out vec4 colour;
${LIT}
uniform vec2 wind;
const vec3 SHALLOW = vec3(0.42, 0.79, 0.77), DEEP = vec3(0.09, 0.42, 0.57);
const vec3 RIVER = vec3(0.36, 0.71, 0.82), FROZEN = vec3(0.87, 0.93, 0.955), FOAM = vec3(0.95, 0.98, 0.98);
float is(int bit) { return float((int(lies.z) >> bit) & 1); }
void main() {
  float fresh = kind > 0 ? 1.0 : 0.0, speed = length(flow.xy);
  float calm = (1.0 - ice) * (1.0 - smoothstep(0.6, 1.2, distance(at, eye) / far));
  if (kind == 2) {
    float along = at.x + at.z;
    float streaks = noise(vec2(along * 9.0, at.y * 3.0 + time * 3.2)) * 0.6 + noise(vec2(along * 21.0, at.y * 5.0 + time * 4.5)) * 0.4;
    vec3 falls = mix(RIVER, FOAM, 0.25 + 0.6 * streaks);
    colour = vec4(shine(mix(falls, FROZEN, ice), at, normalize(vec3(0.3, 1, 0.3)), 1.0), 0.93);
    return;
  }
  vec3 salt = mix(SHALLOW, DEEP, smoothstep(0.05, 1.05, flow.z));
  vec3 seen = mix(salt, RIVER, fresh);
  vec2 way = speed > 0.01 ? flow.xy / speed : vec2(0.8, 0.6);
  vec2 along = vec2(dot(at.xz, way), dot(at.xz, vec2(-way.y, way.x)));
  float hurry = mix(0.35, 1.3, min(1.0, speed));
  float waves;
  if (speed > 0.01) waves = noise(vec2(along.x * mix(1.5, 1.1, fresh) - time * hurry, along.y * mix(2.0, 5.0, fresh)));
  else {
    // The sea runs before the wind: two sets of waves, as much of each as it blows that way.
    vec2 much = abs(wind) + 0.02;
    waves = much.x * noise(vec2(at.x * 1.5 - sign(wind.x) * time * 0.9, at.z * 0.8)) + much.y * noise(vec2(at.z * 1.5 - sign(wind.y) * time * 0.9, at.x * 0.8 + 40.0));
    waves = mix(0.5, waves / (much.x + much.y), 0.55 + 0.45 * min(1.5, length(wind)));
  }
  waves += 0.5 * noise(at.xz * 4.0 + time * 0.3) - 0.75;
  seen += waves * mix(0.05, 0.1, fresh * min(1.0, speed)) * calm;
  // Light plays on the bed where it is shallow, and glitters on top.
  float per = fwidth(at.x) + fwidth(at.z), fine = calm * (1.0 - smoothstep(0.03, 0.12, per));
  vec2 drift = way * time * mix(0.12, 0.5, fresh * min(1.0, speed));
  float net = abs(noise(at.xz * 2.6 - drift + 0.25 * time) - noise(at.xz * 2.9 - drift * 1.3 - 0.2 * time + 11.0));
  seen += vec3(0.1, 0.13, 0.1) * (1.0 - smoothstep(0.0, 0.07, net)) * fine * (1.0 - 0.75 * smoothstep(0.3, 1.2, flow.z));
  float glints = smoothstep(0.8, 0.95, noise(at.xz * vec2(13.0, 21.0) + vec2(time * 0.9, -time * 0.6)) * noise(at.xz * 2.3 - time * 0.35) * 1.5);
  // Waves come in to the beach one after the other, and run out.
  float shallow = 1.0 - smoothstep(0.06, 0.5, flow.z), swell = fract(flow.z * 3.4 + time * 0.16 + 0.35 * noise(at.xz * 0.8));
  float surf = (1.0 - fresh) * shallow * smoothstep(0.84, 0.97, swell) * (1.0 - smoothstep(0.97, 1.0, swell)) * (0.35 + 0.65 * noise(at.xz * 3.0 + time * 0.2));
  seen = mix(seen, FOAM, 0.75 * surf * calm);
  seen = mix(seen, FROZEN, ice);
  vec3 up = normalize(vec3(waves * 0.06 * calm, 1, waves * 0.04 * calm));
  // Foam along whatever stands in it.
  vec2 u = clamp(at.xz - lies.xy, 0.0, 1.0);
  vec4 off = vec4(1.0 - u.x, 1.0 - u.y, u.x, u.y);
  vec4 shores = vec4(is(0), is(1), is(2), is(3)) * (1.0 - smoothstep(0.03, 0.075 + 0.05 * waves, off));
  float foam = max(max(shores.x, shores.y), max(shores.z, shores.w)) * (1.0 - ice) * mix(0.6, 0.3, fresh);
  seen = shine(mix(seen, FOAM, foam), at, up, 1.0) + sunLight * 0.55 * glints * fine;
  colour = vec4(seen, mix(smoothstep(-0.02, 0.5, flow.z) * 0.5 + 0.5, 0.96, ice));
}`;

export class Water {
  constructor(gl) {
    this.gl = gl;
    this.program = new Program(gl, VERTEX, FRAGMENT);
    this.patches = new Patches(gl, [4, 3, 3], (net, t, x, y) => this.lay(net, t, x, y));
  }

  begin(land) {
    this.land = land;
    const { width: w, height: h } = land;
    const long = w + 2 * BEYOND;
    const strips = [[-BEYOND, -BEYOND, long, BEYOND], [-BEYOND, h, long, BEYOND], [-BEYOND, 0, BEYOND, h], [w, 0, BEYOND, h]];
    this.patches.begin(land, ({ corners }) => {
      for (const [x, y, wide, high] of strips) for (const [i, j] of CORNERS) corners.push(x + i * wide, y + j * high, SEA_LEVEL, 0, 0, 0, DEEP, x, y, 0);
    });
  }

  /** Lays the waters anew around tiles where the ground or the water has changed. */
  renew(tiles) {
    this.patches.renew(this.land, tiles);
  }

  /** The water on a tile, and where it falls to a lower one. */
  lay({ corners }, t, x, y) {
    const { width: w, height: h, kind, waters, tops } = this.land;
    if (kind[t] !== SEA && kind[t] !== FRESH) return;
    const fresh = kind[t] === FRESH ? 1 : 0;
    const beside = (i, j) => (x + i < 0 || y + j < 0 || x + i >= w || y + j >= h ? -1 : t + j * w + i);
    const wet = (n) => n >= 0 && (kind[n] === SEA || kind[n] === FRESH);
    let shores = 0;
    SIDES.forEach(([i, j], k) => {
      const n = beside(i, j);
      if (n >= 0 && (!wet(n) || waters[n] > waters[t] + BANK)) shores |= 1 << k;
    });
    for (const [i, j] of CORNERS) {
      // What the waters that meet at a corner have in common, so that colours and waves go on from tile to tile.
      let [n, flowx, flowy, deep] = [0, 0, 0, 0];
      for (const [a, b] of CORNERS) {
        const m = beside(i - a, j - b);
        if (m >= 0 && kind[m] !== kind[t]) {
          if (!fresh && !wet(m)) n++; // the sea grows shallow towards the land
          continue;
        }
        n++;
        if (m < 0) deep += DEEP;
        else [flowx, flowy, deep] = [flowx + this.land.flowx[m], flowy + this.land.flowy[m], deep + waters[m] - tops[m]];
      }
      corners.push(x + i, y + j, waters[t], fresh, flowx / n, flowy / n, deep / n, x, y, shores);
    }
    if (!fresh) return;
    SIDES.forEach(([i, j], k) => {
      const n = beside(i, j);
      if (!wet(n) || waters[n] > waters[t] - 1e-3) return;
      const ends = [[(1 + i - j) / 2, (1 + j + i) / 2], [(1 + i + j) / 2, (1 + j - i) / 2]];
      const [a, b] = ends.map(([u, v]) => [x + u + 0.012 * i, y + v + 0.012 * j]);
      const [mine, theirs] = [[x, y], kind[n] === FRESH ? [x + i, y + j] : [x, y]];
      for (const [[u, v], high, own] of [[a, waters[t], mine], [a, waters[n], theirs], [b, waters[n], theirs], [b, waters[t], mine]]) corners.push(u, v, high, 2, 0, 0, 1, ...own, 0);
    });
  }

  /** `sees` says whether a round piece of land is in sight. */
  draw(scene, sees) {
    const { gl } = this;
    this.program.use(scene);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
    this.patches.draw(sees);
    gl.disable(gl.BLEND);
  }
}
