// Small helpers for the page: elements, and canvases that answer to the pointer.

import { DARK, LIGHT } from "./theme.js";

/** el("button", { onclick, class: "main" }, "Play", child, …) */
export function el(name, set = {}, ...inside) {
  const e = document.createElement(name);
  for (const [k, v] of Object.entries(set)) {
    if (v === undefined || v === false) continue;
    if (k.startsWith("on")) e[k] = v;
    else e.setAttribute(k, v === true ? "" : v);
  }
  e.append(...inside.flat().filter((x) => x !== null && x !== undefined));
  return e;
}

export function theme() {
  const said = document.documentElement.dataset.theme;
  return (said ? said === "dark" : matchMedia("(prefers-color-scheme: dark)").matches) ? DARK : LIGHT;
}

export function tip(at, x, y) {
  const box = document.getElementById("tip");
  if (!at || !at.lines?.length) return void (box.hidden = true);
  box.replaceChildren(...at.lines.map((line, k) => (Array.isArray(line) ? el("div", {}, el("i", { style: `background:${line[0]}` }), line[1] ? `${line[1]}: ` : "", line[2]) : el(k ? "span" : "b", {}, line, k ? " " : ""))));
  box.hidden = false;
  const w = box.offsetWidth, h = box.offsetHeight;
  box.style.left = Math.max(6, Math.min(innerWidth - w - 6, x + 14)) + "px";
  box.style.top = (y + h + 26 > innerHeight ? y - h - 12 : y + 16) + "px";
}

/** Fits a canvas to its box on any screen; returns the context, scaled, and the size to draw at. */
export function ready(canvas, high) {
  const scale = Math.min(3, devicePixelRatio || 1), w = canvas.clientWidth || canvas.parentElement?.clientWidth || 600, h = high ?? canvas.clientHeight;
  canvas.width = Math.round(w * scale);
  canvas.height = Math.round(h * scale);
  if (high) canvas.style.height = high + "px";
  const g = canvas.getContext("2d");
  g.setTransform(scale, 0, 0, scale, 0, 0);
  return [g, w, h];
}

const turns = new Map(); // how far each picture has been turned, kept while its data changes

/** A titled chart. spec: { title, high, draw(g, w, h, turn), turns, pick }. */
export function figure({ title, high, draw, turns: turning, legend }, { pick, name = title } = {}) {
  const canvas = el("canvas", { class: turning && "turns", role: "img", "aria-label": title }), box = el("figure", { class: "chart" }, title && el("figcaption", {}, title), legend && key(legend), canvas);
  let hit, wide = 0;
  const paint = () => {
    const [g, w, h] = ready(canvas, high);
    wide = w;
    g.clearRect(0, 0, w, h);
    hit = draw(g, w, h, turning && (turns.get(name) || [0.7, 0.42]));
  };
  box.paint = paint;
  new ResizeObserver(() => canvas.clientWidth && Math.abs(canvas.clientWidth - wide) > 1 && paint()).observe(box);
  let from = null, moved = false;
  canvas.onpointerdown = (e) => {
    moved = false;
    if (turning) (from = [e.clientX, e.clientY, ...(turns.get(name) || [0.7, 0.42])]), canvas.setPointerCapture(e.pointerId);
  };
  canvas.onpointerup = canvas.onpointercancel = () => (from = null);
  canvas.onpointermove = (e) => {
    if (from) {
      const dx = e.clientX - from[0], dy = e.clientY - from[1];
      moved ||= Math.abs(dx) + Math.abs(dy) > 4;
      turns.set(name, [from[2] - dx * 0.008, Math.max(0.05, Math.min(1.4, from[3] + (e.pointerType === "touch" ? 0 : dy * 0.006)))]);
      tip();
      return void requestAnimationFrame(paint);
    }
    const r = canvas.getBoundingClientRect();
    tip(hit?.(e.clientX - r.left, e.clientY - r.top), e.clientX, e.clientY);
  };
  canvas.onpointerleave = () => tip();
  canvas.onclick = (e) => {
    if (moved) return;
    const r = canvas.getBoundingClientRect(), at = hit?.(e.clientX - r.left, e.clientY - r.top);
    tip(at, e.clientX, e.clientY);
    if (at?.pick !== undefined) pick?.(at.pick);
  };
  return box;
}

export const key = (items) => el("ul", { class: "legend" }, items.map(([colour, name]) => el("li", {}, el("i", { style: `background:${colour}` }), name)));

export function choose(name, options, value, change) {
  const box = el("select", { onchange: () => change(box.value) }, Object.entries(options).map(([k, v]) => el("option", { value: k, selected: String(k) === String(value) }, v)));
  return el("label", {}, name, box);
}
