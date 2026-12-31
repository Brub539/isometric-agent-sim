// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 64;
export const MEMORY = 16;
export const WAYS = 14; // places it can choose to go to
export const OUT = 19; // acts done on the spot, rest among them
const JOBS = 2; // and to put a load down on a tile near by, or to set it in as a pillar
export const PLACE = 82; // numbers a brain gets about one place
const PLACES = 1 + WAYS; // the tile underfoot, then where it could go
export const SELF = 78; // numbers it gets about its own body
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
    this.lend(brain, (at) => this.calls.begin(size, people, seed, at));
    this.width = this.height = this.get("map.level").length ** 0.5;
  }

  /** Begins an island that a teacher has had. Returns the tick up to which its story is to be told again. */
  beginStory({ story, brains }) {
    const { take, give_back, memory, open_story } = this.calls;
    const at = take(story.length * 8);
    new Float64Array(memory.buffer, at, story.length).set(story);
    let until;
    this.lend(brains, (b) => (until = open_story(at, story.length, b, brains.length)));
    give_back(at, story.length * 8);
    this.width = this.height = this.get("map.level").length ** 0.5;
    return until;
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
    this.calls.territory();
    const all = this.answer().slice();
    const people = 1 + all[0];
    const blocks = (all.length - people) / 2;
    return { people: all.subarray(1, people), blocks: all.subarray(people, people + blocks), fresh: all.subarray(people + blocks) };
  }

  /** Shapes tile t from outside: see SHAPES in shaping.js. False if the rules of the island forbid it. */
  shape(what, t) {
    return this.calls.shape(what, t) > 0;
  }

  /** How many of the 4 by 4 patches of tile t are firm. */
  firm(t) {
    return this.calls.firm(t);
  }

  /** The tile each forager is walking to, or -1. */
  goals() {
    this.calls.goals();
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
