// Trains a brain in the background with the same compiled engine as a computer uses, on as many cores as there
// are. What the teachers do among themselves is in teacher.js; this side hires them, hears of every round, and
// goes on without one that is lost.

import { teacher } from "./teacher.js";

const ENOUGH = 48_000; // decisions in a round
const LOOKS = 4; // times that each is looked at
const DRIFT = 0.1; // how different choices may become in a round before learning from it stops
const SLICE = 25; // ticks that an island lives on at a time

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
function onThePage(hear) {
  const port = { postMessage: (data) => hear({ data }) };
  teacher(port, () => new Promise((go) => setTimeout(go, 8)));
  return {
    postMessage: (data) => setTimeout(() => port.onmessage?.({ data })),
    terminate: () => (port.postMessage = port.onmessage = () => new Promise(() => {})),
  };
}

export class School {
  /** `on` hears `ends(round)` after every round, with { state, decided, lived, deaths, ended, empty, landed, left, kept, took, time }. */
  constructor(wasm, on, cores = navigator.hardwareConcurrency || 2) {
    Object.assign(this, { wasm, on, count: Math.min(8, Math.max(1, cores - 1)), teachers: [] });
  }

  get open() {
    return this.teachers.length > 0;
  }

  /** `from`: nothing for an untrained brain, the genes of one, or the state of an earlier school. */
  begin({ from = new Float32Array(1), seed = Math.floor(Math.random() * 1e9), islands = 16, winters = 0.3 } = {}) {
    this.close();
    Object.assign(this, { ways: { seed, islands, winters }, state: from });
    this.hire(this.count);
  }

  hire(count) {
    this.ready = 0;
    const { seed, islands, winters } = this.ways;
    try {
      if (!count) throw new Error("no workers");
      const url = URL.createObjectURL(new Blob([`(${teacher})(self, ${breathe})`], { type: "text/javascript" }));
      this.teachers = Array.from({ length: count }, (_, k) => {
        const worker = new Worker(url);
        worker.onmessage = (e) => this.hear(k, e.data);
        worker.onerror = () => this.lose(k);
        return worker;
      });
    } catch {
      count = 1;
      this.teachers = [onThePage((e) => this.hear(0, e.data))];
      this.alone = true;
    }
    const upTo = (k) => Math.floor((k * Math.max(islands, count)) / count);
    this.teachers.forEach((t, k) => {
      const open = { wasm: this.wasm, seed: seed + k * 7919, islands: this.alone ? 4 : upTo(k + 1) - upTo(k) };
      Object.assign(open, { from: this.state, winters, slice: this.alone ? 2 : SLICE });
      t.postMessage({ open: { ...open, enough: this.alone ? ENOUGH / 4 : ENOUGH, looks: LOOKS, drift: DRIFT } });
    });
  }

  hear(k, message) {
    if (!this.open) return;
    if (message.open && ++this.ready === this.teachers.length) this.meet();
    if (message.round) this.end(message);
  }

  /** Everyone is there. The first leads, and gets a line to each of the others. */
  meet() {
    const [lead, ...others] = this.teachers;
    const lines = others.map(() => new MessageChannel());
    others.forEach((o, k) => o.postMessage({ lead: lines[k].port1 }, [lines[k].port1]));
    const ports = lines.map((l) => l.port2);
    lead.postMessage({ meet: ports }, ports);
  }

  end({ round, state, ...rest }) {
    this.state = state;
    const [decided, , , lived, deaths, ended, empty, landed, left, kept] = round;
    this.on.ends({ state, decided, lived, deaths, ended, empty, landed, left, kept, ...rest });
  }

  close() {
    this.teachers.forEach((t) => t.terminate());
    this.teachers = [];
  }
}
