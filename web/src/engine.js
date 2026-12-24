// The compiled world, for the page. engine/src/web.rs is the other side of this door.

export const HIDDEN = 32, VALUE_HIDDEN = 16, MEMORY = 16, OUT = 16, NEEDS = 7, FORECAST = 8, SPOTS = 16, PEOPLE = 8,
  OPINIONS = 12, TEMPERS = 20, ACTIONS = 24, LOOKS = 8, PLACES = 9, PLACE = 44, SELF = 48, PULL = 48, DRIVES = 8;

/** What `inspect` returns, in order: name and how many numbers. */
const INSIDE = [
  ["value", 1], ["error", 1], ["surprise", 1], ["usual", 1], ["reward", 1], ["action", 1], ["units", 1], ["probs", ACTIONS],
  ["places", PLACES * PLACE], ["me", SELF], ["hidden", PLACES * HIDDEN], ["memory", MEMORY], ["gates", HIDDEN], ["needs", NEEDS],
  ["expected", FORECAST], ["spots", SPOTS * 4], ["people", PEOPLE * 2], ["liked", LOOKS], ["feared", 4], ["temper", TEMPERS],
  ["instinct", OPINIONS], ["opinion", OPINIONS], ["bornKnowing", 2], ["knows", 2], ["lessons", 1], ["rewired", 1],
];

const TYPES = { "1,1": Int8Array, "1,0": Uint8Array, "2,0": Uint16Array, "4,1": Int32Array, "4,0": Uint32Array, "8,1": BigInt64Array, "4,2": Float32Array, "8,2": Float64Array };

export const SHAPES = ["island", "archipelago", "ring", "ridge"];
export const BRAIN = {
  LEARNS: 1, WANTS: 2, CHEMISTRY: 4, CURIOUS: 8, WATCHES: 16, COSTS: 32, REMEMBERS: 64, PLACES: 128, PEOPLE: 256, TASTES: 512, ALL: 1023,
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
    const [at, n, size, kind] = new Uint32Array(this.calls.memory.buffer, this.calls.answer(), 4);
    return new TYPES[`${size},${kind}`](this.calls.memory.buffer, at, n);
  }

  /** `set`: width, height, shape, slots, food, regrow, animals, seed, founders, off (bits of world parts), brain (bits), inherit, rate, size. */
  begin(set, stock) {
    const c = this.calls, rows = stock ? stock.length / c.genes_each() : 0;
    const numbers = [set.width, set.height, SHAPES.indexOf(set.shape), set.slots, set.food, set.regrow, set.animals, ((1 << 22) - 1) & ~(set.off || 0),
      0, 0, 0, set.seed, set.founders, set.brain ?? BRAIN.ALL, set.inherit === false ? 0 : 1, set.rate ?? 0.05, set.size ?? 0.3];
    const a = c.take(numbers.length * 8), b = rows ? c.take(stock.length * 4) : 0;
    new Float64Array(c.memory.buffer, a, numbers.length).set(numbers);
    if (rows) new Float32Array(c.memory.buffer, b, stock.length).set(stock);
    c.begin(a, b, rows);
    c.give_back(a, numbers.length * 8);
    if (rows) c.give_back(b, stock.length * 4);
    this.set = set;
  }

  /** Runs the world; returns how many are alive. */
  tick(times = 1) {
    return this.calls.tick(times);
  }

  /** One list of the world by the name it has in isosim/simulation.py. */
  get(name) {
    let place = this.names[name];
    if (!place) {
      const bytes = new TextEncoder().encode(name), at = this.calls.take(bytes.length);
      new Uint8Array(this.calls.memory.buffer, at, bytes.length).set(bytes);
      place = this.names[name] = [at, bytes.length];
    }
    if (!this.calls.column(...place)) throw new Error(`a world has no ${name}`);
    return this.answer();
  }

  /** Six numbers a slot: value, error, surprise, reward, hidden units, teacher. */
  minds() {
    this.calls.minds();
    return this.answer();
  }

  /** Two numbers a slot: how well it tells food from poison, and hunters from grazers. */
  known() {
    this.calls.known();
    return this.answer().slice();
  }

  inspect(i) {
    if (!this.calls.inspect(i)) return null;
    const all = this.answer().slice(), head = {};
    let at = 0;
    for (const [name, n] of INSIDE) {
      head[name] = n === 1 ? all[at] : all.subarray(at, at + n);
      at += n;
    }
    const half = (all.length - at) / 2;
    head.birthWeights = all.subarray(at, at + half);
    head.weights = all.subarray(at + half);
    return head;
  }

  record({ moments = 20, beliefs = 100, days = 20, follow = 0, brains = 0 } = {}) {
    this.calls.record(this.set.seed, moments, beliefs, days, follow, brains);
  }

  /** The bytes of a recording of everything since `record`. */
  recorded() {
    return this.calls.recorded() ? this.answer().slice() : null;
  }
}
