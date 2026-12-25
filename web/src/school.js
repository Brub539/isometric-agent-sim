// Trains a brain in the background, with the same compiled engine as a computer uses.

const ISLANDS = 64; // shared out over the workers

/**
 * One of several that teach the same brain. In a worker it runs from its own text, so it can use nothing from around it.
 * It is told { wasm, seed, islands, from } once, then { state } to go on from; it answers each with { did, state }.
 */
function teacher(port) {
  let calls;
  const answer = () => {
    const [at, n] = new Uint32Array(calls.memory.buffer, calls.answer(), 2);
    return new Float32Array(calls.memory.buffer, at, n).slice();
  };
  const hand = (numbers, use) => {
    const at = calls.take(numbers.length * 4);
    new Float32Array(calls.memory.buffer, at, numbers.length).set(numbers);
    use(at);
    calls.give_back(at, numbers.length * 4);
  };
  port.onmessage = async ({ data }) => {
    if (data.wasm) {
      calls = (await WebAssembly.instantiate(data.wasm, {})).instance.exports;
      hand(data.from, (at) => calls.open_school(data.seed, data.islands, at, data.from.length));
    } else hand(data.state, (at) => calls.agree(at));
    calls.train();
    const did = answer();
    calls.learned();
    port.postMessage({ did, state: answer() });
  };
}

/** The same thing without a worker, for pages that may not have any. It holds the page up a little. */
function onThePage(hear) {
  const port = { postMessage: (data) => hear({ data }) };
  teacher(port);
  return { postMessage: (data) => setTimeout(() => port.onmessage({ data })), terminate: () => (port.onmessage = () => {}) };
}

function mean(states) {
  const sum = new Float32Array(states[0].length);
  for (const state of states) for (let k = 0; k < sum.length; k++) sum[k] += state[k] / states.length;
  return sum;
}

export class School {
  /** `told` hears of every update: { state, steps, life, people, foresight }, with the steps it took. */
  constructor(wasm, told, cores = navigator.hardwareConcurrency || 2) {
    Object.assign(this, { wasm, told, count: Math.min(8, Math.max(1, cores - 1)), teachers: [] });
  }

  get open() {
    return this.teachers.length > 0;
  }

  /** `from`: nothing for an untrained brain, the genes of one, or the state of an earlier school. */
  begin(from = new Float32Array(1), seed = Math.floor(Math.random() * 1e9)) {
    this.close();
    this.answers = [];
    const url = URL.createObjectURL(new Blob([`(${teacher})(self)`], { type: "text/javascript" }));
    try {
      this.teachers = Array.from({ length: this.count }, (_, k) => {
        const worker = new Worker(url);
        worker.onmessage = (e) => this.hear(k, e.data);
        worker.onerror = () => this.open && !this.answers.length && this.alone(from, seed);
        return worker;
      });
      this.tell((k) => ({ wasm: this.wasm, seed: seed + k, islands: Math.ceil(ISLANDS / this.count), from }));
    } catch {
      this.alone(from, seed);
    }
  }

  alone(from, seed) {
    this.close();
    this.teachers = [onThePage((e) => this.hear(0, e.data))];
    this.tell(() => ({ wasm: this.wasm, seed, islands: 8, from }));
  }

  tell(message) {
    this.teachers.forEach((t, k) => t.postMessage(message(k)));
  }

  /** When all have answered, they agree on the mean of what they learned and go on from there. */
  hear(k, answer) {
    if (!this.open) return;
    this.answers[k] = answer;
    if (this.answers.filter(Boolean).length < this.teachers.length) return;
    const all = this.answers;
    this.answers = [];
    const state = mean(all.map((a) => a.state));
    const [taken, ...rest] = [0, 1, 2, 3].map((n) => all.reduce((sum, a) => sum + a.did[n], 0));
    const [life, people, foresight] = rest.map((v) => v / all.length);
    this.told({ state, steps: taken, life, people, foresight });
    if (this.open) this.tell(() => ({ state }));
  }

  close() {
    this.teachers.forEach((t) => t.terminate());
    this.teachers = [];
  }
}
