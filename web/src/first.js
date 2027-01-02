// The first minutes of whoever plays. Nothing is explained: somebody does something, one line says what, and there is one
// button. Everything else comes after it, one by one. What is praised here does nothing at once, and nobody says it does: it
// is counted, and what comes of it is up to the stop in the evening.

import { person } from "./calling.js";
import { el } from "./dom.js";
import { ADULT, DAY, EVENTS, GOALS, doing } from "./names.js";

/** What one can praise, by the deeds of the engine's praise: what it is called, and which goals it takes in. */
export const DEEDS = {
  build: ["Building homes", "Build a home", "Raise a wall", "Set stone"],
  till: ["Field work", "Tend plants"],
  eat: ["Finding food", "Gather food"],
  give: ["Giving", "Feed someone"],
  hunt: ["Hunting", "Hunt"],
  warmth: ["Keeping warm", "Light a fire", "Firewood"],
  children: ["Having children", "Court"],
};
/** By the goals of the engine: which deed that is, if it is one. */
export const OF_GOAL = new Map(Object.entries(DEEDS).flatMap(([deed, [, ...goals]]) => goals.map((goal) => [GOALS.findIndex(([name]) => name === goal), deed])));
const BAD = { struck: "hits somebody", stole: "steals food", robbed: "robs somebody" };
const SETTLES = 1.6; // seconds before the first one is pointed at
const LASTS = 1.8; // seconds for which one still looks at them then
const LONG = 14; // and after which one is shown somebody else
const LOOKS = { praise: 3.2, blame: 2.3 }; // tiles across the screen around them
const QUIET = 50; // seconds after the first praise, after which nobody waits for a blow any more
const EVENING = 0.58 * DAY; // ticks of the day: about 20:00

export class First {
  /**
   * `box`: says, judge. `act`: now(), lands(i) is where somebody stands, place(i), far(i), go(x, y, tiles) to follow whoever has the ring, ring(row or -1),
   * appears, judged(deed, kind, row), free() whether nobody is being looked at closely,
   * evening() at the end.
   */
  constructor(box, act) {
    Object.assign(this, { box, act, on: true, time: 0, since: 0, step: "settles", who: null, praised: [], blamed: [], past: new Set() });
    box.judge.onclick = () => this.judge();
  }

  /** What happened since the last look: blows and thefts, of which one is shown once praise is known. */
  hear(events) {
    if (!this.on || this.step !== "free") return;
    const now = this.act.now();
    for (const [kind, who] of events) {
      const bad = BAD[EVENTS[kind]];
      const i = bad ? now.uid.indexOf(who) : -1;
      if (i >= 0 && now.energy[i] > 0) return this.point(i, `${person(who)} ${bad}.`, "blame", EVENTS[kind]);
    }
  }

  /** Somebody who is at something that can be praised, close to where one looks, and nobody twice. */
  find() {
    const now = this.act.now();
    let [best, least] = [-1, Infinity];
    for (let i = 0; i < now.energy.length; i++) {
      const deed = OF_GOAL.get(now.aim[i]);
      if (!(now.energy[i] > 0) || now.age[i] < ADULT || !deed || this.past.has(now.uid[i]) || now.asleep?.[i]) continue;
      // What one sees at a glance comes first, and then who is close.
      const score = Object.keys(DEEDS).indexOf(deed) * 6 + this.act.far(i) + (this.praised.includes(deed) ? 30 : 0);
      if (score < least) [best, least] = [i, score];
    }
    return best;
  }

  point(i, says, kind, deed) {
    const now = this.act.now();
    Object.assign(this, { who: { uid: now.uid[i], kind, deed }, step: "asks", since: this.time });
    this.past.add(now.uid[i]);
    this.act.appears.meet(kind);
    this.box.says.textContent = says;
    this.box.judge.replaceChildren(kind === "praise" ? "Praise" : "Blame");
    this.box.judge.className = kind;
    this.box.says.hidden = this.box.judge.hidden = false;
    this.act.go(...this.act.place(i), LOOKS[kind]);
  }

  judge() {
    if (this.step !== "asks") return;
    const { uid, kind, deed } = this.who;
    const now = this.act.now();
    (kind === "praise" ? this.praised : this.blamed).push(deed);
    this.box.says.hidden = this.box.judge.hidden = true;
    this.act.judged(deed, kind, now.uid.indexOf(uid));
    Object.assign(this, { step: "answers", since: this.time });
    this.judged ??= this.time;
  }

  rest() {
    this.box.says.hidden = this.box.judge.hidden = true;
    this.act.ring(-1);
    Object.assign(this, { step: this.judged === undefined ? "settles" : "free", since: this.time, who: null });
  }

  /** Called before each picture. */
  look(dt) {
    if (!this.on) return;
    this.time += dt;
    const now = this.act.now();
    const waited = this.time - this.since;
    if (now.tick % DAY > EVENING) this.act.appears.meet("clock");
    // Whoever looks at somebody by themselves is left alone.
    if (!this.act.free()) return void (this.who && this.rest());
    if (this.who && this.step !== "free") {
      const i = now.uid.indexOf(this.who.uid);
      if (i < 0 || now.energy[i] <= 0) return this.rest();
      this.act.ring(i);
    }
    if (this.step === "asks" && waited > LONG) return this.rest();
    if (this.step === "answers" && waited > LASTS) return this.rest();
    if (now.tick % DAY > EVENING + 40 && this.step !== "asks") return this.end();
    // A while of nothing but looking between two of them; after the first praise a blow gets the chance to be the next.
    const pause = this.step === "settles" ? SETTLES : this.blamed.length || this.time - this.judged > QUIET ? 7 : 22;
    if ((this.step !== "settles" && this.step !== "free") || waited < pause) return;
    const i = this.find();
    if (i >= 0) this.point(i, `${person(now.uid[i])} ${doing(now, i).replace(/^./, (c) => c.toLowerCase())}.`, "praise", OF_GOAL.get(now.aim[i]));
  }

  end() {
    this.on = false;
    this.box.says.hidden = this.box.judge.hidden = true;
    this.act.ring(-1);
    this.act.evening();
  }
}
