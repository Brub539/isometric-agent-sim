// One of several who teach the same brain, each in a worker of its own with a compiled engine and islands of
// its own. It runs from its own text, so it can use nothing from around it.

/**
 * Told { open: { wasm, seed, islands, from, winters, slice, enough } } it begins. The first of them leads:
 * it is told { meet: [ports] }, one port to each of the others, who are told { lead: port }. From then on
 * they go round by themselves, and only the leader talks to the page:
 *
 * All live on, a slice of ticks at a time, and tell the leader how much was decided. When that is enough
 * together, everybody weighs what was decided, and they learn from it step by step: what each finds is added
 * up, and everybody takes the same step. Whoever is slow has lived less and so has less to learn from.
 */
export function teacher(port, breathe) {
  const now = () => performance.now();
  const time = { live: 0, learn: 0, wait: 0 };
  let [calls, ways, lead, others, waiting] = [null, null, null, [], null];
  let [paused, wake] = [false, null];

  const answer = () => {
    const [at, n] = new Uint32Array(calls.memory.buffer, calls.answer(), 2);
    return new Float32Array(calls.memory.buffer, at, n).slice();
  };
  const lend = (numbers, use) => {
    const at = calls.take(numbers.length * 4);
    new Float32Array(calls.memory.buffer, at, numbers.length).set(numbers);
    const result = use(at);
    calls.give_back(at, numbers.length * 4);
    return result;
  };
  const add = (sum, more) => {
    for (let i = 0; i < sum.length; i++) sum[i] += more[i];
  };

  /** Waits until all others have sent something of this kind, or are gone. */
  const all = (kind) =>
    new Promise((go) => {
      const ready = () => {
        if (others.some((o) => o.here && !o.sent[kind])) return false;
        waiting = null;
        const got = others.filter((o) => o.here).map((o) => o.sent[kind]);
        others.forEach((o) => delete o.sent[kind]);
        go(got);
        return true;
      };
      if (!ready()) waiting = ready;
    });
  const tell = (kind, what) => others.forEach((o) => o.here && o.port.postMessage({ kind, what }));
  /** Waits for the leader to send something of this kind. */
  const inbox = {};
  const from = (kind) =>
    new Promise((go) => {
      if (kind in inbox) {
        go(inbox[kind]);
        delete inbox[kind];
      } else waiting = { kind, go };
    });

  /** Adds up what everyone has, and gives everyone the sum. */
  async function sum(kind, mine) {
    const begun = now();
    if (lead) {
      lead.postMessage({ kind, what: mine }, [mine.buffer]);
      mine = await from(kind);
    } else {
      for (const one of await all(kind)) add(mine, one);
      tell(kind, mine);
    }
    time.wait += now() - begun;
    return mine;
  }

  async function live() {
    let decided = 0;
    if (!lead) others.forEach((o) => (o.sent.lived = 0));
    for (;;) {
      if (paused) await new Promise((go) => (wake = go));
      const begun = now();
      decided = calls.live(ways.slice);
      time.live += now() - begun;
      if (lead) lead.postMessage({ kind: "lived", what: decided });
      await breathe();
      if (lead) {
        if ("enough" in inbox) return void delete inbox.enough;
      } else if (others.reduce((n, o) => n + (o.here ? o.sent.lived : 0), decided) >= ways.enough) break;
    }
    tell("enough");
  }

  async function learn() {
    let begun = now();
    calls.weigh();
    // The last two: how many were left where all ended, which is a mean, and how many teachers say so.
    const mine = Float32Array.from([...answer(), 1]);
    time.learn += now() - begun;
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
        time.learn += now() - begun;
        const together = await sum("found", found);
        begun = now();
        lend(together, (at) => calls.step(at));
        time.learn += now() - begun;
        drift += together.at(-2) / Math.max(1, together.at(-1)) / steps;
      }
      if (drift > ways.drift) break;
    }
    calls.go_on();
    return round;
  }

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
      port.postMessage({ round, state, took: now() - begun, time: { ...time }, memory }, [state.buffer]);
    }
  }

  const hear = (o) => ({ data: { kind, what } }) => {
    if (o) {
      o.sent[kind] = what;
      if (typeof waiting === "function") waiting();
    } else if (waiting?.kind === kind) {
      const { go } = waiting;
      waiting = null;
      go(what);
    } else inbox[kind] = what;
  };

  port.onmessage = async ({ data }) => {
    if (data.open) {
      ways = data.open;
      const made = await WebAssembly.instantiate(ways.wasm, {});
      calls = (made.instance ?? made).exports;
      const { seed, islands, from: brain, winters } = ways;
      lend(brain, (at) => calls.open_school(seed, islands, at, brain.length, winters));
      port.postMessage({ open: true });
    } else if (data.meet) {
      others = data.meet.map((p) => ({ port: p, here: true, sent: {} }));
      others.forEach((o) => (o.port.onmessage = hear(o)));
      goRound();
    } else if (data.lead) {
      lead = data.lead;
      lead.onmessage = hear(null);
      goRound();
    } else if ("pause" in data) {
      paused = data.pause;
      if (!paused) wake?.();
    } else if ("lost" in data) {
      others[data.lost - 1].here = false;
      if (typeof waiting === "function") waiting();
    }
  };
}
