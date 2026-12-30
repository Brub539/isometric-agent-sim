// The family tree of brains from a tournament: a column for each round, a dot for each brain, as high as it
// did well, and a line to whichever it came from. The line that led to the brain on the page stands out.

import { FONT, css, number, rgb } from "./theme.js";

/**
 * brains: [{ id, from, round, score, lost }], `from` the id of its parent or none, `lost` if nothing came of it.
 * `best` is the id of the one that is played, `scoreName` what the score counts.
 */
export function tree(g, w, h, theme, { brains, best, scoreName }) {
  const by = new Map(brains.map((b) => [b.id, b]));
  const winners = new Set();
  for (let b = by.get(best); b && !winners.has(b); b = by.get(b.from)) winners.add(b);
  const rounds = Math.max(...brains.map((b) => b.round));
  const scores = brains.map((b) => b.score);
  const [low, high] = [Math.min(...scores), Math.max(...scores)];
  const X = (b) => 34 + (b.round / Math.max(1, rounds)) * (w - 48);
  const Y = (b) => h - 40 - ((b.score - low) / (high - low || 1)) * (h - 70);
  const say = (text, x, y, align, colour = theme.soft) => {
    g.font = `12px ${FONT}`;
    [g.fillStyle, g.textAlign, g.textBaseline] = [colour, align, "alphabetic"];
    g.fillText(text, x, y);
  };
  say(scoreName, 0, 11, "left");
  for (const v of [low, high]) say(number(v), 24, Y({ score: v }) + 4, "right");
  for (let round = 0; round <= rounds; round++) say(round ? `${round}` : "Start", X({ round }), h - 20, "center");
  say("Round", w / 2, h - 3, "center");
  const order = brains.toSorted((a, b) => winners.has(a) - winners.has(b));
  for (const b of order) {
    const from = by.get(b.from);
    if (!from) continue;
    const middle = (X(from) + X(b)) / 2;
    g.strokeStyle = winners.has(b) ? theme.series[0] : css(rgb(theme.rest), b.lost ? 0.5 : 1);
    g.lineWidth = winners.has(b) ? 2.5 : 1.25;
    g.beginPath();
    g.moveTo(X(from), Y(from));
    g.bezierCurveTo(middle, Y(from), middle, Y(b), X(b), Y(b));
    g.stroke();
  }
  for (const b of order) {
    const r = winners.has(b) ? 5 : 3.5;
    for (const [reach, colour] of [[r + 1.5, theme.surface], [r, winners.has(b) ? theme.series[0] : theme.rest]]) {
      g.fillStyle = colour;
      g.beginPath();
      g.arc(X(b), Y(b), reach, 0, 7);
      g.fill();
    }
  }
  return (px, py) => {
    const far = (b) => Math.hypot(X(b) - px, Y(b) - py);
    const near = brains.reduce((a, b) => (far(b) < far(a) ? b : a));
    return far(near) < 24 ? [`${near.id}: ${number(near.score)}`, near.round ? `Round ${near.round}` : "At the start"] : null;
  };
}
