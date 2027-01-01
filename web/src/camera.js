// Where the picture is taken from: a point of the island in the middle, and an eye that circles it.

import { look, multiply, perspective, project } from "./matrix.js";
import { clamp } from "./theme.js";

const HALF = Math.tan((14 * Math.PI) / 180); // of the angle seen, from top to bottom
const START = { turn: Math.PI / 4, tilt: Math.asin(0.55) }; // the angle of old isometric games
const LOWEST = 0.4; // radians above the ground
const HIGHEST = 1.4;
const CLOSEST = 1.7; // tiles across the smaller side of the screen
const BESIDE = 5; // tiles outside the picture from which a shadow can still fall into it
const FAR_OFF = 85; // tiles of distance
const ARRIVED = 1e-5; // so close to where it should be, it is there
const TREMBLES = 1.4; // seconds that the picture shakes after a quake
const EASE = 9; // how fast the eye follows where it should be; more is faster

/** On the way from one number to another, and there in the end: then the picture stands still. */
const nearer = (v, goal, k) => (Math.abs(goal - v) < ARRIVED ? goal : v + (goal - v) * k);

export class Camera {
  constructor(land) {
    this.land = land;
    [this.wide, this.high] = [1, 1];
    this.goal = { x: land.width / 2, y: land.height / 2, far: 100, ...START };
    this.now = { ...this.goal };
    [this.trembles, this.time] = [0, 0];
    this.level = 1; // height of the point in the middle
    this.aim();
  }

  /** Shows the whole island, or on a tall screen as much of it as fills the height well. */
  fit() {
    Object.assign(this.goal, START, this.land.middle());
    for (let round = 0; round < 3; round++) {
      let [near, far] = [10, 600];
      for (let k = 0; k < 20; k++) {
        const middle = (near + far) / 2;
        const [left, right, low, top] = this.outline(middle);
        const [across, down] = [(right - left) / 2, (top - low) / 2];
        // Fits, or fills the height while at most half of the width is out of sight.
        if ((across < 0.95 && down < 0.85) || (down < 0.62 && across < 1.9)) far = middle;
        else near = middle;
      }
      const [left, right, low, top] = this.outline(far);
      const [x, y] = this.under(((left + right + 2) / 4) * this.wide, ((2 - low - top) / 4) * this.high);
      Object.assign(this.goal, { x, y, far });
    }
    this.farthest = this.goal.far * 1.2;
    this.now = { ...this.goal };
    this.aim();
  }

  /** Is there at once. */
  leap(where) {
    this.fly(where);
    this.now = { ...this.goal };
    this.level = this.height(this.now.x, this.now.y);
    this.aim();
  }

  /** Left, right, lower and upper end of the land in the picture, from so far away: from -1 to 1. */
  outline(far) {
    Object.assign(this.now, this.goal, { far });
    this.aim();
    const { land, view } = this;
    const at = land.rim().map(([x, y]) => project(view, x, land.at(x, y), y));
    return [0, 1].flatMap((k) => {
      const all = at.map((p) => p[k]);
      return [Math.min(...all), Math.max(...all)];
    });
  }

  /** The distance at which the smaller side of the screen spans so many tiles. */
  span(tiles) {
    return (tiles * this.high) / (2 * HALF * Math.min(this.wide, this.high));
  }

  /** Tiles that the smaller side of the screen spans now. */
  get spans() {
    return this.now.far / this.span(1);
  }

  /** Moves on towards the goal and works out what is seen from there. */
  step(wide, high, dt) {
    [this.wide, this.high] = [wide, high];
    const { goal, now } = this;
    const k = 1 - Math.exp(-dt * EASE);
    for (const name in goal) now[name] = nearer(now[name], goal[name], k);
    this.level = nearer(this.level, this.height(now.x, now.y), k);
    this.trembles = Math.max(0, this.trembles - dt / TREMBLES);
    this.time += dt;
    this.aim();
  }

  /** The picture shakes for a moment, so strongly, from 0 to 1. Not for whoever asked for less motion. */
  tremble(strong) {
    if (!globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches) this.trembles = Math.max(this.trembles, strong);
  }

  aim() {
    const { x, y, turn, tilt, far } = this.now;
    const flat = Math.cos(tilt);
    this.back = [flat * Math.sin(turn), Math.sin(tilt), flat * Math.cos(turn)];
    const off = 0.008 * far * this.trembles * this.trembles;
    const middle = [x + off * Math.sin(this.time * 61), this.level + 0.2 + 0.6 * off * Math.sin(this.time * 47), y + off * Math.sin(this.time * 53)];
    this.eye = middle.map((c, k) => c + this.back[k] * far);
    const lens = perspective(HALF, this.wide / this.high, far * 0.1, far * 3 + 90);
    this.view = multiply(lens, look(this.eye, this.back.map((c) => -c)));
  }

  /** How high things lie at a point: on the ground, or where the island is cut. */
  height(x, y) {
    return this.stack?.on ? this.stack.at(x, y) : this.land.at(x, y);
  }

  /** The size of a pixel at a distance of 1. */
  get pixel() {
    return (2 * HALF) / this.high;
  }

  /** World to screen, and how far off that is. */
  screen(x, height, y) {
    const [a, b, far] = project(this.view, x, height, y);
    return [((a + 1) / 2) * this.wide, ((1 - b) / 2) * this.high, far];
  }

  /** Whether the eye is so far off that small things would only be specks. */
  get distant() {
    return this.now.far > FAR_OFF;
  }

  /** Whether something that stands there could show, or its shadow. Errs on the side of yes. */
  sees(x, y) {
    if (this.stack?.cuts(this.land.tile(x, y))) return false; // it was lifted off with the hill
    return this.shows(x, this.land.at(x, y), y, BESIDE);
  }

  /** Whether something at a point that reaches so many tiles to all sides could show. */
  shows(x, height, y, reach) {
    const [a, b, far] = project(this.view, x, height, y);
    const margin = (2 * reach) / (Math.max(far, 1) * this.pixel);
    return far > 0 && Math.abs(a) < 1 + margin / this.wide && Math.abs(b) < 1 + margin / this.high;
  }

  /** The tile whose ground shows at a point of the screen. */
  tileAt(sx, sy) {
    // Down along the line of sight, from above the highest block, to the first that is in the way.
    const { land } = this;
    const highest = land.tops.reduce((a, b) => Math.max(a, b), 0);
    const [from, to] = [highest + 0.01, this.stack?.on ? -4 : -1].map((high) => [...this.under(sx, sy, high), high]);
    const steps = Math.ceil(16 * Math.hypot(to[0] - from[0], to[1] - from[1])) + 1;
    for (let k = 0; k <= steps; k++) {
      const [x, y, high] = from.map((v, c) => v + ((to[c] - v) * k) / steps);
      const t = land.tile(x, y);
      if (high <= Math.max(this.height(x, y), this.stack?.on ? -9 : land.waters[t])) return t;
    }
    return land.tile(...from);
  }

  /** The point of the world under a point of the screen, on a level: that of the one in the middle, if none is given. */
  under(sx, sy, level = this.level) {
    const { turn, tilt } = this.now;
    const across = (sx - this.wide / 2) * this.pixel;
    const up = (this.high / 2 - sy) * this.pixel;
    const flat = -Math.cos(tilt) - up * Math.sin(tilt);
    const down = Math.max(0.05, Math.sin(tilt) - up * Math.cos(tilt));
    const [sin, cos] = [Math.sin(turn), Math.cos(turn)];
    const far = (this.eye[1] - level) / down;
    const x = this.eye[0] + (sin * flat + cos * across) * far;
    return [x, this.eye[2] + (cos * flat - sin * across) * far];
  }

  /** The world goes with the finger. */
  pan([fromX, fromY], [toX, toY]) {
    const [a, b] = [this.under(fromX, fromY), this.under(toX, toY)];
    for (const view of [this.goal, this.now]) {
      view.x = clamp(view.x + a[0] - b[0], 0, this.land.width);
      view.y = clamp(view.y + a[1] - b[1], 0, this.land.height);
    }
    this.aim();
  }

  /** Comes closer by a factor; what lies under the point given stays there. */
  zoom(factor, sx, sy) {
    const { goal } = this;
    const [x, y] = this.under(sx, sy);
    const far = clamp(goal.far / factor, this.span(CLOSEST), this.farthest);
    const k = far / goal.far;
    this.fly({ x: x + (goal.x - x) * k, y: y + (goal.y - y) * k, far });
  }

  turn(around, over) {
    const { goal } = this;
    this.fly({ turn: goal.turn + around, tilt: goal.tilt + over });
  }

  /** Sets out for a new view. What is not given stays as it is. */
  fly(view) {
    const goal = Object.assign(this.goal, view);
    goal.x = clamp(goal.x, 0, this.land.width);
    goal.y = clamp(goal.y, 0, this.land.height);
    goal.tilt = clamp(goal.tilt, LOWEST, HIGHEST);
    const around = 2 * Math.PI; // the short way round
    this.now.turn += Math.round((goal.turn - this.now.turn) / around) * around;
  }
}
