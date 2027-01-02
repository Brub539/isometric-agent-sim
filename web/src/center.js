// The center of a village, the largest building there is: a hall where people ask for work, and around it the rooms that
// were added one by one. Each part is a model of its own, made for the walls that it shares with its neighbours. For
// whoever looks closely the roofs lift off and the walls in front come down.

import { facing, gabled, heap, sack, trodden } from "./buildings.js";
import { Model, Rows } from "./gl.js";
import { rgb } from "./theme.js";
import { Solid, around, own, programs } from "./solids.js";
import { BAY, CELLAR, DEEP, HALL, LOFT, OFFICE, ROOM, STOREROOM, VAULT, WATCH, WORKSHOP, floorOf, middle, next, placed } from "./parts.js";

const WIDE = 12; // numbers for each part
const [WOOD, PALE, DARK, BLACK] = ["#a97c4f", "#c49a68", "#6f5038", "#3a302a"];
const [BOARDS, CLOTH, PAPER, IRON] = ["#b58a5a", "#b5483a", "#efe6d2", "#8d949b"];
const ROCKS = ["#b9b5ad", "#a9a59e", "#c4c0b7", "#9f9b95"];
const ROOF = [["#dcc68f", "#cbb37a"], ["#d3bd87", "#c0a86e"]]; // of the hall, and of the rooms around it
const TALL = [1.3, ROOM]; // their walls
const RISE = [0.95, 0.62]; // and how much higher their ridges are
const LAYER = 0.14; // of a log
const IN = 0.1; // tiles from the border of its squares to the middle of a wall
const DOOR = [0.34, 0.9]; // half of its width, and its height
// Parts that the shader moves: the roof, the walls outside by the side they are on, and those between two rooms. Sacks
// show one by one how full the store is, and the drum only where one hangs.
const [OVER, OUTER, INNER, GOODS, DRUM] = [1, 10, 20, 30, 40];
const SACKS = 6;
const SHAPE = `layout(location = 6) in vec4 state; // how high it stands, how far open it is, how full, and whether a drum hangs there
void main() {
  vec3 p = point;
  float gone = 0.0;
  if (part == ${OVER}.0) {
    p.y += 1.7 * state.y * state.y;
    gone = smoothstep(0.35, 0.95, state.y);
  } else if (part >= ${OUTER}.0 && part < ${OUTER + 4}.0) {
    float angle = (part - ${OUTER}.0) * 1.5708;
    vec2 out_ = spin(vec2(sin(angle), cos(angle)), dress.w);
    p.y *= 1.0 - 0.9 * state.y * smoothstep(0.0, 0.3, dot(out_, normalize(eye.xz - spot.xz)));
  } else if (part == ${INNER}.0) p.y *= 1.0 - 0.72 * state.y;
  settle(p, facing, 1.0);
  fade = max(gone, (point.y - state.x) * 30.0); // what isn't built yet
  bool shows = part == ${DRUM}.0 ? state.w > 0.05 : part >= ${GOODS}.0 && part < ${GOODS + SACKS}.0 ? state.z * ${SACKS}.0 > part - ${GOODS}.0 + 0.3 : true;
  if (!shows) gl_Position = vec4(2, 2, 2, 1);
}`;

/** A wall of logs between two corners, with a door in it, or a window, or whole. */
function wall(solid, [x0, z0], [x1, z1], tall, hole) {
  const along = Math.abs(x1 - x0) > Math.abs(z1 - z0);
  const [a0, a1] = along ? [Math.min(x0, x1), Math.max(x0, x1)] : [Math.min(z0, z1), Math.max(z0, z1)];
  const at = (a, y) => (along ? [a, y, z0] : [x0, y, a]);
  const mid = (a0 + a1) / 2;
  for (let k = 0; (k + 0.5) * LAYER < tall; k++) {
    const y = (k + 0.5) * LAYER;
    const gap = hole === "door" && y < DOOR[1] ? DOOR[0] : hole === "window" && y > 0.42 && y < 0.78 ? 0.2 : 0;
    for (const [a, b] of gap ? [[a0, mid - gap], [mid + gap, a1]] : [[a0, a1]]) solid.rod(at(a, y), at(b, y), [0.078, 0.078], k % 2 ? WOOD : "#9a7350", { sides: 6 });
  }
  const frame = (a, low, high) => solid.rod(at(a, low), at(a, high), [0.05, 0.05], DARK, { sides: 5 });
  if (hole === "door") for (const a of [mid - DOOR[0], mid + DOOR[0]]) frame(a, 0, DOOR[1] + 0.06);
  if (hole === "window") for (const a of [mid - 0.2, mid + 0.2]) frame(a, 0.36, 0.84);
}

/** The same wall of cut stones, one row upon the other, with a beam over its door and round its window. */
function stones(solid, [x0, z0], [x1, z1], tall, hole) {
  const along = Math.abs(x1 - x0) > Math.abs(z1 - z0);
  const [a0, a1] = along ? [Math.min(x0, x1), Math.max(x0, x1)] : [Math.min(z0, z1), Math.max(z0, z1)];
  const rows = Math.round(tall / 0.17);
  const [high, mid, LONG] = [tall / rows, (a0 + a1) / 2, 0.34];
  const put = (a, b, low, top, thick, colour) => (along ? solid.box([a, low, z0 - thick], [b, top, z0 + thick], colour) : solid.box([x0 - thick, low, a], [x0 + thick, top, b], colour));
  for (let k = 0; k < rows; k++) {
    const y = k * high;
    const gap = hole === "door" && y < DOOR[1] ? DOOR[0] : hole === "window" && y > 0.33 && y < 0.72 ? 0.2 : 0;
    for (const [a, b] of gap ? [[a0 - 0.09, mid - gap], [mid + gap, a1 + 0.09]] : [[a0 - 0.09, a1 + 0.09]]) {
      for (let n = 0, from = a; from < b - 0.01; n++) {
        const to = Math.min(b, from + (n === 0 && k % 2 ? LONG / 2 : LONG));
        put(from + 0.006, to - 0.006, y + 0.006, y + high - 0.004, 0.095 - 0.008 * ((k + n) % 2), ROCKS[(3 * k + 5 * n) % 4]);
        from = to;
      }
    }
  }
  if (hole === "door") put(mid - DOOR[0] - 0.1, mid + DOOR[0] + 0.1, DOOR[1] + 0.02, DOOR[1] + 0.11, 0.11, DARK);
  if (hole === "window") put(mid - 0.26, mid + 0.26, 0.82, 0.88, 0.11, DARK);
}

/** A table with its legs. */
function table(solid, [x0, x1, z0, z1], tall = 0.3) {
  solid.box([x0, tall - 0.05, z0], [x1, tall, z1], PALE);
  for (const x of [x0 + 0.05, x1 - 0.05]) for (const z of [z0 + 0.05, z1 - 0.05]) solid.rod([x, 0, z], [x, tall - 0.05, z], [0.03, 0.03], DARK, { sides: 5 });
}
const stool = (solid, x, z) => solid.rod([x, 0, z], [x, 0.17, z], [0.1, 0.1], WOOD, { sides: 7 });
function barrel(solid, x, z) {
  solid.rod([x, 0, z], [x, 0.21, z], [0.13, 0.16], WOOD, { sides: 9 }).rod([x, 0.21, z], [x, 0.42, z], [0.16, 0.13], PALE, { sides: 9 });
  for (const y of [0.09, 0.33]) solid.rod([x, y, z], [x, y + 0.035, z], [0.163, 0.163], BLACK, { sides: 9 });
}
/** Boards on a wall at the back, and what stands on them. */
function shelves(solid, x0, x1, z, put) {
  for (const y of [0.34, 0.62]) {
    solid.box([x0, y, z], [x1, y + 0.035, z + 0.22], BOARDS);
    put(y + 0.035);
  }
  for (const x of [x0, x1 - 0.03]) solid.box([x, 0, z], [x + 0.03, 0.8, z + 0.22], DARK);
}

// What is in each room. Its floor goes from -w to w and from -1 to 1, and its door is where its neighbour is.
const INSIDE = {
  [HALL](solid, w) {
    // The fire in the middle, and logs to sit on around it.
    for (const [x, z] of around(9, 0.24)) solid.ball([x, 0.04, z], [0.08, 0.07, 0.08], ROCKS[Math.round(9 * (x + 1)) % 4], { sides: 6, rows: 4 });
    for (const [x, z] of around(4, 0.13)) solid.rod([x, 0.03, z], [-x * 0.2, 0.2, -z * 0.2], [0.035, 0.02], BLACK, { sides: 5 });
    solid.ball([0, 0.07, 0], [0.12, 0.08, 0.12], "#ff8a2a", { sides: 7, rows: 4 }).ball([0, 0.13, 0], [0.06, 0.1, 0.06], "#ffc45a", { sides: 6, rows: 4 });
    for (const s of [-1, 1]) solid.rod([s * 1.38, 0.09, -0.42], [s * 1.38, 0.09, 0.42], [0.09, 0.09], WOOD, { sides: 7 });
    for (const x of [-0.72, 0.72]) solid.rod([x - 0.26, 0.09, 0.66], [x + 0.26, 0.09, 0.66], [0.08, 0.08], "#9a7350", { sides: 7 });
    // The board on which work is offered: a note for each piece.
    const back = -0.8;
    for (const x of [-0.46, 0.46]) solid.rod([x, 0, back], [x, 1.02, back], [0.035, 0.03], DARK, { sides: 5 });
    solid.box([-0.5, 0.36, back - 0.02], [0.5, 0.96, back + 0.02], BOARDS);
    for (let k = 0; k < 8; k++) {
      const [x, y] = [-0.41 + 0.22 * (k % 4) + 0.02 * (k % 3), 0.43 + 0.26 * (k >> 2) + 0.02 * (k % 2)];
      solid.box([x, y, back + 0.02], [x + 0.15, y + 0.18, back + 0.035], k === 2 || k === 5 ? "#e9c98b" : PAPER);
      solid.ball([x + 0.075, y + 0.165, back + 0.04], [0.014, 0.014, 0.01], CLOTH, { sides: 5, rows: 3 });
    }
    // The drum that calls everybody, and a table with bread.
    solid.part(DRUM).rod([-w + 0.4, 0.34, -0.72], [-w + 0.9, 0.34, -0.72], [0.15, 0.15], WOOD, { sides: 9 }).box([-w + 0.5, 0.48, -0.75], [-w + 0.8, 0.5, -0.69], BLACK);
    for (const x of [-w + 0.46, -w + 0.84]) solid.rod([x, 0, -0.72], [x, 0.24, -0.72], [0.03, 0.03], DARK, { sides: 5 });
    solid.part(0);
    table(solid, [w - 0.92, w - 0.3, -0.84, -0.5]);
    for (const x of [w - 0.78, w - 0.6, w - 0.42]) solid.ball([x, 0.34, -0.68], [0.07, 0.05, 0.06], "#c8904f", { sides: 7, rows: 4 });
  },
  [OFFICE](solid) {
    solid.box([-0.62, 0.014, -0.3], [0.62, 0.022, 0.48], "#8c4a3f").box([-0.54, 0.02, -0.22], [0.54, 0.026, 0.4], "#b9694f");
    table(solid, [-0.38, 0.38, -0.2, 0.3], 0.32);
    // On the table a plan of the village, sticks with notches for what is owed, and a pot.
    solid.box([-0.2, 0.32, -0.12], [0.24, 0.328, 0.2], PAPER).box([-0.14, 0.328, -0.06], [-0.02, 0.333, 0.04], "#7d9d4e").box([0.04, 0.328, 0.02], [0.18, 0.333, 0.12], "#c99f63");
    for (let k = 0; k < 4; k++) solid.rod([-0.33 + 0.035 * k, 0.335, 0.02], [-0.33 + 0.035 * k, 0.335, 0.24], [0.012, 0.012], k % 2 ? WOOD : DARK, { sides: 4 });
    solid.rod([0.31, 0.32, -0.1], [0.31, 0.42, -0.1], [0.045, 0.035], "#7a4a36", { sides: 7 });
    for (const [x, z] of [[0, -0.52], [-0.58, 0.12], [0.58, 0.12]]) stool(solid, x, z);
    shelves(solid, -0.82, -0.28, -0.86, (y) => { for (let k = 0; k < 4; k++) solid.rod([-0.74 + 0.13 * k, y + 0.045, -0.83], [-0.74 + 0.13 * k, y + 0.045, -0.67], [0.04, 0.04], k % 3 ? PAPER : "#dcc79b", { sides: 6 }); });
    solid.box([0.36, 0, -0.84], [0.82, 0.26, -0.56], DARK).box([0.34, 0.26, -0.86], [0.84, 0.31, -0.54], WOOD); // a chest
  },
  [STOREROOM](solid) {
    for (const [x, z] of [[-0.74, -0.7], [-0.36, -0.74], [0.02, -0.7], [-0.74, -0.3]]) barrel(solid, x, z);
    shelves(solid, 0.26, 0.84, -0.86, (y) => { for (let k = 0; k < 3; k++) solid.ball([0.37 + 0.18 * k, y + 0.07, -0.75], [0.065, 0.075, 0.065], ["#a5603f", "#c08457", "#8a5a3c"][k], { sides: 7, rows: 4 }); });
    [[0.72, -0.3], [0.72, 0.02], [0.72, 0.34], [-0.76, 0.1], [-0.76, 0.42], [0.46, -0.36]].forEach(([x, z], k) => sack(solid.part(GOODS + k), x, 0, z));
    solid.part(0);
  },
  [WORKSHOP](solid) {
    table(solid, [-0.7, 0.34, -0.5, -0.16], 0.33);
    solid.box([-0.6, 0.33, -0.42], [-0.24, 0.39, -0.3], "#d9b27c").rod([0, 0.35, -0.44], [0.2, 0.35, -0.24], [0.02, 0.02], DARK, { sides: 5 }).box([0.16, 0.33, -0.28], [0.27, 0.4, -0.2], IRON);
    // Tools on the wall, a block with an axe in it, a stone to grind on, and wood.
    for (let k = 0; k < 4; k++) solid.rod([-0.62 + 0.24 * k, 0.5, -0.84], [-0.62 + 0.24 * k, 0.8, -0.84], [0.016, 0.016], WOOD, { sides: 4 }).box([-0.68 + 0.24 * k, 0.74, -0.86], [-0.55 + 0.24 * k, 0.83, -0.82], k % 2 ? IRON : ROCKS[3]);
    solid.rod([0.12, 0, 0.42], [0.12, 0.2, 0.42], [0.15, 0.16], WOOD, { sides: 9 }).rod([0.12, 0.2, 0.42], [0.3, 0.44, 0.5], [0.018, 0.018], PALE, { sides: 5 }).box([0.06, 0.18, 0.39], [0.16, 0.28, 0.43], IRON);
    solid.rod([0.66, 0.24, -0.36], [0.66, 0.24, -0.24], [0.17, 0.17], ROCKS[2], { sides: 12 });
    for (const z of [-0.42, -0.18]) solid.rod([0.66, 0, z], [0.66, 0.26, z], [0.03, 0.03], DARK, { sides: 5 });
    heap(solid, 0.56, 0.5);
  },
  [LOFT](solid) {
    // Beds of straw with blankets, and a ladder that comes up between them.
    [-0.55, 0, 0.55].forEach((x, k) => {
      solid.box([x - 0.2, 0.02, -0.82], [x + 0.2, 0.1, -0.06], "#d9c27a").box([x - 0.21, 0.1, -0.56], [x + 0.21, 0.14, -0.05], ["#8c4a3f", "#4f6f8c", "#6f7d4e"][k]);
      solid.ball([x, 0.13, -0.68], [0.13, 0.05, 0.09], PAPER, { sides: 7, rows: 4 });
    });
    for (const x of [0.5, 0.72]) solid.rod([x, 0, 0.5], [x, 0.5, 0.42], [0.022, 0.022], WOOD, { sides: 5 });
    for (const y of [0.14, 0.3]) solid.rod([0.5, y, 0.47], [0.72, y, 0.47], [0.016, 0.016], PALE, { sides: 5 });
    solid.box([-0.78, 0, 0.5], [-0.38, 0.22, 0.76], DARK).box([-0.8, 0.22, 0.48], [-0.36, 0.27, 0.78], WOOD);
  },
};

/** A cellar: a pit with walls of stone and a ladder, where food keeps. Its ground lies at 0. `vault`: the one under it,
 * with chests and a door of iron bars, for what nobody is to find. */
function cellar(vault) {
  const solid = new Solid();
  solid.box([-0.97, -0.05, -0.97], [0.97, 0, 0.97], "#7d6a55");
  const OUT = 0.985; // earth behind the stones
  for (const s of [-1, 1]) for (const [a, b] of [[[-OUT, 0.96 * s], [OUT, OUT * s]], [[0.96 * s, -OUT], [OUT * s, OUT]]]) {
    solid.box([Math.min(a[0], b[0]), 0, Math.min(a[1], b[1])], [Math.max(a[0], b[0]), DEEP - 0.004, Math.max(a[1], b[1])], "#6f685e");
  }
  for (let row = 0; row < 6; row++) {
    for (let k = 0; k < 7; k++) {
      const [a, y, high] = [-0.96 + 0.276 * k + 0.07 * (row % 2), (row * DEEP) / 6, DEEP / 6 - 0.015];
      const [b, colour] = [Math.min(0.96, a + 0.262), ROCKS[(3 * row + k) % 4]];
      solid.box([a, y, -0.97], [b, y + high, -0.9], colour).box([a, y, 0.9], [b, y + high, 0.97], colour);
      solid.box([-0.97, y, a], [-0.9, y + high, b], colour).box([0.9, y, a], [0.97, y + high, b], colour);
    }
  }
  for (const x of [0.5, 0.78]) solid.rod([x, 0, 0.45], [x, DEEP + 0.06, 0.82], [0.026, 0.026], WOOD, { sides: 5 });
  for (let k = 1; k < 7; k++) solid.rod([0.5, (k * DEEP) / 7, 0.45 + 0.053 * k], [0.78, (k * DEEP) / 7, 0.45 + 0.053 * k], [0.018, 0.018], PALE, { sides: 5 });
  if (vault) {
    for (const [x, z] of [[-0.62, -0.66], [-0.1, -0.68], [0.62, -0.3], [-0.3, 0.66]]) {
      solid.box([x - 0.22, 0, z - 0.14], [x + 0.22, 0.2, z + 0.14], DARK).box([x - 0.24, 0.2, z - 0.16], [x + 0.24, 0.28, z + 0.16], WOOD);
      for (const u of [-0.14, 0.14]) solid.box([x + u - 0.02, 0, z - 0.165], [x + u + 0.02, 0.285, z + 0.165], IRON);
    }
    for (let k = 0; k < 5; k++) solid.rod([-0.86, 0, -0.1 + 0.11 * k], [-0.86, 0.72, -0.1 + 0.11 * k], [0.018, 0.018], IRON, { sides: 5 });
    return solid;
  }
  for (const [x, z] of [[-0.7, -0.68], [-0.32, -0.7], [-0.7, -0.3]]) barrel(solid, x, z);
  shelves(solid, 0.1, 0.84, -0.9, (y) => { for (let k = 0; k < 4; k++) solid.ball([0.2 + 0.18 * k, y + 0.06, -0.79], [0.07, 0.06, 0.07], ["#c8904f", "#a5603f", "#d9c27a", "#8a5a3c"][k], { sides: 7, rows: 4 }); });
  // Whichever way one looks in, something stands at the far side.
  for (const z of [0.1, -0.26]) barrel(solid, 0.72, z);
  barrel(solid, 0.24, 0.72);
  barrel(solid, -0.12, 0.72);
  sack(solid, -0.46, 0, 0.7);
  sack(solid, 0.68, 0, -0.56);
  return solid;
}

/** A tower that stands on a room: boarded below, and above it a platform under a pointed roof. */
function watch() {
  const solid = new Solid();
  const [foot, top, tall] = [0.86, 0.72, 0.62];
  const corners = [[-1, -1], [1, -1], [1, 1], [-1, 1]];
  solid.box([-0.98, -0.04, -0.98], [0.98, 0.02, 0.98], BOARDS);
  corners.forEach(([x, z], k) => {
    const [u, v] = corners[(k + 1) % 4];
    for (let n = 0; n < 4; n++) solid.rod([x * foot, 0.08 + 0.14 * n, z * foot], [u * foot, 0.08 + 0.14 * n, v * foot], [0.07, 0.07], n % 2 ? WOOD : "#9a7350", { sides: 6 });
    solid.rod([x * top, 0, z * top], [x * top, tall + 1.0, z * top], [0.06, 0.05], DARK, { sides: 6 });
    for (const y of [0.2, 0.38]) solid.rod([x * top, tall + y, z * top], [u * top, tall + y, v * top], [0.03, 0.03], PALE, { sides: 5 });
    facing(solid, [[x * 0.95, tall + 0.98, z * 0.95], [u * 0.95, tall + 0.98, v * 0.95], [0, tall + 1.75, 0]], ROOF[k % 2][1], [0, 1, 0]);
  });
  return solid.box([-0.84, tall - 0.06, -0.84], [0.84, tall, 0.84], PALE);
}

/** One part. `edges`: what is on each of its sides, front, right, back and left, and for the hall twice in front and at
 * the back. `covered`: something stands on it in place of its roof. `stone`: that is what its walls are made of. */
function part(kind, edges, covered, stone) {
  if (kind === CELLAR || kind === VAULT) return cellar(kind === VAULT);
  if (kind === WATCH) return watch();
  const solid = new Solid();
  const hall = kind === HALL;
  const w = hall ? 2 : 1;
  const [tall, rise] = hall ? [TALL[0], RISE[0]] : kind === LOFT ? [0.66, 0.58] : [TALL[1], RISE[1]];
  trodden(solid, [-w, w, -1, 1], hall ? "#b3926a" : "#a98860");
  // Boards on the floor.
  for (let k = 0; k < 8; k++) solid.box([-w + 0.08, 0.012, -0.94 + 0.235 * k], [w - 0.08, 0.016, -0.94 + 0.235 * k + 0.2], k % 2 ? "#b18c60" : "#a88258");
  const [x, z] = [w - IN, 1 - IN];
  const spans = (n) => Array.from({ length: n }, (_, k) => [-x + (2 * x * k) / n, -x + (2 * x * (k + 1)) / n]);
  const set = (side, a, b, what) => {
    if (what === "-") return; // the neighbour has set that wall
    solid.part(what === "i" ? INNER : OUTER + side);
    (stone ? stones : wall)(solid, a, b, tall, what === "i" || what === "d" ? "door" : what === "w" ? "window" : "");
  };
  const ends = { 0: edges[0], 2: edges[2] };
  for (const side of [0, 2]) spans(ends[side].length).forEach(([a, b], k) => set(side, [a, side ? -z : z], [b, side ? -z : z], ends[side][k]));
  set(1, [x, -z], [x, z], edges[1]);
  set(3, [-x, -z], [-x, z], edges[3]);
  solid.part(0);
  for (const u of hall ? [-x, 0, x] : [-x, x]) for (const v of [-z, z]) if (u || v < 0) solid.part(v > 0 ? OUTER : INNER).rod([u, 0, v], [u, tall, v], [0.075, 0.07], DARK, { sides: 6 });
  solid.part(OVER);
  if (!covered) gabled(solid, [-x, x, -z, z], tall, rise, { over: hall ? 0.2 : 0.1, colours: ROOF[hall ? 0 : 1], ends: stone ? ROCKS[1] : hall ? PALE : WOOD });
  if (hall) {
    // A porch, and a banner in the colour of the village.
    const front = 1 - IN;
    for (const u of [-0.5, 0.5]) solid.rod([u, 0, front + 0.02], [u, 1.02, front + 0.02], [0.055, 0.05], DARK, { sides: 6 });
    for (const s of [-1, 1]) facing(solid, [[0, 1.42, front - 0.35], [0, 1.42, front + 0.08], [s * 0.66, 1.0, front + 0.08], [s * 0.66, 1.0, front - 0.35]], ROOF[0][1], [s * 0.5, 1, 0]);
    const top = tall + rise;
    solid.rod([w - 0.3, top - 0.2, 0], [w - 0.3, top + 0.95, 0], [0.032, 0.022], DARK, { sides: 6 });
    for (const s of [-1, 1]) facing(solid, [[w - 0.3, top + 0.9, 0], [w - 1.0, top + 0.78, 0], [w - 1.0, top + 0.52, 0], [w - 0.3, top + 0.46, 0]], own("#ffffff"), [0, 0, s]);
    solid.box([-0.2, top + 0.02, -0.1], [0.2, top + 0.14, 0.1], DARK); // where the smoke goes out
  }
  INSIDE[kind](solid.part(0), w);
  return solid;
}

/** One part as if it stood alone, with a door in front and windows: for the development map. */
export const room = (kind, stone = false) => part(kind, kind === HALL ? [["d"], "w", ["", ""], "w"] : [["d"], "w", ["w"], "w"], false, stone);

// Where the village core stands in each room, from its middle.
const CORE_AT = { [HALL]: [1.48, 0.62], [OFFICE]: [0.62, 0.62], [STOREROOM]: [-0.05, -0.2], [WORKSHOP]: [-0.66, 0.3], [CELLAR]: [0.1, 0.1], [VAULT]: [0.1, 0.1], [LOFT]: [0, 0.4], [WATCH]: [0, 0] };
/** Where it stands in a room of this kind, from its middle. */
export const coreAt = (kind) => CORE_AT[kind];
/** The village core: a carved stone with a light in it, on a plinth, with a band in the colour of the village. */
function core() {
  const solid = new Solid();
  solid.box([-0.2, 0, -0.2], [0.2, 0.08, 0.2], ROCKS[1]).box([-0.15, 0.08, -0.15], [0.15, 0.2, 0.15], ROCKS[2]);
  solid.rod([0, 0.2, 0], [0, 0.52, 0], [0.105, 0.085], "#5d6470", { sides: 6 }).rod([0, 0.27, 0], [0, 0.34, 0], [0.112, 0.108], own("#ffffff"), { sides: 6 });
  solid.ball([0, 0.6, 0], [0.1, 0.13, 0.1], "#7ff0dc", { sides: 6, rows: 4 }).ball([0, 0.6, 0], [0.06, 0.16, 0.06], "#dffff8", { sides: 6, rows: 4 });
  for (const [x, z] of around(4, 0.13)) solid.rod([x, 0.2, z], [x * 0.9, 0.66, z * 0.9], [0.018, 0.012], "#d9a441", { sides: 5 });
  return solid;
}

/** What is on each side of part p of a center, as `part` wants it. */
function edgesOf(center, p) {
  const at = (u, v) => center.parts.find((q) => q.floor === p.floor && q.v === v && u >= q.u && u < q.u + q.wide && (q.done >= 1 || q === p));
  const edge = (u, v, plain) => {
    const q = at(u, v);
    if (!q || p.done < 1) return plain;
    return center.parts.indexOf(q) < center.parts.indexOf(p) ? "-" : "i";
  };
  const across = (v, plain) => Array.from({ length: p.wide }, (_, k) => edge(p.u + k, v, plain));
  const front = across(p.v + 1, "w");
  // The door of the hall is in the middle of its front.
  const door = p.kind === HALL && !center.parts.some((q) => q.v === p.v + 1);
  return [door ? ["d"] : front, edge(p.u + p.wide, p.v, "w"), across(p.v - 1, p.kind === HALL ? "" : "w"), edge(p.u - 1, p.v, "w")];
}

export class Centers {
  constructor(gl) {
    Object.assign(this, { gl, programs: programs(gl, SHAPE, { fades: true }), models: new Map([["core", { model: new Model(gl, core(), WIDE), rows: new Rows(WIDE) }]]) });
  }

  /** The model of one part, made when it is first needed. */
  model(kind, edges, covered, stone) {
    const name = JSON.stringify([kind, edges, covered, stone]);
    if (!this.models.has(name)) this.models.set(name, { model: new Model(this.gl, part(kind, edges, covered, stone), WIDE), rows: new Rows(WIDE) });
    return this.models.get(name);
  }

  gather(view) {
    const { now, land, camera, groups } = view;
    for (const { rows } of this.models.values()) rows.clear();
    for (const center of now.centers?.values() ?? []) {
      const h = now.home[center.tile];
      if (!(h >= 0) || now.house[h] !== center.tile) continue;
      const colour = rgb(groups.colour(groups.homes.get(center.tile) ?? -1)).map((c) => c / 255);
      const store = now.stores ? now.stores.findIndex((v, k) => v >= 0 && v === now.stores[h] && k !== h) : -1;
      const full = store >= 0 && now.pile_look[now.house[store]] >= 0 ? Math.min(1, now.pile[now.house[store]] / 120) : 0.3;
      for (const p of center.parts) {
        const [x, y] = placed(center, land, ...middle(p));
        if (!camera.sees(x, y)) continue;
        // Whoever comes closer sees floor after floor: first the one on top, then the rooms on the ground, and then what
        // lies under the one in the middle.
        const open = view.openness(center.tile);
        const [above, below] = [next(center, p), next(center, p, -1)];
        const lifted = (q) => open * view.storeys[q.floor > 1 ? 0 : 1];
        const deep = view.pit?.tile === center.tile ? open * view.storeys[2] : 0;
        // The vault comes up to where the cellar was, or nobody could look so far down.
        const deeper = deep * view.storeys[3];
        const gone = p.floor > 0 ? lifted(p) : p.floor < -1 ? 1 - deeper : p.floor < 0 ? 1 - deep + (below ? deeper : 0) : below ? deep : 0;
        if (gone > 0.97) continue;
        const { rows } = this.model(p.kind, edgesOf(center, p), !!above, p.made === 2);
        const high = p.done < 1 ? 0.06 + (TALL[p.kind === HALL ? 0 : 1] + 0.4) * p.done : gone > 0.03 ? 2.5 * (1 - gone) - 0.1 : 99;
        const [floor, turn] = [land.at(x, y) + (p.floor < 0 ? -DEEP : floorOf(p)), (center.way * Math.PI) / 2];
        rows.add(x, floor, y, -1, ...colour, turn, high, above ? lifted(above) : open, full, now.drum?.[h] ?? 0);
        if (p !== center.core || p.done < 1 || gone > 0.5) continue;
        const [[mx, mz], [cx, cz]] = [middle(p), CORE_AT[p.kind]];
        const [u, v] = placed(center, land, mx + cx, mz + cz);
        this.models.get("core").rows.add(u, floor, v, -1, ...colour, turn, 99, open, 0, 0);
      }
    }
    for (const { model, rows } of this.models.values()) model.load(rows, camera);
  }

  draw(scene) {
    (scene.shading ? this.programs.shade : this.programs.lit).use({ ...scene, snowy: 0.7 });
    for (const { model } of this.models.values()) if (model.copies) model.draw(scene);
  }
}
