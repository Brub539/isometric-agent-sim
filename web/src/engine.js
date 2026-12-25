// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 32;
export const MEMORY = 16;
export const OUT = 10; // acts that are not steps
export const PLACE = 36; // numbers a brain gets about one place
export const PLACES = 9; // the tile underfoot and the eight around it
export const SELF = 32; // numbers it gets about its own body
const ACTIONS = 18;

/** One tick of a brain, layer by layer: name and how many numbers. */
const THOUGHT = [
  ["said", 1],
  ["probs", ACTIONS],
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

  /** Begins a square island. Its founders all have this brain, each with some changes of its own. */
  begin({ size, founders, seed }, brain) {
    this.lend(brain, (at) => this.calls.begin(size, founders, seed, at));
    this.width = this.height = size;
  }

  /** Gives everyone this brain, and keeps at least so many alive. With 0 they are on their own again. */
  share(brain, least) {
    this.lend(brain, (at) => this.calls.share(at, least));
  }

  /** Runs the world; returns how many are alive. */
  tick(times = 1) {
    return this.calls.tick(times);
  }

  /** One list of the world by its name in the engine. */
  get(name) {
    let place = this.names[name];
    if (!place) {
      const bytes = new TextEncoder().encode(name);
      const at = this.calls.take(bytes.length);
      new Uint8Array(this.calls.memory.buffer, at, bytes.length).set(bytes);
      place = this.names[name] = [at, bytes.length];
    }
    if (!this.calls.column(...place)) throw new Error(`a world has no ${name}`);
    return this.answer();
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
