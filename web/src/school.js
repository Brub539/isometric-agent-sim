// Trains a brain in the background, batch by batch, with the same compiled engine as a computer uses.

const ISLANDS = 16; // in a batch, shared out over the workers
const STRIDE = 20; // ticks between two reports of how far a batch is

/**
 * One of several that teach the same brain. In a worker it runs from its own text, so it can use
 * nothing from around it. It is told { wasm, seed, islands, from, stride } once, then { state } to
 * go on from. For each batch it tells { brain, seed } of its first island, { tick } as it goes, and
 * at the end { did, state }.
 */
function teacher(port, rest = () => null) {
  let calls, stride;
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
  const learned = () => (calls.learned(), answer());
  port.onmessage = async ({ data }) => {
    if (data.wasm) {
      calls = (await WebAssembly.instantiate(data.wasm, {})).instance.exports;
      stride = data.stride;
      hand(data.from, (at) => calls.open_school(data.seed, data.islands, at, data.from.length));
    } else hand(data.state, (at) => calls.agree(at));
    const brain = learned().slice(0, calls.genes_each());
    port.postMessage({ brain, seed: calls.begin_batch() });
    for (let tick = stride; !calls.live(stride); tick += stride) {
      port.postMessage({ tick });
      await rest();
    }
    calls.learn();
    const did = answer();
    port.postMessage({ did, state: learned() });
  };
}

/** The same thing without a worker, for pages that may not have any. It holds the page up a little. */
function onThePage(hear) {
  const port = { postMessage: (data) => hear({ data }) };
  teacher(port, () => new Promise((go) => setTimeout(go)));
  return {
    postMessage: (data) => setTimeout(() => port.onmessage({ data })),
    terminate: () => (port.onmessage = port.postMessage = () => {}),
  };
}

function mean(states) {
  const sum = new Float32Array(states[0].length);
  for (const state of states) {
    for (let k = 0; k < sum.length; k++) sum[k] += state[k] / states.length;
  }
  return sum;
}

export class School {
  /**
   * `on` hears of every batch: `begins({ brain, seed })`, `goes(tick)`, and `ends(result)` with
   * { state, steps, life, lasted, left }.
   */
  constructor(wasm, on, cores = navigator.hardwareConcurrency || 2) {
    Object.assign(this, { wasm, on, count: Math.min(8, Math.max(1, cores - 1)), teachers: [] });
  }

  get open() {
    return this.teachers.length > 0;
  }

  /** `from`: nothing for an untrained brain, the genes of one, or the state of an earlier school. */
  begin(from = new Float32Array(1), seed = Math.floor(Math.random() * 1e9)) {
    this.close();
    [this.answers, this.heard] = [[], false];
    const url = URL.createObjectURL(new Blob([`(${teacher})(self)`], { type: "text/javascript" }));
    const alone = () => this.open && !this.heard && this.alone(from, seed);
    try {
      this.teachers = Array.from({ length: this.count }, (_, k) => {
        const worker = new Worker(url);
        worker.onmessage = (e) => this.hear(k, e.data);
        worker.onerror = alone;
        return worker;
      });
    } catch {
      this.alone(from, seed);
      return;
    }
    const islands = Math.ceil(ISLANDS / this.count);
    this.tell((k) => ({ wasm: this.wasm, seed: seed + k, islands, from, stride: STRIDE }));
  }

  alone(from, seed) {
    this.close();
    this.teachers = [onThePage((e) => this.hear(0, e.data))];
    this.tell(() => ({ wasm: this.wasm, seed, islands: 4, from, stride: 2 }));
  }

  tell(message) {
    this.teachers.forEach((t, k) => t.postMessage(message(k)));
  }

  /** The first teacher's first island is the one on show. */
  hear(k, message) {
    if (!this.open) return;
    this.heard = true;
    if (message.state) this.agree(k, message);
    else if (k > 0) return;
    else if (message.brain) this.on.begins(message);
    else this.on.goes(message.tick);
  }

  /** When all have ended their batch, they agree on the mean of what they learned and go on. */
  agree(k, answer) {
    this.answers[k] = answer;
    if (this.answers.filter(Boolean).length < this.teachers.length) return;
    const all = this.answers;
    this.answers = [];
    const [steps, deaths, lasted, left] = [0, 1, 2, 3].map((n) =>
      all.reduce((sum, a) => sum + a.did[n], 0),
    );
    const state = mean(all.map((a) => a.state));
    const life = steps / Math.max(1, deaths);
    this.on.ends({ state, steps, life, lasted: lasted / all.length, left: left / all.length });
    if (this.open) this.tell(() => ({ state }));
  }

  close() {
    this.teachers.forEach((t) => t.terminate());
    this.teachers = [];
  }
}
