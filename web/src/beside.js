// The island of the page lives beside the picture, in a worker of its own: neither waits for the other. It is
// lived ahead by a few looks, each all that the page needs to know after some ticks, and the page takes them one
// by one when their time has come.

import { onThePage } from "./alone.js";
import { Door, Engine } from "./engine.js";

const PATIENCE = 5000; // milliseconds in which a worker has to open the engine
/** Milliseconds that the island may live for one look, and looks that are asked for before their time. */
const BESIDE = { longest: 60, most: 3 };
const ALONE = { longest: 12, most: 1 }; // on the page's own thread, which has the picture to draw as well

/**
 * The other side. It runs from its own text, so it can use nothing from around it. It answers every message, in
 * their order; what only matters where it goes wrong is `lost`.
 *
 * open: { wasm, wants }                 see WANTS in world.js
 * begin: { how, brain }                 a new island, and a look at all of it
 * beginStory: told                      an island out of the training: its tick, and `until` which it was lived
 * beginKept: kept                       one that was kept as it was: see beginKept in engine.js, and a look at all of it. `by`: has chance go its own way from there
 * live: { ticks, longest, about, bare } so many ticks at most, and a look, or bare: only which tick it is
 * shape: { what, t, about }              somebody shapes the ground from outside: what came of it, and a look
 * build: { call, about }                 the same by any other call that answers whether it was done
 * keep: true                            the whole memory of the engine as it is, and at which tick
 * ask: about                            more calls: [name, ...arguments]
 */
function keeper(port, Door) {
  let [door, wants, told, alive] = [];
  const seen = {}; // the numbers that some lists wait for
  const asked = (about, into = {}) => {
    for (const call of about) into[call.join(" ")] = door.ask(...call);
    return into;
  };
  const look = (whole, about = []) => {
    const tick = door.find("tick")[0];
    const [lists, answers] = [{}, asked(about)];
    for (const { every, when, lists: names, calls, filled = [] } of wants) {
      const number = when && door.find(when)[0];
      if (!whole && when && seen[when] === number) continue;
      if (when) seen[when] = number;
      if (!whole && every > 1 && Math.floor(tick / every) === Math.floor(told / every)) continue;
      for (const name of names) lists[name] = door.find(name);
      asked(calls.map((name) => [name]), answers);
      for (const name of filled) answers[`filled ${name}`] = door.filled(name);
    }
    told = tick;
    return { tick, lists, answers };
  };
  const does = {
    async open({ wasm, wants: all }) {
      [door, wants] = [await Door.load(wasm), all];
      return { genes: door.calls.genes_each(), state: door.calls.state_each() };
    },
    begin({ how, brain }) {
      door.begin(how, brain);
      return look((alive = true));
    },
    beginKept(kept) {
      door.beginKept(kept);
      if (kept.by) door.calls.stir(kept.by);
      return look((alive = true));
    },
    beginStory(story) {
      alive = true;
      return { until: door.beginStory(story), tick: door.find("tick")[0] };
    },
    live({ ticks, longest, about, bare, whole }) {
      const begun = performance.now();
      let lived = 0;
      for (; alive && lived < ticks && performance.now() - begun < longest; lived++) alive = door.tick() > 0;
      if (whole) door.ask("events"); // of long ago
      const now = bare ? { tick: door.find("tick")[0] } : look(whole, about);
      return { ...now, lived, alive, took: performance.now() - begun };
    },
    shape: ({ what, t, about }) => ({ ...door.shape(what, t), ...look(true, about) }),
    build: ({ call: [name, ...rest], about }) => ({ done: door.calls[name](...rest) > 0, ...look(true, about) }),
    ask: (about) => ({ answers: asked(about) }),
    keep: () => ({ tick: door.find("tick")[0], memory: new Blob([door.calls.memory.buffer]) }),
  };
  let last = Promise.resolve();
  port.onmessage = ({ data }) => {
    const [[what, how]] = Object.entries(data);
    last = last
      .then(() => does[what](how))
      .then((answer) => {
        const all = [...Object.values(answer.lists ?? {}), ...Object.values(answer.answers ?? {})];
        port.postMessage(answer, all.flatMap((list) => (list ? [list.buffer] : [])));
      })
      .catch((error) => port.postMessage({ lost: String(error) }));
  };
}

/** The engine as the rest of the page knows it. All it tells is as in the look that was taken last. */
export class Beside extends Engine {
  /** `lost(why)` is called if the worker is gone, and the island with it. After that it lives on the page. */
  static async open(wasm, wants, lost) {
    const engine = new Beside(null);
    Object.assign(engine, { wasm, wants, lost, waits: [], ahead: [], asked: 0, island: 0, seen: null });
    try {
      await engine.hire(false);
    } catch {
      await engine.hire(true);
    }
    return engine;
  }

  /** Opens the engine beside the page, or alone on it. */
  async hire(alone) {
    this.fire();
    Object.assign(this, alone ? ALONE : BESIDE);
    if (alone) this.worker = onThePage((port) => keeper(port, Door));
    else {
      this.url = URL.createObjectURL(new Blob([`${Door}\n(${keeper})(self, Door)`], { type: "text/javascript" }));
      this.worker = new Worker(this.url);
    }
    this.worker.onmessage = ({ data }) => (data.lost ? this.fail(data.lost) : this.waits.shift()?.go(data));
    this.worker.onerror = (e) => {
      e.preventDefault?.();
      this.fail(e.message);
    };
    const late = setTimeout(() => this.fail("no answer"), PATIENCE);
    try {
      Object.assign(this, await this.say({ open: { wasm: this.wasm, wants: this.wants } }));
      this.opened = true;
    } finally {
      clearTimeout(late);
    }
  }

  /** Nothing more will be heard of the worker there is. */
  fire() {
    this.worker?.terminate();
    if (this.url) URL.revokeObjectURL(this.url);
    Object.assign(this, { worker: null, url: null, opened: false, ahead: [], asked: 0, waits: [] });
  }

  async fail(why) {
    const { opened, waits } = this;
    this.fire();
    this.island++;
    if (!opened) return waits.forEach(({ no }) => no(new Error(why)));
    waits.forEach(({ go }) => go({}));
    await this.hire(true);
    this.lost(why);
  }

  say(message) {
    return new Promise((go, no) => {
      this.waits.push({ go, no });
      this.worker.postMessage(message);
    });
  }

  /** Whether this was the last island that was asked for. The page may then look at it. */
  begin(how, brain) {
    return this.start({ begin: { how, brain } });
  }

  /** The same for an island that lives already. */
  beginKept(kept) {
    return this.start({ beginKept: kept });
  }

  async start(message) {
    const island = this.leave();
    const look = await this.say(message);
    if (island !== this.island) return false;
    this.seen = look;
    return true;
  }

  /** The same for one that a teacher has had. It is lived again up to where it was; `tells` hears how far it is. */
  async beginStory(told, tells) {
    const island = this.leave();
    let { until, tick } = await this.say({ beginStory: told });
    for (; tick < until && island === this.island; tells(tick / until)) {
      ({ tick } = await this.say({ live: { ticks: until - tick, longest: 3 * this.longest, bare: true } }));
    }
    if (island !== this.island) return false;
    const look = await this.say({ live: { ticks: 0, longest: 0, whole: true } });
    if (island !== this.island) return false;
    this.seen = look;
    return true;
  }

  /** What was asked of the last island does not matter any more. */
  leave() {
    Object.assign(this, { ahead: [], asked: 0 });
    return ++this.island;
  }

  /** Has the island live up to so many ticks more, and look then, with more calls that this look needs. */
  async order(ticks, about) {
    const { island } = this;
    this.asked++;
    const look = await this.say({ live: { ticks, longest: this.longest, about } });
    if (island === this.island) this.ahead.push(look);
  }

  /** The next look becomes the present. */
  take() {
    this.asked--;
    return (this.seen = this.ahead.shift());
  }

  /**
   * Shapes tile t: see `shape` in engine.js. What the island has lived ahead of the page goes by at once, so that
   * the page sees what comes of it. Null if there is another island by then.
   */
  shape(what, t, about) {
    return this.change({ shape: { what, t, about } });
  }

  /** The same for another call of the engine that changes something: [name, ...arguments]. */
  build(call, about) {
    return this.change({ build: { call, about } });
  }

  /** The island as it is, to go on with it another time: see run.js. */
  async keep() {
    const { island } = this;
    const kept = await this.say({ keep: true });
    return island === this.island && kept.memory ? kept : null;
  }

  async change(message) {
    const { island } = this;
    const { done, firm, ...look } = await this.say(message);
    if (island !== this.island) return null;
    const past = this.ahead.map(({ answers }) => answers.events);
    look.answers.events = Float32Array.from([...past, look.answers.events].flatMap((list) => [...(list ?? [])]));
    this.asked -= this.ahead.length;
    Object.assign(this, { ahead: [], seen: look });
    return { done, firm };
  }

  /** Asks something about the island where it is by now. */
  async more(...about) {
    const { island } = this;
    const { answers } = await this.say({ ask: about });
    if (island !== this.island) return false;
    this.seen = { ...this.seen, answers: { ...this.seen.answers, ...answers } };
    return true;
  }

  find(name) {
    return this.seen.lists[name];
  }

  filled(name) {
    return this.seen.answers[`filled ${name}`];
  }

  ask(...call) {
    return this.seen.answers[call.join(" ")] ?? null;
  }
}
