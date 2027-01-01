// Work that may wait a little: painting the ground, planting the trees anew, drawing the small map. However fast
// the clock runs, each is done only so often, and the long ones a few milliseconds in each frame, or the picture
// would stumble.

const SLICE = 3; // milliseconds of a frame for a long one
const ENOUGH = 4096; // tiles after which a long one looks at the clock

export class Chores {
  constructor() {
    Object.assign(this, { time: 0, busy: false, last: new Map(), long: null });
  }

  /** Call at the start of a frame, with the seconds since the last. */
  step(dt) {
    this.time += dt;
    this.busy = false;
    const until = performance.now() + SLICE;
    do if (this.long?.next().done) this.long = null;
    while (this.long && performance.now() < until);
  }

  /** Whether it is the turn of a short one, so many seconds at least after its last. Only one has it in a frame. */
  turn(name, rest) {
    if (this.busy || this.time - (this.last.get(name) ?? -Infinity) < rest) return false;
    this.last.set(name, this.time);
    return (this.busy = true);
  }

  /** The same for a long one: `work` begins it, and it goes on in the next frames. Only one is at work at a time. */
  begin(name, rest, work) {
    if (this.long || this.time - (this.last.get(name) ?? -Infinity) < rest) return false;
    this.last.set(name, this.time);
    this.long = work();
    return true;
  }
}

/** All of a long one at once. */
export function finish(work) {
  while (!work.next().done);
}

/** Whether a long one that has come to tile t should look at the clock. */
export const pauses = (t) => t % ENOUGH === ENOUGH - 1;
