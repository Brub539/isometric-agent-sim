// Colours, type and small drawing helpers, shared by the island and the charts.

export const LIGHT = {
  surface: "#ffffff", ink: "#14242b", soft: "#53666e", line: "#dbe4e5", rest: "#c5cfd2", middle: "#e9eded",
  series: ["#257de0", "#f47230", "#00a583", "#c98a00", "#d6568b", "#008a17", "#6a4ce2", "#d63c3d"],
};
export const DARK = {
  surface: "#13242b", ink: "#eef5f5", soft: "#a3b6bc", line: "#24383f", rest: "#41565e", middle: "#2b3f46",
  series: ["#4a9bf2", "#ee7535", "#15b498", "#d99a1c", "#e6619a", "#25b83b", "#a194f5", "#ef6e6f"],
};

export const FONT = "Inter, system-ui, -apple-system, 'Segoe UI', sans-serif";

export const clamp = (v, a = 0, b = 1) => (v < a ? a : v > b ? b : v);

const parsed = new Map();
export function rgb(hex) {
  let c = parsed.get(hex);
  if (!c) parsed.set(hex, (c = [1, 3, 5].map((k) => parseInt(hex.slice(k, k + 2), 16))));
  return c;
}
export const css = (c, a = 1) => `rgba(${c[0] | 0},${c[1] | 0},${c[2] | 0},${a})`;
/** A colour between two, given as [r, g, b]. */
export const mix = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t];

/** Always the same number from 0 to 1 for the same whole numbers. */
export function chance(a, b = 0) {
  let h = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35);
  h ^= h >>> 15;
  h = Math.imul(h, 0x2c1b3c6d);
  return ((h ^ (h >>> 13)) >>> 0) / 4294967296;
}

export function number(v) {
  const a = Math.abs(v);
  if (a >= 1e6) return (v / 1e6).toFixed(a >= 1e7 ? 0 : 1) + "M";
  if (a >= 1e4) return (v / 1e3).toFixed(a >= 1e5 ? 0 : 1) + "K";
  if (a >= 100 || Number.isInteger(v)) return Math.round(v).toLocaleString("en-US");
  return a >= 10 ? v.toFixed(1) : a >= 0.1 || a === 0 ? v.toFixed(2) : v.toFixed(3);
}
