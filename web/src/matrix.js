// 4 x 4 matrices as lists of 16 numbers, column by column, the way WebGL wants them.

const length = (v) => Math.hypot(...v) || 1;
const unit = (v) => v.map((c) => c / length(v));
const dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const cross = (a, b) => [
  a[1] * b[2] - a[2] * b[1],
  a[2] * b[0] - a[0] * b[2],
  a[0] * b[1] - a[1] * b[0],
];

/** a after b. */
export function multiply(a, b) {
  const out = new Float32Array(16);
  for (let column = 0; column < 16; column += 4)
    for (let row = 0; row < 4; row++)
      for (let k = 0; k < 4; k++) out[column + row] += a[k * 4 + row] * b[column + k];
  return out;
}

/** What an eye sees that looks along `way`. `up` is roughly up. */
export function look(eye, way, up = [0, 1, 0]) {
  const back = unit(way.map((c) => -c));
  const right = unit(cross(up, back));
  const over = cross(back, right);
  const rows = [right, over, back];
  const turned = [0, 1, 2].flatMap((k) => [...rows.map((r) => r[k]), 0]);
  return new Float32Array([...turned, ...rows.map((r) => -dot(r, eye)), 1]);
}

/** A picture in perspective. `half` is the tangent of half the angle seen from top to bottom. */
export function perspective(half, aspect, near, far) {
  const deep = 1 / (near - far);
  const m = new Float32Array(16);
  [m[0], m[5], m[11]] = [1 / (half * aspect), 1 / half, -1];
  [m[10], m[14]] = [(far + near) * deep, 2 * far * near * deep];
  return m;
}

/** A picture without perspective: `reach` to each side, `deep` before and behind. */
export function parallel(reach, deep) {
  const m = new Float32Array(16);
  [m[0], m[5], m[10], m[15]] = [1 / reach, 1 / reach, -1 / deep, 1];
  return m;
}

/** Where a point lands: x and y from -1 to 1, and how deep it lies. */
export function project(m, x, y, z) {
  const w = m[3] * x + m[7] * y + m[11] * z + m[15];
  return [(m[0] * x + m[4] * y + m[8] * z + m[12]) / w, (m[1] * x + m[5] * y + m[9] * z + m[13]) / w, w];
}
