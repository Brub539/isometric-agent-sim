// What was found: one card for each question, filled from data/results.json.

import * as charts from "./charts.js";
import { el, ready, theme } from "./dom.js";

function card({ title, key, mark, kind, ...data }, tip) {
  const canvas = el("canvas", { role: "img", "aria-label": `${title}: ${key}` });
  let under = () => null;
  const paint = () => {
    if (!canvas.clientWidth) return;
    const [g, w, h] = ready(canvas);
    under = charts[kind](g, w, h, theme(), data);
  };
  canvas.onpointermove = canvas.onclick = (e) => tip(under(e.offsetX, e.offsetY), e.clientX, e.clientY);
  canvas.onpointerleave = () => tip(null);
  new ResizeObserver(paint).observe(canvas);
  const head = el("header", {}, el("h2", {}, title), el("b", {}, key), mark && el("i", {}, mark));
  return el("article", {}, head, canvas);
}

/** Fills the view. Returns nothing: each chart paints itself when its box has a size. */
export function results(box, { note, cards }, tip) {
  box.replaceChildren(el("p", {}, note), ...cards.map((data) => card(data, tip)));
}
