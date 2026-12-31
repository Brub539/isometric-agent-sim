// When the island lives its ticks. Living one and looking at what came of it are the two longest things that
// a picture can wait for, so each gets a picture of its own while the clock runs slowly enough: the next
// tick is lived ahead of time, half way there, and nobody sees it before its time has come.

const FRAME = 10; // milliseconds that all ticks of one picture may take
const HALFWAY = 0.5; // of the time between two ticks

export class Pulse {
  constructor() {
    this.stop();
  }

  /** Forgets what was lived ahead. Call for every new island. */
  stop() {
    Object.assign(this, { owed: 0, ahead: null, over: false });
  }

  /**
   * Goes on by so many ticks, or parts of one. `live` lives a tick and returns whether anyone is left, `look` is
   * called when its time has come. Returns how far the clock is on its way to the next one.
   */
  go(ticks, live, look) {
    this.owed += ticks;
    const start = performance.now();
    let looked = false;
    while (this.owed >= 1 && !this.over && performance.now() - start < FRAME) {
      this.over = !(this.ahead ?? live());
      this.ahead = null;
      this.owed -= 1;
      looked = true;
      look();
    }
    if (this.owed > 1) this.owed = 0; // too slow to keep up: never pile up a debt
    if (!looked && !this.over && this.owed >= HALFWAY) this.ahead ??= live();
    return this.owed;
  }
}
