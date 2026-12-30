// Trains a brain in the background with the same compiled engine as a computer uses, on as many cores as there
// are. What the teachers do among themselves is in teacher.js; this side hires them, hears of every round, and
// goes on with fewer when one is lost.

import { teacher } from "./teacher.js";

const ROUND = { enough: 12_000, looks: 4, part: 2_000, rate: 0.002, drift: 0.1, slice: 25 }; // decisions, times that each is looked at, how many one step of learning looks at, how large that step is, how different choices may become before learning from a round stops, ticks that an island lives on at a time
const ALONE = { ...ROUND, enough: 4_000, slice: 10 }; // on the page's own thread
const SILENT = 20_000; // milliseconds without a word after which somebody must be lost
const MOST = 8; // teachers
const TRIES = 12; // rounds after which the speed of so many teachers is known
const FASTER = 1.07; // more of them stay if they are so much faster
const EXAM = { ticks: 2400, islands: 8 }; // two years

/** Lets messages that wait have their turn. A timer is slower, but nothing can push in before it, so now and
 * then it is one. */
const breathe = `(() => {
  const { port1, port2 } = new MessageChannel();
  let [go, last] = [null, 0];
  port1.onmessage = () => go();
  return () => new Promise((then) => {
    const now = performance.now();
    if (now - last > 200) return void ((last = now), setTimeout(then));
    go = then;
    port2.postMessage(0);
  });
})()`;

/** The same thing without a worker, for pages that may not have any. It holds the page up a little. */
function onThePage() {
  const port = { postMessage: (data) => worker.onmessage({ data }) };
  teacher(port, () => new Promise((go) => setTimeout(go, 8)));
  const worker = {
    postMessage: (data) => setTimeout(() => port.onmessage?.({ data })),
    terminate: () => (port.postMessage = port.onmessage = () => {}),
  };
  return worker;
}

const finite = (numbers) => numbers.every(Number.isFinite);

/** Some engines, each in a worker. `hear(k, message)` hears all they say, `lost()` that one of them is gone. */
class Crew {
  constructor(wasm, count, hear, lost) {
    Object.assign(this, { hear, heard: performance.now() });
    try {
      if (!count) throw new Error("no more workers");
      this.url = URL.createObjectURL(new Blob([`(${teacher})(self, ${breathe})`], { type: "text/javascript" }));
      this.all = Array.from({ length: count }, () => new Worker(this.url));
    } catch {
      this.alone = true;
      this.all = [onThePage()];
    }
    this.all.forEach((worker, k) => {
      worker.onmessage = ({ data }) => {
        if (!data.glance) this.heard = performance.now(); // that they answer does not mean that they get on
        if (data.lost) this.gone(lost, data.lost);
        else this.hear?.(k, data);
      };
      worker.onerror = (e) => {
        e.preventDefault?.();
        this.gone(lost, e.message);
      };
      worker.postMessage({ open: { wasm } });
    });
    // While the phone is locked, nobody says anything and nobody is lost.
    this.awake = () => (this.heard = performance.now());
    document.addEventListener("visibilitychange", this.awake);
    this.watch = setInterval(() => {
      if (document.hidden || this.quiet) this.heard = performance.now();
      else if (performance.now() - this.heard > SILENT) this.gone(lost, `silent for ${SILENT / 1000} seconds`);
    }, 2000);
  }

  gone(lost, why) {
    if (!this.hear) return;
    this.dismiss();
    lost(String(why || "no reason given").slice(0, 120));
  }

  tell(message, k) {
    if (k === undefined) this.all.forEach((worker) => worker.postMessage(message));
    else this.all[k].postMessage(message);
  }

  dismiss() {
    this.hear = null;
    clearInterval(this.watch);
    document.removeEventListener("visibilitychange", this.awake);
    this.all.forEach((worker) => worker.terminate());
    if (this.url) URL.revokeObjectURL(this.url);
  }
}

export class School {
  /**
   * `on` hears `ends(round)` after every round, with { state, decided, lived, deaths, ended, empty, landed,
   * left, kept, took, time, teachers }, `glance(k, islands)`, `hired()` when there are new teachers
   * with new islands, and `trouble(left, why)` when that is because one was lost.
   */
  constructor(wasm, on, cores = navigator.hardwareConcurrency || 2) {
    Object.assign(this, { wasm, on, cores: Math.min(MOST, Math.max(1, cores)), crew: null, best: null });
  }

  get open() {
    return !!this.crew;
  }

  get teachers() {
    return this.crew?.all.length ?? 0;
  }

  /** `from`: nothing for an untrained brain, the genes of one, or the state of an earlier school. */
  begin({ from = new Float32Array(1), seed = Math.floor(Math.random() * 1e9), islands = 16, winters = 0.3, again = 0 } = {}) {
    this.close();
    this.wanted = null;
    Object.assign(this, { ways: { seed, islands, winters, again }, state: from, paused: false });
    this.hire(this.best ?? this.cores);
  }

  hire(count) {
    this.crew?.dismiss();
    [this.speeds, this.asked] = [[], {}];
    this.on.hired?.();
    const crew = new Crew(this.wasm, count, (k, message) => this.hear(k, message), (why) => this.lose(why));
    this.crew = crew;
    const { seed, islands, ...ways } = this.ways;
    const all = crew.all.length;
    const upTo = (k) => Math.floor((k * Math.max(crew.alone ? 4 : islands, all)) / all);
    const from = this.state;
    this.ready = 0;
    this.ways.seed += 104_729; // nobody has seen the islands of the next ones either
    if (this.paused) crew.quiet = true;
    crew.all.forEach((_, k) => {
      if (this.paused) crew.tell({ pause: true }, k);
      const teach = { ...ways, ...(crew.alone ? ALONE : ROUND), from, seed: seed + k * 7919, islands: upTo(k + 1) - upTo(k) };
      crew.tell({ teach }, k);
    });
  }

  /** One of them stopped, most likely for want of memory. What was learned until the last round is safe. */
  lose(why) {
    const fewer = this.crew.all.length - 1;
    this.best = Math.max(1, fewer);
    this.on.trouble?.(fewer, why);
    if (this.crew.alone) return this.close(); // nobody is left who could go on
    this.hire(fewer);
  }

  hear(k, message) {
    if (message.teach && ++this.ready === this.teachers) this.meet();
    if (message.round) this.end(message);
    if (message.glance) this.on.glance?.(k, message.glance);
    for (const kind of ["ground", "story", "answers"]) if (kind in message) this.asked[kind + k]?.shift()?.(message);
  }

  /** Everyone is there. The first leads, and gets a line to each of the others. */
  meet() {
    const [lead, ...others] = this.crew.all;
    const lines = others.map(() => new MessageChannel());
    others.forEach((o, k) => o.postMessage({ lead: lines[k].port1 }, [lines[k].port1]));
    const ports = lines.map((line) => line.port2);
    lead.postMessage({ meet: ports }, ports);
    if (this.wanted) this.answers(...this.wanted);
  }

  end({ round, state, took, ...rest }) {
    if (!finite(state)) return this.lose("the brain broke"); // never go on with a broken brain
    this.state = state;
    const [decided, , , lived, deaths, ended, empty, landed, left, kept] = round;
    const teachers = this.teachers;
    this.on.ends({ state, decided, lived, deaths, ended, empty, landed, left, kept, took, teachers, ...rest });
    this.tune(lived / took);
  }

  /** How many cores a phone really has it doesn't say, so try more teachers once and see. */
  tune(speed) {
    if (this.best || this.crew.alone || this.paused) return;
    this.speeds.push(speed);
    if (this.speeds.length < TRIES) return;
    const mean = this.speeds.slice(2).reduce((a, b) => a + b) / (TRIES - 2);
    const { tried, teachers } = this;
    if (tried && mean < tried.mean * FASTER) {
      this.best = tried.teachers;
      this.hire(this.best);
    } else if (teachers >= MOST) this.best = teachers;
    else {
      this.tried = { mean, teachers };
      this.hire(Math.min(MOST, teachers + 2));
    }
  }

  /** Asks teacher k for something. `go` hears the answer. */
  ask(k, kind, what, go) {
    if (!this.crew || this.ready < this.teachers) return;
    (this.asked[kind + k] ??= []).push(go);
    this.crew.tell({ [kind]: what }, k);
  }

  /** What the people of all teachers would do in some moments, with each of two brains, added up. */
  answers(brains, go) {
    this.wanted = [brains, go]; // asked again when others take over before all have answered
    if (this.ready < this.teachers) return;
    let left = this.teachers;
    const sum = [];
    const add = ({ answers }) => {
      answers.forEach((v, k) => (sum[k] = (sum[k] ?? 0) + v));
      if (--left) return;
      this.wanted = null;
      go(sum);
    };
    this.crew.all.forEach((_, k) => this.ask(k, "answers", brains, add));
  }

  glance() {
    if (this.ready === this.teachers) this.crew?.tell({ glance: true });
  }

  pause(on) {
    this.paused = on;
    if (!this.crew) return;
    this.crew.quiet = on;
    this.crew.tell({ pause: on });
  }

  close() {
    this.crew?.dismiss();
    this.crew = null;
  }
}

/**
 * Two brains on the same islands, which neither has seen: `on.seen({ island, side, ground, glance, lived })` as
 * they live, `on.over(result)` at the end, with { lived: [[of the first, of the second] for each island] } as a
 * share of what those who landed could have lived.
 */
export class Contest {
  constructor(wasm, brains, on, teachers = 2, seed = Math.floor(Math.random() * 1e9)) {
    this.lived = Array.from({ length: EXAM.islands }, () => []);
    const todo = this.lived.flatMap((_, island) => [0, 1].map((side) => ({ island, side })));
    this.left = todo.length;
    const next = (k) => {
      const key = todo.shift();
      if (key) this.crew.tell({ exam: { key, brain: brains[key.side], seed: seed + key.island, ticks: EXAM.ticks } }, k);
    };
    const landed = {};
    const hear = (k, message) => {
      if (message.open) next(k);
      if (!message.exam) return;
      const { island, side } = message.exam;
      if (message.glance) landed[island] ??= message.glance[2];
      if (!message.over) return on.seen({ island, side, ...message });
      this.lived[island][side] = message.lived / (landed[island] * EXAM.ticks);
      on.seen({ island, side, share: this.lived[island][side], ...message });
      next(k);
      if (--this.left) return;
      this.close();
      on.over(this.lived);
    };
    this.crew = new Crew(wasm, teachers, hear, () => on.lost());
  }

  close() {
    this.crew.dismiss();
  }
}
