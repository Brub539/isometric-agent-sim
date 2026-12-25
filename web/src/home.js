// Homes: how they look on the island, and the inside of one that was tapped.

import { write } from "./charts.js";
import { ADULT } from "./names.js";
import * as sprites from "./sprites.js";
import { chance, css, mix, rgb } from "./theme.js";

const WOOD = rgb("#8a6242");
const THATCH = rgb("#d9b777");
const SHADE = [30, 34, 52];

const polygon = (g, colour, ...points) => {
  g.fillStyle = css(colour);
  g.beginPath();
  points.forEach((p) => g.lineTo(...p));
  g.fill();
};

/** A home on the island, its floor centred on (x, y). `strength` runs from 0 to 3. */
export function outside(g, x, y, size, strength, colour, lit) {
  const roof = mix(rgb(colour), THATCH, 0.25);
  const w = size * 0.5;
  if (strength < 2) {
    // A windbreak: one slope on two poles.
    const h = size * (0.22 + 0.16 * strength);
    polygon(g, mix(roof, SHADE, 0.35), [x - w * 0.8, y], [x, y + w * 0.4], [x, y - h + w * 0.4]);
    polygon(g, roof, [x - w * 0.8, y], [x, y - w * 0.4 - h * 0.2], [x + w * 0.35, y - h], [x, y - h + w * 0.4]);
    return;
  }
  const wall = size * (strength < 3 ? 0.14 : 0.26);
  const top = wall + size * (strength < 3 ? 0.42 : 0.36);
  const [left, front, right] = [[x - w, y], [x, y + w / 2], [x + w, y]];
  const up = ([a, b]) => [a, b - wall];
  polygon(g, mix(WOOD, SHADE, 0.1), left, front, up(front), up(left));
  polygon(g, mix(WOOD, SHADE, 0.35), front, right, up(right), up(front));
  polygon(g, lit ? rgb("#ffc861") : mix(WOOD, SHADE, 0.75), ...door(x, y, w, wall));
  const eave = ([a, b]) => [x + (a - x) * 1.16, y + (b - y) * 1.16 - wall * 0.9];
  polygon(g, roof, eave(left), eave(front), [x, y - top]);
  polygon(g, mix(roof, SHADE, 0.28), eave(front), eave(right), [x, y - top]);
}

function door(x, y, w, wall) {
  const at = (k, up) => [x - w * (1 - k), y + (w / 2) * k - wall * up];
  return [at(0.4, 0), at(0.65, 0), at(0.65, 0.8), at(0.4, 0.8)];
}

/** The inside, cut open: `home` holds strength, stored, lit, owner and people [{ i, uid, age, colour, name }]. */
export function inside(g, w, h, theme, home, time) {
  const height = home.strength < 2 ? 0.3 : 0.3 + 0.2 * (home.strength - 1); // of the walls, next to the floor
  const wide = Math.min(w * 0.47, (h - 24) / (1 + height));
  const wall = wide * height;
  const [cx, cy] = [w / 2, (h + wall) / 2];
  const spot = (u, v) => [cx + (u - v) * wide, cy + ((u + v - 1) * wide) / 2];
  const up = ([x, y], k = 1) => [x, y - wall * k];
  const [back, left, right, front] = [spot(0, 0), spot(0, 1), spot(1, 0), spot(1, 1)];
  polygon(g, mix(WOOD, [255, 235, 205], 0.38), back, left, front, right);
  polygon(g, mix(WOOD, SHADE, 0.18), left, back, up(back), up(left));
  polygon(g, mix(WOOD, SHADE, 0.34), back, right, up(right), up(back));
  logs(g, [left, back], up);
  logs(g, [back, right], up);
  if (home.lit) glow(g, spot(0.5, 0.5), wide, [back, left, front, right]);
  if (home.strength >= 2) roofEdge(g, home.colour, up(left), up(back), up(right), wide);
  const things = [{ depth: 0.3, draw: () => store(g, spot(0.22, 0.2), wide, home.stored) }];
  if (home.lit) things.push({ depth: 1, draw: () => sprites.flame(g, ...spot(0.5, 0.5), wide * 0.34, time) });
  const places = seats(home.people.length);
  const at = home.people.map((p, k) => {
    const [x, y] = spot(...places[k]);
    const tall = wide * (0.2 + 0.2 * Math.min(1, p.age / ADULT));
    const pose = { facing: 0, stride: -1, asleep: p.asleep };
    things.push({ depth: places[k][0] + places[k][1], draw: () => sprites.forager(g, x, y, tall, p.colour, pose) });
    return { ...p, x, y: y - tall / 2, tall };
  });
  things.sort((a, b) => a.depth - b.depth).forEach((t) => t.draw());
  for (const p of at.filter((p) => p.uid === home.owner)) {
    write(g, "Owner", p.x, p.y - p.tall / 2 - 8, { colour: theme.ink, align: "center", font: "bold" });
  }
  return (px, py) => at.find((p) => Math.hypot(p.x - px, p.y - py) < Math.max(20, p.tall / 2))?.i ?? -1;
}

/** What is left of the roof when it is lifted off, in the colour of the family. */
function roofEdge(g, colour, left, back, right, wide) {
  g.strokeStyle = colour;
  g.lineWidth = wide * 0.035;
  g.lineJoin = g.lineCap = "round";
  g.beginPath();
  [left, back, right].forEach((p) => g.lineTo(...p));
  g.stroke();
}

/** Where people stand: around the hearth, those at the back first. */
function seats(n) {
  return Array.from({ length: n }, (_, k) => {
    const turn = ((k + 0.5) / Math.max(1, n)) * 2 * Math.PI + 0.6;
    const far = n > 7 && k % 2 ? 0.24 : 0.36;
    return [0.5 + far * Math.cos(turn), 0.5 + far * Math.sin(turn)];
  });
}

function logs(g, [a, b], up) {
  g.strokeStyle = css(SHADE, 0.18);
  g.lineWidth = 1.5;
  for (const k of [0.2, 0.4, 0.6, 0.8]) {
    g.beginPath();
    g.moveTo(...up(a, k));
    g.lineTo(...up(b, k));
    g.stroke();
  }
}

function glow(g, [x, y], wide, floor) {
  const light = g.createRadialGradient(x, y, 0, x, y, wide * 0.8);
  light.addColorStop(0, "rgba(255,190,90,0.55)");
  light.addColorStop(1, "rgba(255,190,90,0)");
  g.fillStyle = light;
  g.beginPath();
  floor.forEach((p) => g.lineTo(...p));
  g.fill();
}

/** Food put by: a heap of baskets, one for each quarter of a plant. */
function store(g, [x, y], wide, stored) {
  const r = wide * 0.055;
  for (let k = 0; k < Math.min(16, Math.ceil(stored * 4)); k++) {
    const [row, place] = [Math.floor(k / 4), k % 4];
    const bx = x + (place - 1.5) * r * 1.9 + (row % 2) * r * 0.8;
    const by = y - row * r * 1.35 + chance(k, 5) * 2;
    g.fillStyle = css(mix(THATCH, SHADE, 0.12 + 0.12 * (k % 2)));
    g.beginPath();
    g.ellipse(bx, by, r, r * 0.8, 0, 0, 7);
    g.fill();
  }
}
