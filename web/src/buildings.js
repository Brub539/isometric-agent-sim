// What a village has besides homes, walls and fields: a granary, a charcoal pit, a smithy and a watchtower, which people
// build, and a meeting fire, a workshop and so on, which nobody builds yet. They are made here to the squares that they take, so that one sees what a size means. Each is modelled
// around its middle, with x across and z towards whoever stands before its door.

import { platform } from "./cores.js";
import { Model, Rows } from "./gl.js";
import { FRESH } from "./names.js";
import { STANDING, Solid, around, programs } from "./solids.js";

const EDGE = 0.05; // tiles that stay free along the border of its squares
const [WOOD, PALE, DARK, BLACK] = ["#a97c4f", "#c49a68", "#6f5038", "#3a302a"];
const [STRAW, OLD, EARTH, TURF, HIDE] = ["#e6d3a3", "#d3bd87", "#8a6a48", "#7f9a55", "#d9c4a4"];
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const CLOTHS = ["#c8553d", "#e0a63c", "#4f86a6", "#7d9d4e", "#a8648c"];
const [EMBER, FLAME] = ["#ff8a2a", "#ffc45a"];
const NEARBY = 90; // tiles from the eye within which they are drawn
const WIDE = 12; // numbers for each of them
// Parts that show what goes on in a building: embers, a drum and a horn that hang there, sacks and blades one by one,
// and in a charcoal pit the earth over it, the wood in it and the charcoal.
const [EMBERS, DRUM, HORN, GOODS, COVER, STACK, COAL] = [50, 51, 52, 60, 70, 71, 72];
const SACKS = 6;
const SHOWING = STANDING.replace("uniform float sway", "layout(location = 6) in vec4 state; // how high it stands, whether it burns, how full it is, and what else is there\nuniform float sway").replace(
  /\}$/,
  `  bool shows = part == ${DRUM}.0 || part == ${COAL}.0 ? state.w > 0.05 : part == ${HORN}.0 ? state.z > 0.0 : part == ${COVER}.0 ? state.y > 0.0 : part == ${STACK}.0 ? state.z > 0.1 && state.y <= 0.0 : part >= ${GOODS}.0 && part < ${COVER}.0 ? state.z * ${SACKS}.0 > part - ${GOODS}.0 + 0.3 : true;
  if (!shows) gl_Position = vec4(2, 2, 2, 1); // out of the picture
  if (part == ${EMBERS}.0) tone = state.y > 0.0 ? tone * (1.7 + 0.25 * sin(time * 3.0 + spot.x)) : vec3(0.16, 0.14, 0.13);
  fade = (p.y - state.x) * 30.0; // what isn't built yet, or has fallen
}`,
);

/** A flat face that is seen from the side of `out`. From behind it is dark. */
function facing(solid, corners, colour, out) {
  const [a, b, c] = corners;
  const [u, v] = [b, c].map((p) => p.map((n, k) => n - a[k]));
  const normal = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
  return solid.face(normal.reduce((sum, n, k) => sum + n * out[k], 0) < 0 ? corners.toReversed() : corners, colour);
}
const [UP, DOWN] = [[0, 1, 0], [0, -1, 0]];

/** Walls around a piece of ground, of logs lying on each other or of stones, with a gap in front for a door or all open. */
function walls(solid, [x0, x1, z0, z1], tall, { stone = false, door = 0.2, open = false } = {}) {
  const layer = stone ? 0.14 : 0.125;
  for (let k = 0; (k + 0.5) * layer < tall; k++) {
    const y = k * layer;
    const colour = stone ? ROCKS[k % 4] : k % 2 ? WOOD : "#9a7350";
    const lay = (a, b) => {
      if (!stone) return solid.rod([a[0], y + layer / 2, a[1]], [b[0], y + layer / 2, b[1]], [layer * 0.55, layer * 0.55], colour, { sides: 6 });
      const [lx, hx, lz, hz] = [Math.min(a[0], b[0]) - 0.07, Math.max(a[0], b[0]) + 0.07, Math.min(a[1], b[1]) - 0.07, Math.max(a[1], b[1]) + 0.07];
      const long = Math.max(hx - lx, hz - lz);
      const n = Math.max(1, Math.round(long / 0.34));
      for (let m = 0; m < n; m++) {
        const cut = (v) => Math.min(1, Math.max(0, (v + (k % 2 ? 0.3 : 0)) / n));
        const [from, to] = [m ? cut(m) : 0, m === n - 1 ? 1 : cut(m + 1)];
        const box = hx - lx > hz - lz ? [[lx + (hx - lx) * from, y, lz], [lx + (hx - lx) * to - 0.01, y + layer - 0.01, hz]] : [[lx, y, lz + (hz - lz) * from], [hx, y + layer - 0.01, lz + (hz - lz) * to - 0.01]];
        solid.box(...box, ROCKS[(k * 2 + m * 3) % 4]);
      }
    };
    lay([x0, z0], [x1, z0]);
    lay([x0, z0], [x0, z1]);
    lay([x1, z0], [x1, z1]);
    if (open) continue;
    const middle = (x0 + x1) / 2;
    if (y > 0.62) lay([x0, z1], [x1, z1]);
    else for (const [a, b] of [[x0, middle - door], [middle + door, x1]]) lay([a, z1], [b, z1]);
  }
}

/** A roof with its ridge across or deep, whichever is longer, over a piece of ground. */
function gabled(solid, [x0, x1, z0, z1], low, rise, { over = 0.08, colours = [STRAW, OLD], ends = WOOD } = {}) {
  const across = x1 - x0 > z1 - z0;
  const [a0, a1, b0, b1] = across ? [x0, x1, z0, z1] : [z0, z1, x0, x1];
  const at = (a, y, b) => (across ? [a, y, b] : [b, y, a]);
  const [middle, drop] = [(b0 + b1) / 2, (rise * over) / ((b1 - b0) / 2)];
  const n = Math.max(2, Math.round((a1 - a0) / 0.35));
  for (const side of [-1, 1])
    for (let k = 0; k < n; k++) {
      const [p, q] = [k, k + 1].map((m) => a0 - over + ((a1 - a0 + 2 * over) * m) / n);
      const eave = side < 0 ? b0 - over : b1 + over;
      const thick = 0.07;
      facing(solid, [at(p, low - drop, eave), at(q, low - drop, eave), at(q, low + rise, middle), at(p, low + rise, middle)], OLD, DOWN);
      facing(solid, [at(p, low - drop + thick, eave), at(q, low - drop + thick, eave), at(q, low + rise + thick, middle), at(p, low + rise + thick, middle)], colours[k % 2], UP);
      facing(solid, [at(p, low - drop, eave), at(q, low - drop, eave), at(q, low - drop + thick, eave), at(p, low - drop + thick, eave)], OLD, at(0, 0, side));
    }
  // The ends of the thatch.
  for (const end of [-1, 1])
    for (const side of [-1, 1]) {
      const [a, eave] = [end < 0 ? a0 - over : a1 + over, side < 0 ? b0 - over : b1 + over];
      facing(solid, [at(a, low - drop, eave), at(a, low + rise, middle), at(a, low + rise + 0.07, middle), at(a, low - drop + 0.07, eave)], OLD, at(end, 0, 0));
    }
  if (ends) for (const [a, way] of [[a0, -1], [a1, 1]]) facing(solid, [at(a, low, b0), at(a, low, b1), at(a, low + rise, middle)], ends, at(way, 0, 0));
  solid.rod(at(a0 - over, low + rise + 0.07, middle), at(a1 + over, low + rise + 0.07, middle), [0.045, 0.045], DARK, { sides: 5 });
}

/** Posts at the corners of a piece of ground, and between them where that is far. */
function posts(solid, [x0, x1, z0, z1], tall, thick = 0.05) {
  const between = (a, b) => Array.from({ length: Math.max(1, Math.round((b - a) / 1.1)) + 1 }, (_, k, all) => a + (b - a) * (k / Math.max(1, Math.round((b - a) / 1.1))));
  const spots = [...between(x0, x1).flatMap((x) => [[x, z0], [x, z1]]), ...between(z0, z1).slice(1, -1).flatMap((z) => [[x0, z], [x1, z]])];
  for (const [x, z] of spots) solid.rod([x, 0, z], [x, tall, z], [thick, thick * 0.9], DARK, { sides: 6 });
}

/** Trodden ground, a hair above the grass. */
const trodden = (solid, [x0, x1, z0, z1], colour = "#b39a72") => solid.box([x0, -0.06, z0], [x1, 0.012, z1], colour);

function rails(solid, points, tall = 0.36) {
  for (let k = 0; k < points.length; k++) {
    const [x, z] = points[k];
    solid.rod([x, 0, z], [x, tall, z], [0.04, 0.035], DARK, { sides: 5 });
    if (k === points.length - 1) continue;
    const [u, v] = points[k + 1];
    for (const y of [0.4, 0.8]) solid.rod([x, tall * y, z], [u, tall * y, v], [0.024, 0.024], PALE, { sides: 5 });
  }
}

const sack = (solid, x, y, z, colour = HIDE) => solid.ball([x, y + 0.09, z], [0.09, 0.11, 0.08], colour, { sides: 7, rows: 4 });
const heap = (solid, x, z, n = 3) => {
  for (let k = 0; k < n; k++) for (let m = 0; m < n - k; m++) solid.rod([x + 0.11 * (m + k / 2), 0.05 + 0.095 * k, z - 0.2], [x + 0.11 * (m + k / 2), 0.05 + 0.095 * k, z + 0.2], [0.052, 0.052], k % 2 ? WOOD : PALE, { sides: 6 });
};

/** Each building by its number in the engine's table: `w` and `d` are half its width and depth. */
const BUILT = {
  6: function meetingFire(solid, w, d) {
    const r = Math.min(w, d);
    solid.rod([0, -0.08, 0], [0, 0.012, 0], [r, r * 0.98], "#b39a72", { sides: 20 });
    for (const [x, z] of around(9, Math.min(0.4, r * 0.7))) solid.ball([x, 0.05, z], [0.1, 0.09, 0.1], ROCKS[Math.round(9 * (x + 1)) % 4], { sides: 6, rows: 4 });
    for (const [x, z] of around(5, 0.2)) solid.rod([x, 0.03, z], [-x * 0.2, 0.3, -z * 0.2], [0.045, 0.03], BLACK, { sides: 5 });
    if (r < 0.9) return;
    for (let k = 0; k < 6; k++) {
      const [a, b] = [-0.2, 0.2].map((o) => (k * Math.PI) / 3 + Math.PI / 6 + o);
      const out = r * 0.76;
      solid.rod([out * Math.sin(a), 0.1, out * Math.cos(a)], [out * Math.sin(b), 0.1, out * Math.cos(b)], [0.085, 0.085], k % 2 ? WOOD : "#9a7350", { sides: 7 });
    }
    for (const [x, z] of [[-w, -d], [w, -d], [-w, d], [w, d]].map(([x, z]) => [x * 0.9, z * 0.9])) {
      solid.rod([x, 0, z], [x, 1.05, z], [0.07, 0.06], DARK, { sides: 7 });
      solid.ball([x, 1.12, z], [0.1, 0.1, 0.1], CLOTHS[1], { sides: 7, rows: 5 });
    }
  },
  7: function granary(solid, w, d) {
    const box = [-w * 0.84, w * 0.84, -d * 0.84, d * 0.72];
    for (const x of [box[0] + 0.1, 0, box[1] - 0.1]) for (const z of [box[2] + 0.1, box[3] - 0.1]) solid.rod([x, 0, z], [x, 0.34, z], [0.09, 0.075], ROCKS[1], { sides: 7 }).rod([x, 0.34, z], [x, 0.39, z], [0.15, 0.15], ROCKS[2], { sides: 8 });
    solid.box([box[0] - 0.06, 0.39, box[2] - 0.06], [box[1] + 0.06, 0.46, box[3] + 0.06], DARK);
    const n = Math.max(4, Math.round((box[1] - box[0]) / 0.2));
    const tall = 0.46 + 0.62;
    solid.box([box[0], 0.46, box[2]], [box[1], tall, box[3]], PALE);
    for (let k = 0; k <= n; k++) {
      const x = box[0] + ((box[1] - box[0]) * k) / n;
      for (const z of [box[2], box[3]]) solid.box([x - 0.02, 0.46, z - 0.025], [x + 0.02, tall, z + 0.025], WOOD);
    }
    solid.box([-0.16, 0.5, box[3]], [0.16, 0.96, box[3] + 0.04], DARK);
    for (const x of [-0.11, 0.11]) solid.rod([x, 0, box[3] + 0.26], [x, 0.52, box[3] + 0.04], [0.025, 0.025], WOOD, { sides: 5 });
    for (const k of [0.25, 0.5, 0.75]) solid.rod([-0.11, 0.52 * k, box[3] + 0.26 - 0.22 * k], [0.11, 0.52 * k, box[3] + 0.26 - 0.22 * k], [0.02, 0.02], PALE, { sides: 5 });
    gabled(solid, box, tall, 0.34 + 0.36 * Math.min(w, d), { over: 0.14, ends: PALE });
    [0.3, 0.5, 0.7, -0.32, -0.52, -0.72].forEach((x, k) => Math.abs(x) < w - 0.08 && sack(solid.part(GOODS + k), x, 0, d - 0.12 - 0.05 * (k % 2)));
  },
  8: function workshop(solid, w, d) {
    const box = [-w + 0.1, w - 0.1, -d + 0.1, d - 0.18];
    trodden(solid, [-w, w, -d, d]);
    walls(solid, [box[0], box[1], box[2], box[2] + (box[3] - box[2]) * 0.55], 0.72, { open: true });
    posts(solid, box, 0.76);
    gabled(solid, box, 0.76, 0.3 + 0.24 * Math.min(w, d), { colours: ["#c9b07a", "#b99f68"] });
    const bench = d * 0.15;
    solid.box([-w * 0.55, 0.27, bench - 0.13], [w * 0.05, 0.33, bench + 0.13], PALE);
    for (const x of [-w * 0.5, 0]) for (const z of [-0.09, 0.09]) solid.rod([x, 0, bench + z], [x, 0.27, bench + z], [0.03, 0.03], DARK, { sides: 5 });
    solid.box([-w * 0.3, 0.33, bench - 0.04], [-w * 0.02, 0.38, bench + 0.02], ROCKS[3]);
    // A hide stretched to dry, which is what a tannery needs.
    const x = w * 0.62;
    for (const [a, b] of [[[x - 0.22, 0, d - 0.1], [x - 0.22, 0.62, d - 0.1]], [[x + 0.22, 0, d - 0.1], [x + 0.22, 0.62, d - 0.1]], [[x - 0.26, 0.6, d - 0.1], [x + 0.26, 0.6, d - 0.1]], [[x - 0.26, 0.12, d - 0.1], [x + 0.26, 0.12, d - 0.1]]]) solid.rod(a, b, [0.025, 0.025], DARK, { sides: 5 });
    solid.box([x - 0.17, 0.17, d - 0.11], [x + 0.17, 0.55, d - 0.09], HIDE);
    heap(solid, -w + 0.14, d - 0.28);
  },
  9: function charcoalPit(solid, w, d) {
    const r = Math.min(w, d);
    solid.rod([0, -0.08, 0], [0, 0.012, 0], [r, r * 0.98], "#4c4239", { sides: 16 });
    for (const [k, [x, z]] of around(12, r * 0.86).entries()) solid.ball([x, 0.02, z], [0.13, 0.08, 0.13], k % 2 ? EARTH : "#7a5c3e", { sides: 6, rows: 4 });
    // What is in it: wood on end, earth over it while it smolders, and then charcoal.
    solid.part(STACK);
    for (const [k, [x, z]] of around(9, r * 0.5).entries()) solid.rod([x, 0.02, z], [x * 0.25, 0.5, z * 0.25], [0.05, 0.04], k % 2 ? WOOD : PALE, { sides: 5 });
    solid.part(COVER).ball([0, 0, 0], [r * 0.74, 0.52, r * 0.74], "#5f4c3b", { sides: 12, rows: 6, to: 0.5 });
    solid.part(COAL);
    for (const [k, [x, z]] of [...around(7, r * 0.34), ...around(4, r * 0.15), [0, 0]].entries()) solid.ball([x + r * 0.2, 0.06 + 0.07 * (k > 6) + 0.06 * (k > 10), z + r * 0.25], [0.09, 0.07, 0.08], k % 2 ? "#25211f" : "#322d2a", { sides: 5, rows: 3 });
    solid.part(COVER).ball([0, 0.49, 0], [0.1, 0.05, 0.1], EMBER, { sides: 8, rows: 4 });
    for (const [x, z] of around(5, r * 0.5, 0.3)) solid.ball([x, 0.37, z], [0.045, 0.04, 0.045], EMBER, { sides: 6, rows: 3 });
    solid.part(0);
  },
  10: function smithy(solid, w, d) {
    const box = [-w + 0.13, w - 0.13, -d + 0.13, d - 0.3];
    trodden(solid, [-w, w, -d, d], "#8d8073");
    walls(solid, [box[0], box[1], box[2], box[2] + (box[3] - box[2]) * 0.7], 0.8, { stone: true, open: true });
    posts(solid, box, 0.82, 0.06);
    gabled(solid, box, 0.82, 0.26 + 0.2 * Math.min(w, d), { colours: ["#8f8579", "#80766b"], ends: ROCKS[1] });
    const [x, z] = [-w * 0.42, -d * 0.35];
    for (let k = 0; k < 13; k++) solid.box([x - 0.2 + 0.004 * k, k * 0.14, z - 0.2 + 0.004 * k], [x + 0.2 - 0.004 * k, k * 0.14 + 0.13, z + 0.2 - 0.004 * k], ROCKS[(k * 3) % 4]);
    solid.box([x - 0.24, 0, z + 0.2], [x + 0.24, 0.3, z + 0.48], ROCKS[0]);
    solid.part(EMBERS).box([x - 0.17, 0.3, z + 0.23], [x + 0.17, 0.34, z + 0.44], EMBER).ball([x, 0.35, z + 0.33], [0.09, 0.06, 0.07], FLAME, { sides: 6, rows: 3 }).part(0);
    // A heap of charcoal, and the blades that wait on the rack.
    solid.part(COAL);
    for (const [k, [u, v]] of around(6, 0.12).entries()) solid.ball([-w * 0.72 + u, 0.05 + 0.03 * (k % 2), d * 0.62 + v], [0.08, 0.07, 0.08], k % 2 ? "#25211f" : "#322d2a", { sides: 5, rows: 3 });
    const rack = box[3] + 0.02;
    solid.part(0).rod([w * 0.1, 0.5, rack], [w * 0.95 - 0.1, 0.5, rack], [0.025, 0.025], DARK, { sides: 5 });
    for (let k = 0; k < SACKS; k++) solid.part(GOODS + k).box([w * 0.18 + 0.1 * k, 0.26, rack - 0.01], [w * 0.18 + 0.1 * k + 0.05, 0.5, rack + 0.02], "#c9d3dc");
    solid.part(0);
    solid.rod([w * 0.3, 0, d * 0.25], [w * 0.3, 0.2, d * 0.25], [0.12, 0.11], DARK, { sides: 8 }).box([w * 0.3 - 0.15, 0.2, d * 0.25 - 0.05], [w * 0.3 + 0.12, 0.3, d * 0.25 + 0.05], "#4a4f55");
    solid.rod([w * 0.72, 0, d * 0.5], [w * 0.72, 0.26, d * 0.5], [0.13, 0.14], WOOD, { sides: 9 });
  },
  11: function watchtower(solid, w, d) {
    const [foot, top, tall] = [Math.min(w, d) * 0.86, Math.min(w, d) * 0.62, platform({ wide: 2 * (w + EDGE), deep: 2 * (d + EDGE) })];
    const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
    corners.forEach(([x, z], k) => {
      const [u, v] = corners[(k + 1) % 4];
      solid.rod([x * foot, 0, z * foot], [x * top, tall, z * top], [0.075, 0.06], DARK, { sides: 6 });
      for (const [a, b] of [[0.08, 0.42], [0.5, 0.88]]) {
        const at = (s, [p, q]) => { const r = foot + (top - foot) * s; return [p * r, tall * s, q * r]; };
        solid.rod(at(a, [x, z]), at(b, [u, v]), [0.032, 0.032], WOOD, { sides: 5 }).rod(at(b, [x, z]), at(a, [u, v]), [0.032, 0.032], WOOD, { sides: 5 });
      }
      solid.rod([x * top * 1.1, tall, z * top * 1.1], [x * top * 1.1, tall + 0.85, z * top * 1.1], [0.045, 0.04], DARK, { sides: 5 });
      for (const y of [0.16, 0.32]) solid.rod([x * top * 1.1, tall + y, z * top * 1.1], [u * top * 1.1, tall + y, v * top * 1.1], [0.028, 0.028], PALE, { sides: 5 });
    });
    solid.box([-top * 1.2, tall - 0.07, -top * 1.2], [top * 1.2, tall, top * 1.2], PALE);
    // What one can warn with: a hollow log on its ropes, and a horn on a hook.
    const hangs = tall + 0.62;
    solid.part(DRUM).rod([-0.3, tall + 0.4, -top], [0.3, tall + 0.4, -top], [0.12, 0.12], WOOD, { sides: 9 }).box([-0.2, tall + 0.4, -top + 0.1], [0.2, tall + 0.43, -top + 0.125], BLACK);
    for (const x of [-0.22, 0.22]) solid.rod([x, tall + 0.4, -top], [x, tall + 0.83, -top], [0.012, 0.012], STRAW, { sides: 4 });
    solid.part(HORN).rod([top * 1.1, hangs, 0.02], [top * 1.1, hangs - 0.16, 0.1], [0.02, 0.035], "#efe6d2", { sides: 6 }).rod([top * 1.1, hangs - 0.16, 0.1], [top * 1.1, hangs - 0.2, 0.26], [0.035, 0.07], "#d9c7a0", { sides: 6 }).part(0);
    const eaves = top * 1.28;
    const peak = [0, tall + 1.35, 0];
    corners.forEach(([x, z], k) => {
      const [u, v] = corners[(k + 1) % 4];
      const three = [[x * eaves, tall + 0.82, z * eaves], [u * eaves, tall + 0.82, v * eaves], peak];
      facing(solid, three, k % 2 ? STRAW : OLD, UP);
    });
    for (const x of [-0.12, 0.12]) solid.rod([x, 0, foot + 0.02], [x, tall, top + 0.02], [0.028, 0.028], WOOD, { sides: 5 });
    for (let k = 1; k < 9; k++) solid.rod([-0.12, (tall * k) / 9, foot + 0.02 + ((top - foot) * k) / 9], [0.12, (tall * k) / 9, foot + 0.02 + ((top - foot) * k) / 9], [0.02, 0.02], PALE, { sides: 5 });
  },
  12: function smokehouse(solid, w, d) {
    const box = [-w * 0.72, w * 0.72, -d * 0.76, d * 0.5];
    walls(solid, box, 0.86, { door: 0.13 });
    gabled(solid, box, 0.88, 0.34, { colours: ["#7b6a55", "#6c5c49"], ends: "#7a5c40" });
    solid.box([-0.12, 1.2, -0.2], [0.12, 1.34, 0.04], BLACK);
    const z = d - 0.08;
    for (const x of [-w * 0.8, w * 0.8]) solid.rod([x, 0, z], [x, 0.46, z], [0.03, 0.026], DARK, { sides: 5 });
    solid.rod([-w * 0.85, 0.45, z], [w * 0.85, 0.45, z], [0.022, 0.022], PALE, { sides: 5 });
    for (let k = 0; k < 5; k++) solid.ball([-w * 0.6 + w * 0.3 * k, 0.34, z], [0.035, 0.1, 0.02], k % 2 ? "#c07a55" : "#9fb0b5", { sides: 6, rows: 4 });
  },
  13: function stable(solid, w, d) {
    trodden(solid, [-w, w, -d, d], "#a68d63");
    const box = [-w + 0.1, w - 0.1, -d + 0.1, -d + 0.1 + Math.min(0.95, d * 1.1)];
    walls(solid, box, 0.62, { open: true });
    posts(solid, box, 0.66);
    gabled(solid, box, 0.66, 0.34);
    const [x, z] = [w - 0.05, d - 0.05];
    rails(solid, [[-x, box[3]], [-x, (box[3] + z) / 2], [-x, z], [-x / 2, z], [-0.28, z]]);
    rails(solid, [[0.28, z], [x / 2, z], [x, z], [x, (box[3] + z) / 2], [x, box[3]]]);
    solid.box([-w * 0.6, 0.02, d * 0.15], [-w * 0.1, 0.18, d * 0.15 + 0.2], WOOD).box([-w * 0.57, 0.14, d * 0.15 + 0.03], [-w * 0.13, 0.19, d * 0.15 + 0.17], "#5d93ad");
    solid.ball([w * 0.5, 0, d * 0.3], [0.24, 0.26, 0.22], "#d8bd62", { sides: 9, rows: 5, to: 0.55 });
    // An ox, for its size.
    const [ox, oz] = [w * 0.05, d * 0.52];
    solid.ball([ox, 0.31, oz], [0.27, 0.15, 0.13], "#7a4f33", { sides: 9, rows: 6 }).ball([ox + 0.32, 0.36, oz], [0.11, 0.09, 0.08], "#6b4329", { sides: 7, rows: 5 });
    for (const [a, b] of [[-0.17, -0.07], [-0.17, 0.07], [0.17, -0.07], [0.17, 0.07]]) solid.rod([ox + a, 0, oz + b], [ox + a, 0.25, oz + b], [0.032, 0.04], "#5c3a25", { sides: 5 });
    for (const s of [-1, 1]) solid.rod([ox + 0.33, 0.43, oz + 0.05 * s], [ox + 0.38, 0.52, oz + 0.13 * s], [0.018, 0.006], "#efe6d2", { sides: 5 });
  },
  14: function well(solid, w, d) {
    const r = Math.min(0.31, Math.min(w, d) * 0.7);
    for (let row = 0; row < 3; row++) for (const [k, [x, z]] of around(10, r, row * 0.3).entries()) solid.ball([x, 0.05 + 0.105 * row, z], [0.105, 0.07, 0.105], ROCKS[(k + row) % 4], { sides: 6, rows: 4 });
    solid.rod([0, 0, 0], [0, 0.2, 0], [r, r], "#3f7f9f", { sides: 12 });
    for (const x of [-r - 0.03, r + 0.03]) solid.rod([x, 0, 0], [x, 0.82, 0], [0.04, 0.035], DARK, { sides: 6 });
    solid.rod([-r - 0.08, 0.66, 0], [r + 0.08, 0.66, 0], [0.035, 0.035], WOOD, { sides: 6 }).rod([0, 0.66, 0], [0, 0.42, 0], [0.01, 0.01], STRAW, { sides: 4 }).rod([0, 0.3, 0], [0, 0.42, 0], [0.06, 0.075], PALE, { sides: 8 });
    gabled(solid, [-r - 0.06, r + 0.06, -0.2, 0.2], 0.8, 0.18, { over: 0.05, ends: null });
  },
  15: function mill(solid, w, d, side) {
    const box = [-w + (side === 3 ? 0.36 : 0.13), w - (side === 1 ? 0.36 : 0.13), -d + (side === 2 ? 0.36 : 0.13), d - (side === 0 ? 0.36 : 0.16)];
    walls(solid, box, 0.36, { stone: true });
    walls(solid, box, 0.92, {});
    gabled(solid, box, 0.94, 0.3 + 0.24 * Math.min(w, d));
    // The wheel, on the side of the stream.
    const out = [[0, d - 0.12], [w - 0.12, 0], [0, -d + 0.12], [-w + 0.12, 0]][side];
    const flat = side % 2 === 0;
    const [r, high] = [0.62, 0.42];
    const at = (angle, reach, off) => (flat ? [out[0] + reach * Math.cos(angle), high + reach * Math.sin(angle), out[1] + off] : [out[0] + off, high + reach * Math.sin(angle), out[1] + reach * Math.cos(angle)]);
    for (let k = 0; k < 12; k++) {
      const [a, b] = [k, k + 1].map((n) => (n * Math.PI) / 6);
      for (const off of [-0.1, 0.1]) solid.rod(at(a, r, off), at(b, r, off), [0.028, 0.028], DARK, { sides: 5 });
      if (k % 2) solid.rod(at(a, 0, 0), at(a, r, 0), [0.025, 0.025], WOOD, { sides: 5 });
      const [p, q, s, t] = [at(a, r - 0.09, -0.1), at(a, r + 0.07, -0.1), at(a, r + 0.07, 0.1), at(a, r - 0.09, 0.1)];
      solid.face([p, q, s, t], PALE);
    }
    const axle = [at(0, 0, -0.14), at(0, 0, 0.14)];
    solid.rod(...axle, [0.06, 0.06], DARK, { sides: 7 });
    [-0.34, -0.5].forEach((x, k) => -x < w - 0.1 && side !== 0 && sack(solid, x, 0, d - 0.1 + 0.02 * k, "#efe6d2"));
  },
  16: function outpost(solid, w, d) {
    trodden(solid, [-w, w, -d, d]);
    const [x, z] = [w - 0.05, d - 0.05];
    const stakes = (from, to) => {
      const n = Math.round(Math.hypot(to[0] - from[0], to[1] - from[1]) / 0.13);
      for (let k = 0; k <= n; k++) {
        const [u, v] = [0, 1].map((i) => from[i] + ((to[i] - from[i]) * k) / n);
        const tall = 0.5 + 0.05 * (k % 3);
        solid.rod([u, 0, v], [u, tall, v], [0.05, 0.045], k % 2 ? WOOD : "#9b7047", { sides: 5, caps: false }).rod([u, tall, v], [u, tall + 0.09, v], [0.045, 0], PALE, { sides: 5, caps: false });
      }
    };
    stakes([-x, z], [-x, -z]);
    stakes([-x, -z], [x, -z]);
    stakes([x, -z], [x, z]);
    const lean = [[-x + 0.1, 0.62, -z + 0.08], [x - 0.1, 0.62, -z + 0.08], [x - 0.1, 0.3, z * 0.35], [-x + 0.1, 0.3, z * 0.35]];
    facing(solid, lean, HIDE, UP);
    for (const u of [-x + 0.12, x - 0.12]) solid.rod([u, 0, z * 0.33], [u, 0.3, z * 0.33], [0.025, 0.025], DARK, { sides: 5 });
    solid.rod([x - 0.02, 0, -z + 0.02], [x - 0.02, 1.35, -z + 0.02], [0.03, 0.02], DARK, { sides: 6 });
    const flag = [[x - 0.02, 1.3, -z + 0.02], [x - 0.44, 1.2, -z + 0.02], [x - 0.02, 1.06, -z + 0.02]];
    facing(solid, flag, CLOTHS[0], [0, 0, 1]);
  },
  17: function market(solid, w, d) {
    trodden(solid, [-w, w, -d, d]);
    // Stalls along the back and the front, with a lane between them.
    const n = Math.max(1, Math.round((2 * w) / 1.25));
    const rows = d > 0.9 ? [[-d + 0.42, 1], [d - 0.42, -1]] : [[0, 1]];
    let seen = 0;
    for (const [z, faces] of rows)
      for (let k = 0; k < n; k++, seen++) {
        const x = -w + ((2 * k + 1) * w) / n;
        const half = Math.min(0.5, w / n - 0.06);
        for (const u of [-half, half]) for (const v of [-0.26, 0.26]) solid.rod([x + u, 0, z + v], [x + u, v * faces > 0 ? 0.68 : 0.86, z + v], [0.025, 0.025], DARK, { sides: 5 });
        for (let m = 0; m < 5; m++) {
          const [a, b] = [m, m + 1].map((c) => x - half - 0.04 + ((2 * half + 0.08) * c) / 5);
          const cloth = [[a, 0.88, z - 0.3 * faces], [b, 0.88, z - 0.3 * faces], [b, 0.66, z + 0.36 * faces], [a, 0.66, z + 0.36 * faces]];
          const colour = m % 2 ? "#f1e8d4" : CLOTHS[seen % CLOTHS.length];
          facing(solid, cloth, colour, UP);
        }
        solid.box([x - half + 0.03, 0.24, z - 0.12], [x + half - 0.03, 0.29, z + 0.2], PALE);
        for (let m = 0; m < 4; m++) solid.ball([x - half * 0.7 + half * 0.46 * m, 0.33, z + 0.05], [0.07, 0.06, 0.08], [CLOTHS[(seen + 1) % 5], "#d8bd62", "#8a5a3c", HIDE][m], { sides: 7, rows: 4 });
      }
  },
  18: function burialMound(solid, w, d) {
    solid.ball([0, 0, -0.04 * d], [w * 0.9, 0.36 + 0.14 * Math.min(w, d), d * 0.82], TURF, { sides: 14, rows: 8, to: 0.5 });
    for (const x of [-0.13, 0.13]) solid.box([x - 0.05, 0, d * 0.6], [x + 0.05, 0.3, d * 0.86], ROCKS[1]);
    solid.box([-0.23, 0.3, d * 0.58], [0.23, 0.38, d * 0.88], ROCKS[2]).box([-0.09, 0, d * 0.6], [0.09, 0.3, d * 0.66], BLACK);
    solid.rod([0, 0.3, -0.04 * d], [0, 0.8 + 0.1 * w, -0.04 * d], [0.07, 0.05], ROCKS[3], { sides: 5 });
  },
};

/** On which side of a mill the stream runs, counted from its front. */
export function wheel({ corner, wide, deep, way }, { width, height, kind }) {
  const [x, y] = [corner % width, (corner / width) | 0];
  const wet = (u, v) => u >= 0 && v >= 0 && u < width && v < height && kind[v * width + u] === FRESH;
  const along = [
    Array.from({ length: wide }, (_, k) => wet(x + k, y + deep)),
    Array.from({ length: deep }, (_, k) => wet(x + wide, y + k)),
    Array.from({ length: wide }, (_, k) => wet(x + k, y - 1)),
    Array.from({ length: deep }, (_, k) => wet(x - 1, y + k)),
  ].map((all) => all.filter(Boolean).length);
  const best = along.indexOf(Math.max(...along));
  return (best - way + 4) % 4;
}

export class Buildings {
  constructor(gl) {
    Object.assign(this, { gl, programs: programs(gl, SHOWING, { fades: true }), models: new Map() });
  }

  /** The model of one building with this size, made when it is first needed. */
  model(what, across, deep, side) {
    const name = `${what} ${across} ${deep} ${side}`;
    if (!this.models.has(name)) {
      const solid = new Solid();
      BUILT[what](solid, across / 2 - EDGE, deep / 2 - EDGE, side);
      const tall = solid.points.reduce((high, v, k) => (k % 11 === 1 && v > high ? v : high), 0);
      this.models.set(name, { tall, model: new Model(this.gl, solid, WIDE), rows: new Rows(WIDE) });
    }
    return this.models.get(name);
  }

  gather({ now, land, camera, sites, cores }, dt, still) {
    if (still && this.sites === sites && this.cores === cores) return;
    Object.assign(this, { sites, cores });
    for (const { rows } of this.models.values()) rows.clear();
    for (const site of [...sites, ...cores]) {
      if (!BUILT[site.what]) continue;
      const [x, y] = [(site.corner % land.width) + site.wide / 2, ((site.corner / land.width) | 0) + site.deep / 2];
      if (!camera.sees(x, y)) continue;
      const size = site.way % 2 ? [site.deep, site.wide] : [site.wide, site.deep];
      const kind = this.model(site.what, ...size, site.what === 15 ? wheel(site, land) : 0);
      const { done = 1, lit = 1, full = 0.4, more = 0 } = site;
      const high = done >= 1 ? 99 : 0.03 + kind.tall * done;
      kind.rows.add(x, land.at(x, y), y, -1, 1, 1, 1, (site.way * Math.PI) / 2, high, lit ? 1 : 0, full, more);
    }
    for (const { model, rows } of this.models.values()) model.load(rows, camera);
  }

  draw(scene) {
    if (!this.sites?.length && !this.cores?.length) return;
    (scene.shading ? this.programs.shade : this.programs.lit).use({ ...scene, snowy: 1, sway: 0, nearby: NEARBY, clearing: [0, 0, 1, 0] });
    for (const { model } of this.models.values()) if (model.copies) model.draw(scene);
  }
}
