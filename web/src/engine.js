// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 32;
export const MEMORY = 16;
export const OUT = 16; // acts that are not steps
export const PLACE = 44; // numbers a brain gets about one place
export const PLACES = 9; // the tile underfoot and the eight around it
export const SELF = 48; // numbers it gets about its own body
const ACTIONS = 24;
const VALUE_HIDDEN = 16;
const DRIVES = 8;
const PULL = 48;
const PARTS = (1 << 22) - 1; // every part of the world switched on
const WHOLE = 1023; // every part of the brain switched on

/** One tick of a brain, layer by layer: name and how many numbers. */
const THOUGHT = [
  ["said", 5],
  ["probs", ACTIONS],
  ["places", PLACES * PLACE],
  ["me", SELF],
  ["hidden", PLACES * HIDDEN],
  ["judged", VALUE_HIDDEN],
  ["memoryBefore", MEMORY],
  ["memory", MEMORY],
];

/** Its connections, table by table: name, rows, columns. */
const TABLES = [
  ["senses", PLACE + SELF + MEMORY, HIDDEN],
  ["acts", HIDDEN, OUT],
  ["actBias", 1, OUT],
  ["step", 1, HIDDEN],
  ["stepBias", 1, 1],
  ["habit", PLACE + DRIVES, OUT],
  ["lure", DRIVES, PULL],
  ["critic", 2 * PLACE + SELF + MEMORY, VALUE_HIDDEN],
  ["worth", 1, VALUE_HIDDEN],
  ["worthBias", 1, 1],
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

  /** Begins an island. `genomes` holds the brains its founders are drawn from. */
  begin({ width, height, slots, food, regrow, animals, founders, rate, size, seed }, genomes) {
    const c = this.calls;
    const rows = genomes.length / c.genes_each();
    const land = [width, height, 0, slots, food, regrow, animals, PARTS, 0, 0, 0];
    const numbers = [...land, seed, founders, WHOLE, 1, rate, size];
    const a = c.take(numbers.length * 8);
    const b = c.take(genomes.length * 4);
    new Float64Array(c.memory.buffer, a, numbers.length).set(numbers);
    new Float32Array(c.memory.buffer, b, genomes.length).set(genomes);
    c.begin(a, b, rows);
    c.give_back(a, numbers.length * 8);
    c.give_back(b, genomes.length * 4);
    this.width = width;
    this.height = height;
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
    if (!this.calls.wires(i, false)) return null;
    const all = this.answer().slice();
    const out = {};
    let at = 0;
    for (const [name, rows, columns] of TABLES) out[name] = all.subarray(at, (at += rows * columns));
    return out;
  }
}
