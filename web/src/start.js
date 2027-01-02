// The start screen: the island that rose out of the sea while the page came in (rise.js) turns into the living one, and the eye
// goes down to the first people who landed on it. From there one plays, or only watches.

/** Where people sit together: the fire that most are close to, or the one of them who has most company. */
export function hearth(now, land) {
  const alive = [...now.energy.keys()].filter((i) => now.energy[i] > 0);
  const fires = [...now.fire.keys()].filter((t) => now.fire[t] > 0).map((t) => land.place(t));
  const company = ([x, y]) => alive.filter((i) => Math.hypot(now.px[i] - x, now.py[i] - y) < 5).length;
  const places = fires.length ? fires : alive.map((i) => [now.px[i], now.py[i]]);
  return places.reduce((best, place) => (company(place) > company(best) ? place : best), places[0] ?? [land.width / 2, land.height / 2]);
}

/** The island one begins on, and where its people land: what the eye sees of all of it, as rise.js draws it, and of them. */
export const FIRST = { seed: 4, people: 16, size: 256, ahead: 110 };
const TURN = (5 * Math.PI) / 4;
const ALL = { x: FIRST.size / 2, y: FIRST.size / 2, span: 0.93 * FIRST.size, turn: TURN, tilt: 0.95 };
export const THEM = { span: 5, turn: TURN + 1.05, tilt: 0.33 }; // with the sea behind them
const DIVES = 3.6; // seconds that the eye takes to get there
const DRIFT = [0.07, 0.11]; // radians by which it goes to and fro then, and how fast
const SOFT = 0.9; // seconds in which the drawn island makes way for the living one
const BACK = 1; // seconds for which one sees the island who comes back to a game
const calm = () => globalThis.matchMedia?.("(prefers-reduced-motion: reduce)").matches;
const eased = (t) => (t < 0.5 ? 4 * t ** 3 : 1 - (2 - 2 * t) ** 3 / 2);

export class Start {
  /** `box`: the start screen. `act`: play() and watch(), which may take a while, and says by itself when it is done. `back`: for whoever has been here. */
  constructor(box, act) {
    Object.assign(this, { box, act, on: true, time: null });
    const part = (name) => box.querySelector(name);
    [this.plays, this.watches] = ["#play-it", "#watch-it"].map(part);
    this.plays.onclick = () => this.leave(() => act.play());
    this.watches.onclick = () => {
      this.watches.textContent = "One moment";
      this.plays.disabled = this.watches.disabled = true;
      act.watch().then(() => this.leave(() => {}));
    };
  }

  /** There is a living island now. `place`: where its people are. */
  ready(camera, place) {
    this.place = place;
    camera.farthest = Math.max(camera.farthest ?? 0, camera.span(ALL.span) * 1.2);
    globalThis.came?.(1);
    this.look(camera, 0);
  }

  /** The eye between all of the island, 0, and its people, 1. */
  look(camera, t) {
    const [x, y] = this.place;
    const mix = (a, b) => a + (b - a) * t;
    const far = camera.span(ALL.span) * (camera.span(THEM.span) / camera.span(ALL.span)) ** t;
    const sways = calm() ? 0 : DRIFT[0] * Math.sin(DRIFT[1] * Math.max(0, (this.time ?? 0) - DIVES));
    camera.leap({ x: mix(ALL.x, x), y: mix(ALL.y, y), far, turn: mix(ALL.turn, THEM.turn) + sways, tilt: mix(ALL.tilt, THEM.tilt) });
  }

  /** Called before each picture. */
  step(camera, dt) {
    if (!this.on || !this.place) return;
    // First the drawn island has to have come up.
    if (this.time === null) {
      if ((globalThis.rising?.shown ?? 1) < 0.995) return;
      this.time = calm() ? DIVES : 0;
      this.box.classList.add("here");
    }
    this.time += dt;
    if (this.back && this.time > SOFT + BACK) return this.leave(this.back);
    this.look(camera, eased(Math.min(1, Math.max(0, this.time - SOFT / 2) / DIVES)));
  }

  leave(then) {
    if (!this.on) return;
    this.on = false;
    this.box.classList.add("gone");
    document.body.classList.remove("starting");
    setTimeout(() => this.box.remove(), 600);
    then();
  }
}
