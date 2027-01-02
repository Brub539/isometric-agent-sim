// Room for each body. In the world any number may stand on one spot: drawn there, they would be one body with many
// legs. Each is drawn a little aside instead, by no more than it takes: people beside people, animals beside both, and
// all of them beside trunks, rocks and houses. The world never knows.

import { before, outside } from "./room.js";

const PUSH = 16; // how fast bodies make room for each other; more is faster
const BACK = 0.25; // and how fast they return to where they are
const [AIR, SOFT] = [1.5, 0.6]; // as many times their width are those apart who stand, if there is room, and how little they push for that
const SEEDS = 2.4; // a turn that lays any number of them around a spot like the seeds of a sunflower
const ROW = 1e4; // cells in a row: more than any land has
const CELL = 0.5; // tiles
const [ROUNDS, FIRST] = [3, 16]; // of making room in each picture, and in one with many who were out of sight before
const MANY = 12; // bodies
const TURNS = 0.7; // radians that a long body may be turned to lie beside others, at most
const SIDES = [[1, 0], [0, 1], [-1, 0], [0, -1]];
const LIP = 0.05; // tiles between two tops from which on there is a step
let met = 0; // pictures in which bodies made room
const cells = new Map(); // the last disc in each cell, which knows the one before it

/** A body is one or more discs in a row along the way it looks, each `r` wide, or as many times that as `girths` says: `long` lists how far ahead they lie. */
const discs = (body) => (body.discs ??= body.long.map((ahead, k) => ({ body, ahead, girth: body.girths?.[k] ?? 1, x: 0, y: 0, under: undefined })));

/**
 * Moves `bodies`, each at `x`, `y`, until no two reach into each other, by `most` tiles at the most. How far each is
 * moved is kept in its `apart`. `bars(body, x, y)` tells whether it may not be drawn there. `solid`: by tile what stands
 * there, three numbers for each: where, and how wide. A body that is `bound` for a house may go through its door.
 */
export function makeRoom(bodies, dt, { land, room, solid, bars }) {
  const fresh = bodies.reduce((all, body) => all + (body.met === met ? 0 : 1), 0) > MANY;
  const push = fresh ? 0.5 : 1 - Math.exp(-PUSH * dt);
  const back = Math.exp(-BACK * dt);
  met++;
  for (let n = 0; n < bodies.length; n++) {
    const body = bodies[n];
    if (!body.apart) {
      const far = body.r * Math.sqrt(n % 16);
      body.apart = [far * Math.cos(n * SEEDS), far * Math.sin(n * SEEDS)];
    }
    body.met = met;
    [body.goX, body.goY, body.twist] = [body.apart[0] * back, body.apart[1] * back, (body.twist ?? 0) * back];
  }
  for (let round = 0; round < (fresh ? FIRST : ROUNDS); round++) {
    cells.clear();
    for (const body of bodies) {
      const way = body.heading + body.twist;
      const [s, c] = [Math.sin(way), Math.cos(way)];
      [body.s, body.c] = [s, c];
      for (const disc of discs(body)) {
        disc.x = body.x + body.goX + disc.ahead * s;
        disc.y = body.y + body.goY + disc.ahead * c;
        const cell = Math.floor(disc.y / CELL) * ROW + Math.floor(disc.x / CELL);
        for (let row = cell - ROW; row <= cell + ROW; row += ROW)
          for (let k = row - 1; k <= row + 1; k++) for (let other = cells.get(k); other; other = other.under) if (other.body !== body) part(disc, other, push);
        disc.under = cells.get(cell);
        cells.set(cell, disc);
      }
    }
    for (const body of bodies) for (const disc of body.discs) around(disc, land, room, solid, push);
  }
  for (const body of bodies) {
    const share = Math.min(1, body.most / (Math.hypot(body.goX, body.goY) || 1));
    const [x, y] = [body.goX * share, body.goY * share];
    // Where it may not go it slides along, if it can.
    if (!bars(body, body.x + x, body.y + y)) body.apart = [x, y];
    else if (!bars(body, body.x + x, body.y + body.apart[1])) body.apart = [x, body.apart[1]];
    else if (!bars(body, body.x + body.apart[0], body.y + y)) body.apart = [body.apart[0], y];
    else if (bars(body, body.x + body.apart[0], body.y + body.apart[1])) body.apart = body.apart.map((v) => v * 0.7);
  }
}

/** Two discs move away from each other, the lighter one more. */
function part(disc, other, push) {
  const [a, b] = [disc.body, other.body];
  let [dx, dy] = [disc.x - other.x, disc.y - other.y];
  const wide = a.r * disc.girth + b.r * other.girth;
  const air = a.goes || b.goes ? wide : wide * AIR;
  let far = Math.sqrt(dx * dx + dy * dy);
  if (far >= air || Math.abs((a.high ?? 0) - (b.high ?? 0)) > 0.3) return;
  if (far < 1e-4) [dx, dy, far] = [0.01, 0.006, 0.0117];
  const by = ((Math.max(0, wide - far) + SOFT * Math.min(air - wide, air - far)) * push) / far;
  const mine = b.r / (a.r + b.r);
  shove(disc, dx * by * mine, dy * by * mine);
  shove(other, -dx * by * (1 - mine), -dy * by * (1 - mine));
}

/** Moves a body by one of its discs: what strikes it far from its middle turns it as well. */
function shove({ body, ahead }, dx, dy) {
  body.goX += dx;
  body.goY += dy;
  if (!ahead) return;
  const twist = body.twist + ((dx * body.c - dy * body.s) * ahead) / (ahead * ahead + 0.06);
  body.twist = Math.max(-TURNS, Math.min(TURNS, twist));
}

/** A disc keeps out of houses, trunks and rocks, and whoever stands still also off the edge of its terrace. */
function around(disc, land, room, solid, push) {
  const { body } = disc;
  const r = body.r * disc.girth;
  const away = (dx, dy, by) => {
    const far = Math.hypot(dx, dy) || 1;
    shove(disc, (dx / far) * by * push, (dy / far) * by * push);
  };
  if (!body.bound)
    for (const plot of room.near(disc.x, disc.y)) {
      // Whoever stands about leaves the way to a door free.
      const by = body.goes ? 0 : before(plot, disc.x, disc.y, r);
      if (by) away(plot.way % 2 ? 0 : by * (plot.way ? -1 : 1), plot.way % 2 ? by * (plot.way === 1 ? -1 : 1) : 0, Math.abs(by));
      const lacks = r - outside(plot, disc.x, disc.y);
      if (lacks <= 0) continue;
      const [a, b] = [disc.x - plot.x, disc.y - plot.y];
      // Out by the nearest side.
      if (plot.round) away(a, b, lacks);
      else if (Math.abs(a) - plot.wide > Math.abs(b) - plot.deep) away(a, 0, lacks);
      else away(0, b, lacks);
    }
  const t = land.tile(disc.x, disc.y);
  const all = body.perched ? undefined : solid.get(t);
  for (let k = 0; all && k < all.length; k += 3) {
    const [dx, dy] = [disc.x - all[k], disc.y - all[k + 1]];
    const lacks = r + all[k + 2] - Math.hypot(dx, dy);
    if (lacks > 0) away(dx, dy, lacks);
  }
  if (body.goes) return;
  const [u, v] = [disc.x - (t % land.width), disc.y - ((t / land.width) | 0)];
  for (const [i, j] of SIDES) {
    const off = i ? (i > 0 ? 1 - u : u) : j > 0 ? 1 - v : v;
    if (off >= r) continue;
    const rise = land.at(disc.x + i * r, disc.y + j * r) - land.at(disc.x, disc.y);
    if (rise > LIP) away(-i, -j, r - off);
    else if (rise < -LIP && off < 0.6 * r) away(-i, -j, 0.6 * r - off);
  }
}
