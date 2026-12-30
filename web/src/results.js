// What was found about the brain on the island: how it was trained, then one card for each question. All of it,
// titles too, is worked out by web/results.py from what `isosim judge` measured.

import { bars, dots, lines, skills } from "./charts.js";
import { el, ready, theme } from "./dom.js";
import { number } from "./theme.js";
import { tree } from "./tree.js";

const CHARTS = { bars, dots, lines, skills, tree };
const ROW = { dots: 62, skills: 64, bars: 44 }; // pixels that a row of a chart is high

/** The name of a brain, as in src/evolution/judge.rs: FNV-1a over its numbers as they are stored. */
export function nameOf(genes) {
  let name = 0x811c9dc5;
  for (const byte of new Uint8Array(genes.buffer, genes.byteOffset, genes.byteLength)) name = Math.imul(name ^ byte, 0x01000193);
  return (name >>> 0).toString(16).padStart(8, "0");
}

/** The same numbers to read, for whoever can't or won't go by the drawing. */
function table({ kind, rows, x, series, xName, brains, percent }) {
  const line = (cells, tag = "td") => el("tr", {}, ...cells.map((cell) => el(tag, {}, String(cell))));
  const say = (v) => (percent ? `${v}%` : number(v));
  if (kind === "skills") return el("table", {}, line(["", "As often as by chance", `Learned after, ${xName.toLowerCase()}`], "th"), ...rows.map((r) => line([r.name, r.says, number(r.mark)])));
  if (kind === "tree") return el("table", {}, line(["Brain", "From", "Score"], "th"), ...brains.map((b) => line([b.id, b.from ?? "", number(b.score)])));
  if (rows) return el("table", {}, line(["", "Mean", "95% range"], "th"), ...rows.map((r) => line([r.name, say(r.value), `${say(r.low)} to ${say(r.high)}`])));
  const named = series.filter((s) => s.name);
  return el("table", {}, line([xName, ...named.map((s) => s.name)], "th"), ...x.map((v, k) => line([number(v), ...named.map((s) => number(s.y[k]))])));
}

function card({ title, note, kind, ...data }, tip) {
  const head = el("header", {}, el("h2", {}, title), note && el("p", {}, note));
  if (kind === "list") {
    const row = (r) => el("li", {}, el("b", {}, r.name), el("small", {}, r.says));
    return el("article", {}, head, el("ul", {}, ...data.rows.map(row)));
  }
  const canvas = el("canvas", { role: "img", "aria-label": title });
  if (ROW[kind]) canvas.style.height = `${data.rows.length * ROW[kind] + 36}px`;
  let under = () => null;
  const paint = () => {
    if (!canvas.clientWidth) return;
    const [g, w, h] = ready(canvas);
    under = CHARTS[kind](g, w, h, theme(), data);
  };
  canvas.onpointermove = canvas.onclick = (e) => tip(under(e.offsetX, e.offsetY), e.clientX, e.clientY);
  canvas.onpointerleave = () => tip(null);
  new ResizeObserver(paint).observe(canvas);
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", paint);
  return el("article", {}, head, canvas, el("details", {}, el("summary", {}, "Numbers"), table({ kind, ...data })));
}

/** Which brain this is and how it came to be. Only what the training told. */
function story({ when, steps, minutes, cores, lives, islands, which }, reward) {
  const how = [when, `${steps} steps`, minutes && `${minutes} minutes on ${cores} cores`, lives && `${lives} lives`, islands && `${islands} islands`];
  const facts = how.filter(Boolean).map((fact) => el("li", {}, fact));
  const all = [reward, "A step is one moment in the life of one person.", which && `It is training ${which} with the same recipe.`];
  return el("article", { class: "story" }, el("h2", {}, "The brain that this page came with"), el("ul", {}, ...facts), el("p", {}, all.filter(Boolean).join(" ")));
}

/** Fills the view. `brain` holds the genes that the page came with. Each chart paints itself when its box has a size. */
export function results(box, { about, reward, cards }, brain, tip) {
  const same = nameOf(brain) === about.brain;
  const warning = el("article", { class: "warning", role: "note" }, el("h2", {}, "These results are of an earlier brain"), el("p", {}, "The one on the island is newer and has not been measured yet."));
  box.classList.toggle("old", !same);
  box.replaceChildren(same ? story(about, reward) : warning, el("div", { class: "cards" }, ...cards.map((data) => card(data, tip))));
}
