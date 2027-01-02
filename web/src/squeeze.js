// Packs the whole memory of an engine, and with it the island that lives there, and lays it out again. Most of it
// stands there more than once, far apart, where gzip does not look: of that only how much and how far back is kept.

const [LEAST, FAR] = [5, 4]; // words in a row that are worth pointing at, and fewer if it is as far back as the last time
const BITS = 22;

/** Small whole numbers, seven bits to a byte. */
class Row {
  constructor() {
    this.bytes = [];
  }

  add(n) {
    for (; n > 127; n = Math.floor(n / 128)) this.bytes.push((n % 128) + 128);
    this.bytes.push(n);
  }
}

/**
 * Words of four bytes as rows: how many come that are `fresh`, how `many` to take from before, and from how `far`
 * back, in words; 0 means as far as the last time. Only the tool that keeps an island needs it: see web/keep.mjs.
 */
export function squeeze(w) {
  const table = new Int32Array(1 << BITS).fill(-1);
  const hash = (i) => {
    const a = Math.imul(w[i] ^ 0x9e3779b1, 0x85ebca6b) ^ w[i + 1];
    return (Math.imul(Math.imul(a, 0xc2b2ae35) ^ w[i + 2], 0x27d4eb2f) ^ Math.imul(w[i + 3], 0x165667b1)) >>> (32 - BITS);
  };
  const [skip, many, far, fresh] = [new Row(), new Row(), new Row(), []];
  const same = (a, i) => {
    let k = 0;
    while (i + k < w.length && w[a + k] === w[i + k]) k++;
    return k;
  };
  let [i, from, back] = [0, 0, 0];
  while (i + 4 <= w.length) {
    const h = hash(i);
    const at = table[h];
    table[h] = i;
    let [n, d] = [back && i >= back ? same(i - back, i) : 0, back];
    if (at >= 0 && i - at !== back) {
      const k = same(at, i);
      if (k >= LEAST && k > n + 1) [n, d] = [k, i - at];
    }
    if (n < (d === back ? FAR : LEAST)) {
      i++;
      continue;
    }
    for (let k = from; k < i; k++) fresh.push(w[k]);
    skip.add(i - from);
    many.add(n);
    far.add(d === back ? 0 : d);
    back = d;
    for (let k = 1; k < n && k < 64 && i + k + 4 <= w.length; k++) table[hash(i + k)] = i + k;
    from = i += n;
  }
  for (let k = from; k < w.length; k++) fresh.push(w[k]);
  [skip, many, far].forEach((row, k) => row.add(k ? 0 : w.length - from));
  return { words: w.length, skip: Uint8Array.from(skip.bytes), many: Uint8Array.from(many.bytes), far: Uint8Array.from(far.bytes), fresh: Uint32Array.from(fresh) };
}

/** The same for a memory that stands there whole: everything in it is fresh. */
export function whole(memory) {
  const words = memory.byteLength / 4;
  const skip = new Row();
  skip.add(words);
  return { words, skip: Uint8Array.from(skip.bytes), many: new Uint8Array(1), far: new Uint8Array(1), fresh: new Uint32Array(memory) };
}

/** Lists one after the other in one file, with a few words about them before. */
export function bundled(about, lists) {
  const parts = Object.entries(lists).map(([name, list]) => [name, list.constructor.name, list]);
  const head = new TextEncoder().encode(JSON.stringify({ ...about, lists: parts.map(([name, type, { length }]) => [name, type, length]) }));
  const even = (n) => Math.ceil(n / 8) * 8;
  const all = new Uint8Array(parts.reduce((at, [, , list]) => at + even(list.byteLength), even(4 + head.length)));
  new Uint32Array(all.buffer, 0, 1)[0] = head.length;
  all.set(head, 4);
  let at = even(4 + head.length);
  for (const [, , list] of parts) {
    all.set(new Uint8Array(list.buffer, list.byteOffset, list.byteLength), at);
    at += even(list.byteLength);
  }
  return all;
}

const KINDS = { Int8Array, Uint8Array, Uint16Array, Int32Array, Uint32Array, BigInt64Array, Float32Array, Float64Array };

/** The other way round. Each list is its own, so that it can be given to a worker. */
export function unbundled(file) {
  const bytes = file.byteOffset % 8 ? file.slice() : file;
  const length = new Uint32Array(bytes.buffer, bytes.byteOffset, 1)[0];
  const about = JSON.parse(new TextDecoder().decode(bytes.subarray(4, 4 + length)));
  let at = Math.ceil((4 + length) / 8) * 8;
  const lists = {};
  for (const [name, type, n] of about.lists) {
    lists[name] = new KINDS[type](bytes.buffer, bytes.byteOffset + at, n).slice();
    at += Math.ceil(lists[name].byteLength / 8) * 8;
  }
  return { about, lists };
}

/** A number for a file, to tell whether another one was made with it. */
export function printOf(bytes) {
  let h = bytes.length;
  for (let k = 0; k < bytes.length; k++) h = (Math.imul(h, 31) + bytes[k]) | 0;
  return h >>> 0;
}
