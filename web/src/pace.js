// Keeps the picture smooth: draws fewer pixels while frames come late, and tries more again later.

const STEPS = [1, 0.85, 0.7, 0.55, 0.42]; // shares of full resolution
const LATE = 0.024; // seconds: a frame that takes this long is late
const SOME = 0.03; // how much each frame weighs in the mean
const RESTS = 1.5; // seconds after a change before the next one down
const PATIENCE = 12; // and before the next one up; doubled each time that fails

export class Pace {
  constructor() {
    Object.assign(this, { step: 0, mean: 1 / 60, since: 0, patience: PATIENCE });
  }

  /** Call once a frame with the seconds since the last. Returns the share of the resolution to use. */
  after(dt) {
    this.since += dt;
    this.mean += (Math.min(dt, 0.1) - this.mean) * SOME;
    if (this.mean > LATE && this.since > RESTS && this.step < STEPS.length - 1) {
      if (this.climbed) this.patience *= 2;
      this.go(1);
    } else if (this.mean < LATE * 0.8 && this.since > this.patience && this.step > 0) {
      this.go(-1);
    }
    /** Whether the page has all it can do. */
    this.late = this.step > 0 || this.mean > LATE * 0.85;
    return STEPS[this.step];
  }

  go(by) {
    Object.assign(this, { step: this.step + by, since: 0, mean: 1 / 60, climbed: by < 0 });
  }
}
