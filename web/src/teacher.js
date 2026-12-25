// One of several who teach the same brain, each in a worker of its own with a compiled engine and islands of
// its own. It runs from its own text, so it can use nothing from around it.

/**
 * It hears, and answers with the same name:
 * open: { wasm }                                      the engine is there
 * teach: { seed, islands, from, winters, again, part, rate, slice, enough, looks, drift }   has islands now
 * meet: [ports] or lead: port                         begins. The first of all leads, and has a port to each of
 *                                                     the others; only the leader tells the page of each round
 * pause: on or off
 * glance: true                                        all its islands, small
 * ground: number                                      the ground of one of them
 * story: which                                        all it takes to live its first, second, ... island again
 * answers: two brains in one list                     what its people would do in some moments, with each
 * and lost: why, when something went wrong and it can't go on
 * exam: { brain, seed, ticks }                        lives an island to its end, telling of it as it goes
 *
 * A round: all live on, a slice of ticks at a time, and tell the leader how much was decided. When that is
 * enough together, everybody weighs what was decided, and they learn from it step by step: what each finds is
 * added up, and everybody takes the same step. Whoever is slow has lived less and so has less to learn from.
 */
export function teacher(port, breathe) {
  const now = () => performance.now();
  const time = { live: 0, learn: 0, wait: 0 };
  let [calls, ways, lead, others, waiting] = [null, null, null, [], null];
  let [paused, wake] = [false, null];

  const answer = (Kind = Float32Array) => {
    const [at, n] = new Uint32Array(calls.memory.buffer, calls.answer(), 2);
    return new Kind(calls.memory.buffer, at, n).slice();
  };
  const lend = (numbers, use) => {
    const at = calls.take(numbers.length * 4);
    new Float32Array(calls.memory.buffer, at, numbers.length).set(numbers);
    const result = use(at);
    calls.give_back(at, numbers.length * 4);
    return result;
  };
  const say = (what, numbers) => port.postMessage(what, numbers ? [numbers.buffer] : []);

  /** For the leader: waits until all others have sent something of this kind. */
  const all = (kind) =>
    new Promise((go) => {
      waiting = () => {
        if (others.some((o) => !o.sent[kind])) return;
        waiting = null;
        go(others.map((o) => o.sent[kind]));
        others.forEach((o) => delete o.sent[kind]);
      };
      waiting();
    });
  const tell = (kind, what) => others.forEach((o) => o.port.postMessage({ kind, what }));
  /** For the others: waits for the leader to send something of this kind. */
  const inbox = {};
  const from = (kind) =>
    new Promise((go) => {
      waiting = () => {
        if (!(kind in inbox)) return;
        waiting = null;
        go(inbox[kind]);
        delete inbox[kind];
      };
      waiting();
    });
  const hear = (into) => ({ data }) => {
    into[data.kind] = data.what;
    waiting?.();
  };

  /** Adds up what everyone has, and gives everyone the sum. */
  async function sum(kind, mine) {
    const begun = now();
    if (lead) {
      lead.postMessage({ kind, what: mine }, [mine.buffer]);
      mine = await from(kind);
    } else {
      for (const one of await all(kind)) for (let i = 0; i < one.length; i++) mine[i] += one[i];
      tell(kind, mine);
    }
    time.wait += now() - begun;
    return mine;
  }

  async function live() {
    others.forEach((o) => (o.sent.lived = 0));
    let told = now();
    for (;;) {
      if (paused) await new Promise((go) => (wake = go));
      const begun = now();
      const decided = calls.live(ways.slice);
      time.live += now() - begun;
      if (lead) lead.postMessage({ kind: "lived", what: decided });
      await breathe();
      if (lead) {
        if (!("enough" in inbox)) continue;
        delete inbox.enough;
        return;
      }
      if (others.reduce((n, o) => n + o.sent.lived, decided) >= ways.enough) return tell("enough");
      if (now() - told > 1000) say({ lives: (told = now()) });
    }
  }

  async function learn() {
    let begun = now();
    const busy = () => (time.learn += now() - begun);
    calls.weigh();
    // The last two: how many were left where all ended, which is a mean, and how many teachers say so.
    const mine = Float32Array.from([...answer(), 1]);
    busy();
    const round = await sum("round", mine);
    round[round.length - 2] /= round.at(-1);
    const steps = lend(round, (at) => calls.together(at));
    for (let look = 0; look < ways.looks; look++) {
      calls.shuffle();
      let drift = 0;
      for (let part = 0; part < steps; part++) {
        begun = now();
        calls.find(part, steps);
        const found = answer();
        busy();
        const together = await sum("found", found);
        begun = now();
        lend(together, (at) => calls.step(at));
        busy();
        drift += together.at(-2) / Math.max(1, together.at(-1)) / steps;
      }
      if (drift > ways.drift) break;
    }
    calls.go_on();
    return round;
  }

  const fails = (error) => say({ lost: String(error) });

  async function goRound() {
    for (;;) {
      const begun = now();
      Object.assign(time, { live: 0, learn: 0, wait: 0 });
      await live();
      const round = await learn();
      if (lead) continue;
      calls.learned();
      const state = answer();
      const memory = calls.memory.buffer.byteLength;
      say({ round, state, took: now() - begun, time: { ...time }, memory }, state);
    }
  }

  const does = {
    async open({ wasm }) {
      const made = await WebAssembly.instantiate(wasm, {});
      calls = (made.instance ?? made).exports;
      say({ open: true });
    },
    teach(told) {
      ways = told;
      const { seed, islands, from: brain, winters, again, part, rate } = ways;
      lend(brain, (at) => calls.open_school(seed, islands, at, brain.length, winters, again, part, rate));
      say({ teach: true });
    },
    meet(ports) {
      others = ports.map((port) => ({ port, sent: {} }));
      others.forEach((o) => (o.port.onmessage = hear(o.sent)));
      goRound().catch(fails);
    },
    lead(port) {
      lead = port;
      lead.onmessage = hear(inbox);
      goRound().catch(fails);
    },
    pause(on) {
      paused = on;
      if (!on) wake?.();
    },
    glance() {
      if (!calls?.glance()) return;
      const glance = answer();
      say({ glance }, glance);
    },
    ground(number) {
      const ground = calls.ground(number) ? answer() : null;
      say({ ground, number }, ground);
    },
    story(which) {
      calls.story(which);
      const story = answer(Float64Array);
      calls.brains();
      say({ story, brains: answer() });
    },
    answers(brains) {
      lend(brains, (at) => calls.answers(at));
      say({ answers: answer() });
    },
    async exam({ brain, seed, ticks, key }) {
      lend(brain, (at) => calls.begin(0, 0, seed, at, true));
      calls.ground(-1);
      say({ exam: key, ground: answer() });
      let [lived, alive] = [0, 1];
      for (let tick = 0; tick < ticks && alive; tick += 20) {
        for (let k = 0; k < 20; k++) lived += alive = calls.tick(1);
        calls.look_in();
        const glance = answer();
        say({ exam: key, glance, lived }, glance);
        await breathe();
      }
      say({ exam: key, over: true, lived, alive });
    },
  };
  // One thing after the other, since opening takes a moment. Whatever goes wrong, the page hears of it.
  let last = Promise.resolve();
  port.onmessage = ({ data }) => {
    const [[what, how]] = Object.entries(data);
    last = last.then(() => does[what](how)).catch(fails);
  };
}
