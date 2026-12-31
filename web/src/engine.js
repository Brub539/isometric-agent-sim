// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 64;
export const MEMORY = 16;
export const WAYS = 14; // places it can choose to go to
export const OUT = 19; // acts done on the spot, rest among them
const JOBS = 2; // and to put a load down on a tile near by, or to set it in as a pillar
export const PLACE = 82; // numbers a brain gets about one place
const PLACES = 1 + WAYS; // the tile underfoot, then where it could go
export const SELF = 78; // numbers it gets about its own body
const CLAIM = ["group", "how", "rival", "part", "family"]; // what is known of a block of land
const CHOICES = WAYS + OUT;

/** One tick of a brain, layer by layer: name and how many numbers. */
const THOUGHT = [
  ["said", 1],
  ["probs", CHOICES],
  ["places", PLACES * PLACE],
  ["me", SELF],
  ["hidden", PLACES * HIDDEN],
  ["memoryBefore", MEMORY],
  ["memory", MEMORY],
];

/** Its connections, table by table: name, rows, columns. */
const TABLES = [
  ["senses", PLACE + SELF + MEMORY, HIDDEN],
  ["acts", HIDDEN, OUT],
  ["actBias", 1, OUT],
  ["step", 1, HIDDEN],
  ["memory", HIDDEN, MEMORY],
  ["keep", 1, MEMORY],
  ["jobs", JOBS, HIDDEN],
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

  /** Begins a square island where about so many people land, all with much the same brain. */
  begin({ size, people, seed }, brain) {
    this.lend(brain, (at) => this.calls.begin(size, people, seed, at));
  }

  /** Begins an island that a teacher has had. Returns the tick up to which its story is to be told again. */
  beginStory({ story, brains }) {
    const open = (at, b) => this.calls.open_story(at, story.length, b, brains.length);
    return this.lend(story, (at) => this.lend(brains, (b) => open(at, b)));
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
   * tiles the group that has the most of it and how much, from 0 to 1, the same of its rival, and the family
   * with the largest part. */
  territory() {
    const all = this.ask("territory");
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

  /** What went through one brain in the last tick, by the names of THOUGHT. */
  thought(i) {
    const all = this.ask("thought", i);
    if (!all) return null;
    const out = {};
    let at = 0;
    for (const [name, n] of THOUGHT) out[name] = all.subarray(at, (at += n));
    // All that can be done to walls near by counts as one choice, the last: whatever is left.
    out.probs = [...out.probs, Math.max(0, 1 - out.probs.reduce((a, b) => a + b))];
    out.said[0] = Math.min(out.said[0], CHOICES);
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
