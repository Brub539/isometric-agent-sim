// Room for each body. In the world any number may stand on one spot: drawn there, they would be one body
// with many legs. Each is drawn a little aside instead, by no more than it takes. The world never knows.

const PUSH = 9; // how fast bodies make room for each other; more is faster
const BACK = 0.8; // and how fast they return to where they are
const SEEDS = 2.4; // a turn that lays any number of them around a spot like the seeds of a sunflower
const ROW = 1e4; // cells in a row: more than any land has
const cells = new Map(); // the last body in each cell, which knows the one before it

/**
 * Moves `bodies`, each at `x`, `y`, until they are `room` tiles from each other, by `most` tiles at the most.
 * How far each is moved is kept in its `apart`. `bars(body, x, y)` tells whether it may not be drawn there.
 */
export function makeRoom(bodies, dt, { room, most, bars }) {
  const push = 0.5 * (1 - Math.exp(-PUSH * dt));
  const back = Math.exp(-BACK * dt);
  cells.clear();
  for (let n = 0; n < bodies.length; n++) {
    const body = bodies[n];
    if (!body.apart) {
      const far = room * 0.4 * Math.sqrt(n % 16);
      body.apart = [far * Math.cos(n * SEEDS), far * Math.sin(n * SEEDS)];
    }
    body.goX = body.apart[0] * back;
    body.goY = body.apart[1] * back;
    body.atX = body.x + body.apart[0];
    body.atY = body.y + body.apart[1];
    const cell = Math.floor(body.atY / room) * ROW + Math.floor(body.atX / room);
    for (let row = cell - ROW; row <= cell + ROW; row += ROW)
      for (let k = row - 1; k <= row + 1; k++) for (let other = cells.get(k); other; other = other.under) part(body, other, room, push);
    body.under = cells.get(cell);
    cells.set(cell, body);
  }
  for (const body of bodies) {
    const share = Math.min(1, most / (Math.hypot(body.goX, body.goY) || 1));
    const [x, y] = [body.goX * share, body.goY * share];
    body.apart = bars(body, body.x + x, body.y + y) ? body.apart.map((v) => v * back * 0.8) : [x, y];
  }
}

function part(body, other, room, push) {
  const [dx, dy] = [body.atX - other.atX, body.atY - other.atY];
  const far = Math.sqrt(dx * dx + dy * dy);
  if (far >= room || far === 0) return;
  const by = ((room - far) * push) / far;
  body.goX += dx * by;
  body.goY += dy * by;
  other.goX -= dx * by;
  other.goY -= dy * by;
}
