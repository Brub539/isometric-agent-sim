// Small helpers for the page: elements, and canvases that fit their box.

import { DARK, LIGHT } from "./theme.js";

/** el("button", { onclick, class: "main" }, "Play", child, …) */
export function el(name, set = {}, ...inside) {
  const e = document.createElement(name);
  for (const [key, value] of Object.entries(set)) {
    if (key.startsWith("on")) e[key] = value;
    else if (value !== undefined) e.setAttribute(key, value);
  }
  e.append(...inside.filter(Boolean));
  return e;
}

export const theme = () => (matchMedia("(prefers-color-scheme: dark)").matches ? DARK : LIGHT);

/** Fits a canvas to its box on any screen; returns its context, scaled, and the size to draw at. */
export function ready(canvas) {
  const scale = Math.min(3, devicePixelRatio || 1);
  const [w, h] = [canvas.clientWidth, canvas.clientHeight];
  const [wide, high] = [Math.round(w * scale), Math.round(h * scale)];
  if (canvas.width !== wide || canvas.height !== high) [canvas.width, canvas.height] = [wide, high];
  const g = canvas.getContext("2d");
  g.setTransform(scale, 0, 0, scale, 0, 0);
  g.clearRect(0, 0, w, h);
  return [g, w, h];
}
