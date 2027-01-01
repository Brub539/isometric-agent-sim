// How many animals of each kind there are, among the settings of the world: each with its curve since the island began, and two
// buttons to tip the balance by hand. The engine counts them (src/evolution/chronicle.rs).

import { el, ready, theme } from "./dom.js";
import { ANIMALS, DAY, YEAR } from "./names.js";
import { css, rgb } from "./theme.js";

const EACH = 2 + ANIMALS.length; // numbers for each count: the tick, the kinds, and how many families keep
const MORE = 10; // that are let loose at once
const OFTEN = 1500; // milliseconds between two looks while it is open
/** What each kind does to the others, in the same order. */
const LIVES = ["hunt boars and cattle", "eat grass, and plants in gardens", "dig for roots, and eat snakes", "eat mice, and kill wolf cubs"];

/** The counts as the engine tells of them: for each a tick, the kinds, and how many of all are kept. */
export const countsOf = (numbers) =>
  Array.from({ length: numbers.length / EACH }, (_, k) => {
    const [tick, ...rest] = numbers.slice(k * EACH, (k + 1) * EACH);
    return { tick, kinds: rest.slice(0, -1), kept: rest.at(-1) };
  });

export class Balance {
  /** A panel among the settings: see settings.js. `act`: more(...calls), ask(...call), build(call). */
  constructor(act) {
    this.act = act;
    this.word = el("p", { role: "status" });
    this.rows = ANIMALS.map(([one, many], kind) => {
      const count = el("b", {});
      const curve = el("canvas", { "aria-hidden": "true" });
      const more = el("button", { "aria-label": `Let ${MORE} ${many.toLowerCase()} loose`, onclick: () => this.do(["let_loose", kind, MORE]) }, `+${MORE}`);
      const none = el("button", { "aria-label": `Take all ${many.toLowerCase()} away`, onclick: () => this.do(["take_away", kind]) }, "Remove");
      return { count, curve, none, one, row: el("li", {}, el("span", {}, many, el("small", {}, LIVES[kind])), count, curve, more, none) };
    });
    this.box = el("div", { class: "balance" }, this.word, el("ul", {}, ...this.rows.map(({ row }) => row)));
  }

  /** Looks, and goes on looking for as long as it can be seen. */
  look = async () => {
    clearTimeout(this.next);
    if (await this.act.more(["beasts"])) this.tell(this.act.ask("beasts"));
    if (this.box.offsetParent) this.next = setTimeout(this.look, OFTEN);
  };

  tell(numbers) {
    if (!numbers?.length) return;
    const all = countsOf(numbers);
    const now = all.at(-1);
    const gone = ANIMALS.filter((_, k) => !now.kinds[k]).map(([, many]) => many.toLowerCase());
    const kept = now.kept ? ` Families keep ${now.kept} of them.` : "";
    this.word.textContent = gone.length ? `No ${gone.join(" or ")} left. What ate them goes hungry, and what they ate grows in number.` : `Nobody sets how many there can be: they hold each other back.${kept}`;
    this.rows.forEach(({ count, curve, none }, kind) => {
      count.textContent = String(now.kinds[kind]);
      none.disabled = !now.kinds[kind];
      this.draw(curve, all.map(({ tick, kinds }) => [tick, kinds[kind]]), kind);
    });
  }

  /** One kind since the beginning, by a measure of its own, with the winters behind it. */
  draw(canvas, dots, kind) {
    if (!canvas.clientWidth) return;
    const [g, w, h] = ready(canvas);
    const colours = theme();
    const [from, to] = [dots[0][0], Math.max(dots.at(-1)[0], dots[0][0] + DAY)];
    const x = (tick) => ((tick - from) / (to - from)) * (w - 2);
    const most = Math.max(4, ...dots.map(([, n]) => n));
    g.fillStyle = css(rgb(colours.series[0]), 0.1);
    for (let year = Math.floor(from / YEAR); year * YEAR < to; year++) g.fillRect(x((year + 0.6) * YEAR), 0, x((year + 0.95) * YEAR) - x((year + 0.6) * YEAR), h);
    g.beginPath();
    dots.forEach(([tick, n]) => g.lineTo(x(tick), h - 2 - ((h - 5) * n) / most));
    Object.assign(g, { strokeStyle: colours.series[kind], lineWidth: 2, lineJoin: "round" });
    g.stroke();
  }

  async do(call) {
    await this.act.build(call);
    await this.look();
  }

  /** On a new island nature begins anew. */
  again = async () => {
    if (this.box.offsetParent) await this.look();
  };
}
