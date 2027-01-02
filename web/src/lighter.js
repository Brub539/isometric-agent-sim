// Solids with fewer corners: for whoever is far off, and for shadows.

export const CORNER = 11; // numbers for each: place, normal, paint and part

/** The same solid with fewer corners, for whoever is far off and for shadows: `share` of those around each round face
 * and along it. What is flat stays as it is, and what would only be a hair is left out below `thin` tiles. */
export function lighter({ points, nets = [] }, share, thin = 0) {
  const out = [];
  let done = 0;
  const until = (to) => {
    for (; done < to; done++) out.push(points[done]);
  };
  const put = (from) => {
    for (let k = 0; k < CORNER; k++) out.push(points[from + k]);
  };
  const some = (n, least) => {
    const m = Math.min(n, Math.max(least, Math.round(n * share)));
    return Array.from({ length: m + 1 }, (_, k) => Math.round((k * n) / m));
  };
  for (const { at, fan, columns, rows, upward } of nets) {
    until(at);
    if (fan) {
      const corner = (k) => at + CORNER * (k === 0 ? 0 : k === fan - 1 ? 3 * (fan - 3) + 2 : 3 * (k - 1) + 1);
      const rim = some(fan, 3).slice(0, -1);
      for (let k = 2; k < rim.length; k++) for (const c of [rim[0], rim[k - 1], rim[k]]) put(corner(c));
      done = at + 3 * (fan - 2) * CORNER;
      continue;
    }
    const end = at + 6 * columns * rows * CORNER;
    // Each square is six corners: a, c, b and b, c, d, where b is beside a, and c below it, or above it on a lathe.
    const corner = (i, j) => {
      const [u, v] = [Math.min(i, columns - 1), Math.min(j, rows - 1)];
      const [beside, last] = [i > u, j > v];
      const which = upward ? (last ? (beside ? 2 : 0) : beside ? 5 : 1) : last ? (beside ? 5 : 1) : beside ? 2 : 0;
      return at + CORNER * (6 * (v * columns + u) + which);
    };
    done = end;
    if (thin && wide(points, at, end) < thin) continue;
    const [across, along] = [some(columns, 3), some(rows, rows > 1 ? 2 : 1)];
    for (let j = 0; j < along.length - 1; j++)
      for (let i = 0; i < across.length - 1; i++) {
        const [a, b, c, d] = [corner(across[i], along[j]), corner(across[i + 1], along[j]), corner(across[i], along[j + 1]), corner(across[i + 1], along[j + 1])];
        const all = upward ? [c, a, d, d, a, b] : [a, c, b, b, c, d];
        for (let n = 0; n < 6; n += 3) if (!same(points, all[n], all[n + 1]) && !same(points, all[n + 1], all[n + 2]) && !same(points, all[n], all[n + 2])) all.slice(n, n + 3).forEach(put);
      }
  }
  until(points.length);
  return { points: out };
}

const same = (points, a, b) => Math.abs(points[a] - points[b]) + Math.abs(points[a + 1] - points[b + 1]) + Math.abs(points[a + 2] - points[b + 2]) < 1e-6;

/** The second longest side of what lies there: how thick a rod is, about. */
function wide(points, from, to) {
  const [low, high] = [[9, 9, 9], [-9, -9, -9]];
  for (let at = from; at < to; at += CORNER) for (let k = 0; k < 3; k++) [low[k], high[k]] = [Math.min(low[k], points[at + k]), Math.max(high[k], points[at + k])];
  return high.map((v, k) => v - low[k]).sort((a, b) => a - b)[1];
}
