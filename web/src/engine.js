// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 64;
export const MEMORY = 16;
const PLACES = 28; // the tile underfoot, twenty-six where it could go, and what it is at already
export const PLACE = 145; // numbers a brain gets about one place
export const SELF = 115; // numbers it gets about its own body
export const GOALS = 58; // what it can set out to do
const CLAIM = ["group", "how", "rival", "part", "family", "postat", "posted", "post"]; // what is known of a block of land

/** One time that a brain was asked, layer by layer: name and how many numbers. */
const THOUGHT = [
  ["said", 4], // the goal, the place it is about, whether that is what it was at already, and the tick
  ["probs", GOALS + 1], // how likely each goal was, and to go on
  ["places", PLACES * PLACE],
  ["me", SELF],
  ["hidden", PLACES * HIDDEN],
  ["memoryBefore", MEMORY],
  ["memory", MEMORY],
];

/** Its connections, table by table: name, rows, columns. */
const TABLES = [
  ["senses", PLACE + SELF + MEMORY, HIDDEN],
  ["memory", HIDDEN, MEMORY],
  ["keep", 1, MEMORY],
  ["goals", GOALS, HIDDEN + 1], // the last is what it is given to anyway
];

/** The way in and out of the compiled world. It uses nothing from around it, so that a worker can have its text. */
export class Door {
  static TYPES = {
    "1,1": Int8Array,
    "1,0": Uint8Array,
    "2,0": Uint16Array,
    "4,1": Int32Array,
    "4,0": Uint32Array,
    "8,1": BigInt64Array,
    "4,2": Float32Array,
    "8,2": Float64Array,
  };

  static async load(bytes) {
    const { instance } = await WebAssembly.instantiate(bytes, {});
    return new this(instance.exports);
  }

  constructor(calls) {
    this.calls = calls;
    this.names = {};
  }

  /** The list the engine last pointed at, in place. Valid until the next call that may allocate. */
  answer() {
    const memory = this.calls.memory;
    const [at, n, size, kind] = new Uint32Array(memory.buffer, this.calls.answer(), 4);
    return new Door.TYPES[`${size},${kind}`](memory.buffer, at, n);
  }

  /** Lends a list to the engine for one call. */
  lend(numbers, use) {
    const { take, give_back, memory } = this.calls;
    const at = take(numbers.byteLength);
    new numbers.constructor(memory.buffer, at, numbers.length).set(numbers);
    const result = use(at);
    give_back(at, numbers.byteLength);
    return result;
  }

  /** Begins a square island where about so many people land, all with much the same brain. `untrained`: 0 for
   * nobody, 1 for every other band and 2 for all has brains that never learned anything. */
  begin({ size, people, seed, sizes, untrained = 0, chain, passes }, brain) {
    if (chain !== undefined) this.calls.chain(chain);
    if (passes !== undefined) this.calls.passes(passes);
    this.lend(brain, (at) => this.calls.begin(size, people, seed, at, untrained));
    sizes?.forEach(([across, deep], what) => this.calls.resize(what, across, deep));
  }

  /** Begins an island that a teacher has had. Returns the tick up to which its story is to be told again. */
  beginStory({ story, brains }) {
    const open = (at, b) => this.calls.open_story(at, story.length, b, brains.length);
    return this.lend(story, (at) => this.lend(brains, (b) => open(at, b)));
  }

  /** Goes on with an island that was kept: the whole memory of this same engine as it was then. See squeeze.js. */
  beginKept({ words, skip, many, far, fresh }) {
    const { memory } = this.calls;
    memory.grow(Math.max(0, Math.ceil((4 * words - memory.buffer.byteLength) / 65536)));
    const w = new Uint32Array(memory.buffer);
    const reads = (row) => {
      let at = 0;
      return () => {
        let [n, by, b] = [0, 1, 128];
        for (; b > 127; by *= 128) n += ((b = row[at++]) & 127) * by;
        return n;
      };
    };
    const [skips, takes, backs] = [skip, many, far].map(reads);
    for (let i = 0, from = 0, back = 0; i < words; ) {
      const n = skips();
      w.set(fresh.subarray(from, from + n), i);
      [i, from] = [i + n, from + n];
      const end = i + takes();
      back = backs() || back;
      // What overlaps itself goes word by word: it is a few words again and again.
      if (i + back >= end) w.copyWithin(i, i - back, end - back);
      else for (let k = i; k < end; k++) w[k] = w[k - back];
      i = end;
    }
    w.fill(0, words);
    this.names = {};
  }

  /** Runs the world; returns how many are alive. */
  tick(times = 1) {
    return this.calls.tick(times);
  }

  /** One list of the world by its name in the engine, or undefined where this world has none. */
  find(name) {
    let place = this.names[name];
    if (!place) {
      const bytes = new TextEncoder().encode(name);
      const at = this.calls.take(bytes.length);
      new Uint8Array(this.calls.memory.buffer, at, bytes.length).set(bytes);
      place = this.names[name] = [at, bytes.length];
    }
    return this.calls.column(...place) ? this.answer().slice() : undefined;
  }

  /** The places in a list that hold more than nothing, or undefined where this world has no such list. */
  filled(name) {
    const list = this.find(name);
    if (!list) return undefined;
    let count = 0;
    for (let t = 0; t < list.length; t++) if (list[t] > 0) count++;
    const places = new Uint32Array(count);
    for (let t = 0, k = 0; k < count; t++) if (list[t] > 0) places[k++] = t;
    return places;
  }

  /** Shapes tile t from outside: see SHAPES in shaping.js. Tells whether the rules of the island allowed it, and
   * how many of the 4 by 4 patches of that tile are firm now. */
  shape(what, t) {
    return { done: this.calls.shape(what, t) > 0, firm: this.calls.firm(t) };
  }

  /** What the engine answers to one of its calls, or null. */
  ask(call, ...about) {
    return this.calls[call](...about) ? this.answer().slice() : null;
  }
}

/** The same, with what it answers put into words. */
export class Engine extends Door {
  /** One list of the world by its name in the engine. */
  get(name) {
    const found = this.find(name);
    if (!found) throw new Error(`a world has no ${name}`);
    return found;
  }

  /** Who belongs together: a group and a family for each row of people, or -1. And for each block of 4 by 4
   * tiles the group that has the most of it and how much, from 0 to 1, the same of its rival, the family
   * with the largest part, and the post there: its tile, whose it is and how plain. */
  territory(all = this.ask("territory")) {
    const [n, blocks] = [all[0], (all.length - 1 - 2 * all[0]) / CLAIM.length];
    const of = (k) => Float32Array.from({ length: blocks }, (_, b) => all[1 + 2 * n + b * CLAIM.length + k]);
    const claims = Object.fromEntries(CLAIM.map((name, k) => [name, of(k)]));
    return { people: all.subarray(1, 1 + n), families: all.subarray(1 + n, 1 + 2 * n), ...claims };
  }

  /** The tile each forager is walking to, or -1. */
  goals() {
    return this.ask("goals");
  }

  /** What happened between people since the last call: [kind, who, whom, tile], see EVENTS in names.js. */
  events() {
    const all = this.ask("events");
    return Array.from({ length: all.length / 4 }, (_, k) => Array.from(all.subarray(k * 4, k * 4 + 4)));
  }

  /** What went through one brain when it was last asked, by the names of THOUGHT. */
  thought(i) {
    const all = this.ask("thought", i);
    if (!all) return null;
    const out = {};
    let at = 0;
    for (const [name, n] of THOUGHT) out[name] = all.subarray(at, (at += n));
    return out;
  }

  /** Its connections as they are now, by the names of TABLES, each a row-by-row list. */
  weights(i) {
    const all = this.ask("wires", i);
    if (!all) return null;
    const out = {};
    let at = 0;
    for (const [name, rows, columns] of TABLES) out[name] = all.subarray(at, (at += rows * columns));
    return out;
  }
}
