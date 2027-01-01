// The clock of the page: how fast the ticks go by, and when the next look at the island is due. The island is
// lived ahead. Where it can't live as fast as it should, the clock goes as fast as the island does.

const LOOKS = 30; // at the island in a second, at most
const FEWER = 14; // where the page has all it can do to draw them
const SPARE = 1.15; // times as fast as the island lives, the clock tries to go, so that no look has to wait
const LATELY = 0.2; // how much a look weighs in how fast the island lives
const COUNTS = 1; // seconds over which it counts how fast it really goes
const SETTLES = 0.5; // seconds before that, after a change

export class Pulse {
  constructor(engine) {
    this.engine = engine;
    this.stop();
  }

  /** Forgets how far it was. Call for every new island. */
  stop() {
    Object.assign(this, { at: 0, span: 0, over: false, can: Infinity });
    this.count(null);
  }

  /** Begins to count anew how fast it really goes: ticks a second, or null while nobody knows. */
  count(real) {
    Object.assign(this, { real, lived: 0, passed: real === null ? -SETTLES : 0 });
  }

  /**
   * Goes on by dt seconds, at so many ticks a second. `about` is what a look needs to know besides, and `look` is
   * called when the time of one has come. Returns how far the clock is from the last look but one to the last.
   */
  go(dt, speed, about, look) {
    if (speed !== this.speed) this.count(null);
    this.speed = speed;
    const { engine } = this;
    const looks = this.late ? FEWER : LOOKS;
    const ticks = Math.max(1, Math.round(speed / looks));
    // What was still lived ahead for a faster clock goes by at the pace of that one.
    const pace = Math.max(Math.min(speed, this.can * SPARE), this.span > ticks ? this.span * looks : 0);
    this.at += dt * pace;
    this.passed += dt;
    while (this.at >= this.span && engine.ahead.length && !this.over) {
      this.at -= this.span;
      const { lived, took, alive } = engine.take();
      const can = (1000 * lived) / took;
      this.can = this.can === Infinity ? can : this.can + (can - this.can) * LATELY;
      this.span = lived;
      if (this.passed > 0) this.lived += lived;
      this.over = !alive;
      look();
    }
    this.at = Math.min(this.at, this.span + dt * pace); // never a debt of more than one picture
    if (this.passed > COUNTS) this.count(this.lived / this.passed);
    while (engine.asked < engine.most && !this.over) engine.order(ticks, about);
    return this.span ? Math.min(1, this.at / this.span) : 1;
  }
}
