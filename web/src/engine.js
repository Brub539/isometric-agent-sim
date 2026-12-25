// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 32;
export const MEMORY = 16;
export const WAYS = 12; // places it can choose to go to
export const OUT = 17; // acts done on the spot, rest among them
const JOBS = 1; // and to put a load down on a tile near by
export const PLACE = 69; // numbers a brain gets about one place
const PLACES = 1 + WAYS; // the tile underfoot, then where it could go
export const SELF = 69; // numbers it gets about its own body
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

const TYPES = {
  "1,1": Int8Array,
  "1,0": Uint8Array,
  "2,0": Uint16Array,
  "4,1": Int32Array,
  "4,0": Uint32Array,
  "8,1": BigInt64Array,
  "4,2": Float32Array,
  "8,2": Float64Array,
};

export class Engine {
  static async load(bytes) {
    const { instance } = await WebAssembly.instantiate(bytes, {});
    return new Engine(instance.exports);
  }

  constructor(calls) {
    this.calls = calls;
    this.names = {};
  }

  /** The list the engine last pointed at, in place. Valid until the next call that may allocate. */
  answer() {
    const memory = this.calls.memory;
    const [at, n, size, kind] = new Uint32Array(memory.buffer, this.calls.answer(), 4);
    return new TYPES[`${size},${kind}`](memory.buffer, at, n);
  }

  /** Lends a list to the engine for one call. */
  lend(numbers, use) {
    const { take, give_back, memory } = this.calls;
    const at = take(numbers.length * 4);
    new Float32Array(memory.buffer, at, numbers.length).set(numbers);
    use(at);
    give_back(at, numbers.length * 4);
  }

  /** Begins a square island where about so many people land, all with much the same brain. */
  begin({ size, people, seed }, brain) {
    this.lend(brain, (at) => this.calls.begin(size, people, seed, at, false));
    this.width = this.height = this.get("map.level").length ** 0.5;
  }

  /** Begins the first island of a batch just as the batch lives it: the same seed, the same story. */
  beginBatch({ seed, brain }) {
    this.lend(brain, (at) => this.calls.begin(0, 0, seed, at, true));
    this.width = this.height = this.get("map.level").length ** 0.5;
  }

  /** Runs the world; returns how many are alive. */
  tick(times = 1) {
    return this.calls.tick(times);
  }

  /** One list of the world by its name in the engine. */
  get(name) {
    const found = this.find(name);
    if (!found) throw new Error(`a world has no ${name}`);
    return found;
  }

  /** The same, or undefined where this world has none. */
  find(name) {
    let place = this.names[name];
    if (!place) {
      const bytes = new TextEncoder().encode(name);
      const at = this.calls.take(bytes.length);
      new Uint8Array(this.calls.memory.buffer, at, bytes.length).set(bytes);
      place = this.names[name] = [at, bytes.length];
    }
    return this.calls.column(...place) ? this.answer() : undefined;
  }

  /** Who belongs together (a group for each row of people, or -1), and for each block of 4 by 4 tiles
   * who holds it (-1 nobody, -2 several) and how fresh the signs there are. Measured from what people do. */
  territory() {
    if (!this.calls.territory?.()) return null;
    const all = this.answer().slice();
    const people = 1 + all[0];
    const blocks = (all.length - people) / 2;
    return { people: all.subarray(1, people), blocks: all.subarray(people, people + blocks), fresh: all.subarray(people + blocks) };
  }

  /** The tile each forager is walking to, or -1. */
  goals() {
    this.calls.goals();
    return this.answer();
  }

  /** Who belongs together: for each row the row of one of its group, or -1. */
  groups() {
    this.calls.groups();
    return this.answer().slice();
  }

  /** After groups(): for each block of land who holds it, the tile of its mark or -1, how plain that is, whose. */
  land() {
    this.calls.land();
    return this.answer().slice();
  }

  /** What happened between people since the last call: [kind, who, whom, tile], see EVENTS in names.js. */
  events() {
    this.calls.events();
    const all = this.answer();
    return Array.from({ length: all.length / 4 }, (_, k) => Array.from(all.subarray(k * 4, k * 4 + 4)));
  }

  /** What went through one brain in the last tick, by the names of THOUGHT. */
  thought(i) {
    if (!this.calls.thought(i)) return null;
    const all = this.answer().slice();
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
    if (!this.calls.wires(i)) return null;
    const all = this.answer().slice();
    const out = {};
    let at = 0;
    for (const [name, rows, columns] of TABLES) out[name] = all.subarray(at, (at += rows * columns));
    return out;
  }
}
