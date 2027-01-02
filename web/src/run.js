// One game: how far it is, what was decided in it, and the island itself, whole, so that one can go on with it on another day.
// It lies in this browser. Without a place for it every visit is the first.

import { LIFE_YEAR } from "./names.js";
import { whole } from "./squeeze.js";

const [SHELF, SLOT] = ["recurrent", "run"];
const EVERY = 90000; // milliseconds between two times at which it is kept by itself

/** Does something with the one shelf there is, or null where nothing can be kept. */
const shelf = (mode, what) =>
  new Promise((go) => {
    try {
      const opens = indexedDB.open(SHELF, 1);
      opens.onupgradeneeded = () => opens.result.createObjectStore(SHELF);
      opens.onerror = opens.onblocked = () => go(null);
      opens.onsuccess = () => {
        const deal = opens.result.transaction(SHELF, mode);
        const asks = what(deal.objectStore(SHELF));
        deal.oncomplete = () => (opens.result.close(), go(asks.result ?? null));
        deal.onerror = deal.onabort = () => (opens.result.close(), go(null));
      };
    } catch {
      go(null);
    }
  });
const through = (blob, stream) => new Response(blob.stream().pipeThrough(stream)).arrayBuffer();

export class Run {
  /** `engineIs`: the number of the engine. An island goes on only with the very one that it lived in. */
  static async open(engineIs) {
    const run = new Run();
    run.engineIs = engineIs;
    const kept = await shelf("readonly", (all) => all.get(SLOT));
    if (kept?.engineIs !== engineIs) return run;
    return Object.assign(run, kept, { kept: true });
  }

  constructor() {
    this.clear();
  }

  clear() {
    // `first`: whether the first evening is over, `said`: what was praised, blamed and chosen, and when.
    Object.assign(this, { tick: 0, first: false, said: [], packed: null, lists: null, kept: false });
  }

  get year() {
    return this.tick / LIFE_YEAR;
  }

  /** Something was praised or blamed: what, and when. */
  judge(kind, deed) {
    this.said.push([this.tick, kind, deed]);
  }

  /** The island as it was, for the engine: see beginKept there. */
  async island() {
    const memory = await through(new Blob([this.packed]), new DecompressionStream("gzip"));
    this.packed = null;
    return whole(memory);
  }

  /** Whether it is time to keep it again. Before the first evening is over nothing is kept: whoever leaves begins again. */
  due(ms) {
    return this.first && !this.keeping && ms - (this.since ??= ms) > EVERY;
  }

  /** `engine` tells the island, `lists` what the page alone knows of it. */
  async keep(engine, lists) {
    if (!this.first || this.keeping) return;
    this.keeping = true;
    const { engineIs, first, said } = this;
    const now = await engine.keep();
    const packed = now && (await through(now.memory, new CompressionStream("gzip")).catch(() => null));
    // Whoever began again meanwhile has nothing to go back to.
    if (packed && this.first) await shelf("readwrite", (all) => all.put({ engineIs, first, said: [...said], tick: now.tick, packed, lists }, SLOT));
    Object.assign(this, { keeping: false, since: performance.now() });
  }

  async forget() {
    this.clear();
    await shelf("readwrite", (all) => all.delete(SLOT));
  }
}
