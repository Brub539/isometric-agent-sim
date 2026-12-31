// Feet on steps. The ground goes up and down by whole blocks; a body lifts its feet a little before it comes to
// one and sets them down a little after, so that nobody goes through an edge or jumps from picture to picture.

import { RISE } from "./land.js";

const AHEAD = 0.26; // tiles before an edge at which somebody steps up
const [UP, DOWN] = [18, 11]; // how fast; more is faster
const LEAPS = 0.6; // tiles in one picture: so fast nobody sees a step

/** How high `body`, drawn at a point, holds its feet now. `goal`: how high it stands there. */
export function tread(body, land, x, y, goal, walks, dt) {
  if (walks > 0.3) {
    const next = land.at(x + AHEAD * Math.sin(body.heading), y + AHEAD * Math.cos(body.heading));
    if (next > goal && next - goal < 1.1 * RISE) goal = next;
  }
  const { feet } = body;
  const far = feet ? Math.hypot(x - feet.x, y - feet.y) : Infinity;
  const high = far > LEAPS ? goal : feet.high + (goal - feet.high) * (1 - Math.exp(-dt * (goal > feet.high ? UP : DOWN)));
  body.feet = { x, y, high };
  return high;
}
