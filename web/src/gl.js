// The little that the island needs of WebGL 2: programs, solids drawn many at a time, pictures of numbers.

import { lighter } from "./lighter.js";

const HEAD = `#version 300 es
precision highp float;
precision highp sampler2DShadow;
`;

/** The context of a canvas, or null where there is no WebGL 2. */
export function connect(canvas) {
  const wishes = { alpha: false, antialias: true, powerPreference: "high-performance" };
  return canvas.getContext("webgl2", wishes);
}

function compile(gl, kind, text) {
  const shader = gl.createShader(kind);
  gl.shaderSource(shader, HEAD + text);
  gl.compileShader(shader);
  if (gl.getShaderParameter(shader, gl.COMPILE_STATUS)) return shader;
  throw new Error(`${gl.getShaderInfoLog(shader)}\n${text}`);
}

/** How a uniform of each type is set. */
const SET = {
  FLOAT: (gl, at, v) => gl.uniform1f(at, v),
  FLOAT_VEC2: (gl, at, v) => gl.uniform2fv(at, v),
  FLOAT_VEC3: (gl, at, v) => gl.uniform3fv(at, v),
  FLOAT_VEC4: (gl, at, v) => gl.uniform4fv(at, v),
  FLOAT_MAT4: (gl, at, v) => gl.uniformMatrix4fv(at, false, v),
};

export class Program {
  constructor(gl, vertex, fragment) {
    const program = gl.createProgram();
    gl.attachShader(program, compile(gl, gl.VERTEX_SHADER, vertex));
    gl.attachShader(program, compile(gl, gl.FRAGMENT_SHADER, fragment));
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
      throw new Error(gl.getProgramInfoLog(program));
    }
    Object.assign(this, { gl, program, uniforms: [] });
    const count = gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS);
    const type = (code) => Object.keys(SET).find((name) => gl[name] === code);
    for (let k = 0; k < count; k++) {
      const { name, type: code } = gl.getActiveUniform(program, k);
      const at = gl.getUniformLocation(program, name);
      this.uniforms.push({ name, at, set: SET[type(code)] });
    }
  }

  /** Makes this the program in use. `values`, by name, may hold more than it asks for. */
  use(values) {
    const { gl } = this;
    gl.useProgram(this.program);
    for (const { name, at, set } of this.uniforms) {
      const value = values[name];
      if (value === undefined) throw new Error(`nobody said what ${name} is`);
      if (set) set(gl, at, value);
      else gl.uniform1i(at, value.unit); // a picture
    }
  }
}

/** A list of numbers in rows, that grows as rows are added and is used again for the next frame. */
export class Rows {
  constructor(wide) {
    this.wide = wide;
    this.numbers = new Float32Array(wide * 64);
    this.length = 0;
  }

  clear() {
    this.length = 0;
  }

  /** Written number by number: this runs for everything there is to see in every frame, and lists cost time. */
  add() {
    const at = this.length * this.wide;
    if (at + this.wide > this.numbers.length) {
      const more = new Float32Array(this.numbers.length * 2);
      more.set(this.numbers);
      this.numbers = more;
    }
    const { numbers } = this;
    for (let k = 0; k < arguments.length; k++) numbers[at + k] = arguments[k];
    this.length++;
  }

  /** Adds the rows of another list from one to before another. */
  copy(all, from, to) {
    const { wide } = this;
    const need = (this.length + to - from) * wide;
    if (need > this.numbers.length) {
      const more = new Float32Array(Math.max(need, this.numbers.length * 2));
      more.set(this.numbers);
      this.numbers = more;
    }
    this.numbers.set(all.subarray(from * wide, to * wide), this.length * wide);
    this.length += to - from;
  }

  /** Moves those rows to the front of which `good` holds, given their first three numbers. Returns how many. */
  first(good) {
    const { numbers, wide, length } = this;
    let front = 0;
    for (let k = 0; k < length; k++) {
      const at = k * wide;
      if (!good(numbers[at], numbers[at + 1], numbers[at + 2])) continue;
      const to = front++ * wide;
      if (to === at) continue;
      for (let n = 0; n < wide; n++) {
        const kept = numbers[to + n];
        numbers[to + n] = numbers[at + n];
        numbers[at + n] = kept;
      }
    }
    return front;
  }

  get filled() {
    return this.numbers.subarray(0, this.length * this.wide);
  }
}

const POINT = [3, 3, 4, 1]; // numbers for the place, normal, paint and part of each corner
const FIRST = POINT.length; // where the numbers of each copy begin

export const drawn = { triangles: 0 }; // so far, by all solids and surfaces. Whoever wants to know how many a picture takes sets it to 0 before

export const REACHES = 2.5; // tiles from the spot of a copy to its farthest corner, at most

// Pixels to a tile below which a solid is drawn with fewer corners, and the share of them that is left then. Shadows are
// drawn from the next one: nobody counts the corners of a shadow.
const LEVELS = [{ below: 32, share: 0.55, thin: 0 }, { below: 12, share: 0.3, thin: 0.03 }, { below: 6, share: 0.12, thin: 0.06 }];
const FEW = 40; // triangles: with no more than that it stays as it is

/** One solid, drawn as many times as there are rows, in a single call. */
export class Model {
  /** `solid`: a Solid of solids.js. `wide`: numbers in a row, read as lists of four. `like`: another model of the same
   * things, simpler or finer, that has their rows already. */
  constructor(gl, solid, wide, like = null) {
    Object.assign(this, { gl, like, wide, copies: 0, rows: like ? like.rows : gl.createBuffer() });
    this.levels = [this.shape(solid)];
    if (this.levels[0].count > 3 * FEW && solid.nets?.length) for (const { share, thin } of LEVELS) this.levels.push(() => this.shape(lighter(solid, share, thin)));
  }

  /** Corners as the graphics chip keeps them. */
  shape({ points }) {
    const { gl, wide } = this;
    const shapes = gl.createVertexArray();
    gl.bindVertexArray(shapes);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(points), gl.STATIC_DRAW);
    attributes(gl, 0, POINT, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    attributes(gl, FIRST, Array(Math.ceil(wide / 4)).fill(4), 1);
    gl.bindVertexArray(null);
    return { shapes, count: points.length / POINT.reduce((a, b) => a + b) };
  }

  /** The corners for so many pixels to a tile. Those for far off are made once somebody looks from there. */
  level(near, shading) {
    let k = near === undefined ? 0 : LEVELS.reduce((all, { below }) => all + (near < below ? 1 : 0), shading ? 1 : 0);
    k = Math.min(k, this.levels.length - 1);
    if (typeof this.levels[k] === "function") this.levels[k] = this.levels[k]();
    return this.levels[k];
  }

  /**
   * Each row begins with the spot: x, height and y. With a camera those that only cast their shadows into its
   * picture come last, and are left out when the eye looks. `shown`: how many come first, where that is known.
   */
  load(rows, camera = null, shown = undefined) {
    const { gl } = this;
    this.copies = this.shown = rows.length;
    if (!rows.length) return;
    if (shown !== undefined) this.shown = shown;
    else if (camera) this.shown = rows.first((x, height, y) => camera.shows(x, height, y, REACHES));
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    gl.bufferData(gl.ARRAY_BUFFER, rows.filled, gl.DYNAMIC_DRAW);
  }

  /** `shading`: for the shadows, so with those beside the picture. */
  draw({ shading, near } = {}) {
    const { copies: all, shown } = this.like ?? this;
    const copies = shading ? all : shown;
    if (!copies) return;
    const { shapes, count } = this.level(near, shading);
    this.gl.bindVertexArray(shapes);
    drawn.triangles += (count / 3) * copies;
    this.gl.drawArraysInstanced(this.gl.TRIANGLES, 0, count, copies);
  }
}

/** Names the numbers that lie one after another in the buffer in use, each `every` copy a new row. */
function attributes(gl, first, sizes, every) {
  const stride = sizes.reduce((a, b) => a + b) * 4;
  let at = 0;
  sizes.forEach((size, k) => {
    gl.enableVertexAttribArray(first + k);
    gl.vertexAttribPointer(first + k, size, gl.FLOAT, false, stride, at);
    gl.vertexAttribDivisor(first + k, every);
    at += size * 4;
  });
}

/** A surface that stays where it is: corners with `sizes` numbers each, and three corners a triangle. */
export class Surface {
  constructor(gl, sizes, corners, triangles) {
    this.gl = gl;
    this.shape = gl.createVertexArray();
    this.buffers = [gl.createBuffer(), gl.createBuffer()];
    this.load(new Float32Array(corners), new Uint32Array(triangles));
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffers[0]);
    attributes(gl, 0, sizes, 0);
    gl.bindVertexArray(null);
  }

  /** Puts others in the place of all its corners and triangles. */
  load(corners, triangles) {
    const { gl } = this;
    this.count = triangles.length;
    gl.bindVertexArray(this.shape);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffers[0]);
    gl.bufferData(gl.ARRAY_BUFFER, corners, gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, this.buffers[1]);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, triangles, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
  }

  /** Puts others in the place of those corners from number `at` on. */
  put(at, corners) {
    const { gl } = this;
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffers[0]);
    gl.bufferSubData(gl.ARRAY_BUFFER, at * 4, corners);
  }

  drop() {
    this.gl.deleteVertexArray(this.shape);
    this.buffers.forEach((buffer) => this.gl.deleteBuffer(buffer));
  }

  /** Draws the triangles from corner `first` of the list on. */
  draw(first = 0, count = this.count) {
    this.gl.bindVertexArray(this.shape);
    drawn.triangles += count / 3;
    this.gl.drawElements(this.gl.TRIANGLES, count, this.gl.UNSIGNED_INT, first * 4);
  }

  /** Draws those pieces that `sees` says are in sight; pieces side by side go in one call. */
  drawPieces(all, sees) {
    for (const { first, count } of runs(all, ({ x, y }) => sees(x, y, PIECE * 0.75), SKIPS)) this.draw(first, count);
  }
}

const SKIPS = 3000; // corners that are sooner drawn unseen than left out by one more call

/** Those pieces of a list that are seen, in as few stretches of it as it takes: what lies side by side goes in one call, and
 * so does what nobody sees between two of them, if that is no more than `spare`. */
export function runs(pieces, seen, spare = 0) {
  const all = [];
  for (const piece of pieces) {
    if (!piece.count || !seen(piece)) continue;
    const last = all[all.length - 1];
    if (last && piece.first - last.first - last.count <= spare) last.count = piece.first + piece.count - last.first;
    else all.push({ first: piece.first, count: piece.count });
  }
  return all;
}

export const PIECE = 10; // tiles along the side of the pieces of a surface that are left out when out of sight

/** Where square x, y comes on a line that winds through all of them (Hilbert's), so that those in one picture mostly follow
 * one another, and a few calls draw them. */
function winding(x, y) {
  let far = 0;
  for (let half = 32; half > 0; half >>= 1) {
    const [a, b] = [x & half ? 1 : 0, y & half ? 1 : 0];
    far += half * half * ((3 * a) ^ b);
    if (!b) {
      if (a) [x, y] = [63 - x, 63 - y];
      [x, y] = [y, x];
    }
  }
  return far;
}

/** A surface made of flat pieces that are laid square by square, PIECE tiles across. Where the land changes only
 * the squares around that are laid anew. */
export class Patches {
  /** `sizes`: the numbers of a corner. `lay(net, t, x, y)` adds what lies on a tile with `quad`. */
  constructor(gl, sizes, lay) {
    Object.assign(this, { gl, sizes, lay, wide: sizes.reduce((a, b) => a + b) });
  }

  /** `beyond`: lays what lies around the map, which is always drawn. */
  begin(land, beyond) {
    this.surface?.drop();
    this.surface = new Surface(this.gl, this.sizes, [], []);
    this.parts = new Map();
    const squares = [];
    for (let y = 0; y < land.height; y += PIECE) for (let x = 0; x < land.width; x += PIECE) squares.push([x, y, winding(x / PIECE, y / PIECE)]);
    for (const [x, y] of squares.sort((a, b) => a[2] - b[2])) this.square(land, x, y);
    this.last = { corners: [], x: 0, y: 0 };
    beyond?.(this.last);
    this.join();
  }

  square(land, x0, y0) {
    const { width: w, height: h } = land;
    const net = { corners: [], x: x0 + PIECE / 2, y: y0 + PIECE / 2 };
    for (let y = y0; y < Math.min(h, y0 + PIECE); y++) for (let x = x0; x < Math.min(w, x0 + PIECE); x++) this.lay(net, y * w + x, x, y);
    net.corners = new Float32Array(net.corners);
    this.parts.set(y0 * w + x0, net);
  }

  /** Lays anew whatever lies on these tiles or beside them. */
  renew(land, tiles) {
    const { width: w, height: h } = land;
    const squares = new Set();
    for (const t of tiles)
      for (const [i, j] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) {
        const [x, y] = [Math.min(w - 1, Math.max(0, (t % w) + i)), Math.min(h - 1, Math.max(0, ((t / w) | 0) + j))];
        squares.add((y - (y % PIECE)) * w + x - (x % PIECE));
      }
    let fits = true;
    for (const t of squares) {
      const { at, room } = this.parts.get(t);
      this.square(land, t % w, (t / w) | 0);
      const part = Object.assign(this.parts.get(t), { at, room });
      fits &&= part.corners.length <= room;
      if (fits) this.surface.put(at, this.filled(part));
    }
    if (!fits) this.join();
  }

  /** The corners of a square, and nothing in the rest of its room. */
  filled({ corners, room }) {
    const all = new Float32Array(room);
    all.set(corners);
    return all;
  }

  /** Makes one surface of all squares, each with some room to spare. Every four corners are a quad, of two triangles. */
  join() {
    const parts = [...this.parts.values(), this.last];
    const quad = 4 * this.wide;
    let at = 0;
    for (const part of parts) {
      const quads = part.corners.length / quad;
      part.at = at;
      part.room = quads && part !== this.last ? (Math.ceil(quads * SPARE) + 16) * quad : part.corners.length;
      at += part.room;
    }
    const all = new Float32Array(at);
    for (const part of parts) all.set(part.corners, part.at);
    const quads = at / quad;
    const triangles = new Uint32Array(quads * 6);
    for (let q = 0; q < quads; q++) for (let k = 0; k < 6; k++) triangles[q * 6 + k] = q * 4 + SPLIT[k];
    this.pieces = parts.map(({ x, y, at, room }) => ({ x, y, first: (at / quad) * 6, count: (room / quad) * 6 }));
    this.beyond = this.pieces.pop();
    this.pieces = this.pieces.filter(({ count }) => count);
    this.surface.load(all, triangles);
  }

  /** `sees` says whether a round piece of land is in sight. */
  draw(sees) {
    this.surface.drawPieces(this.pieces, sees);
    if (this.beyond.count) this.surface.draw(this.beyond.first, this.beyond.count);
  }
}
const SPARE = 1.25; // times the room that a square of the surface needs, it gets
const SPLIT = [0, 1, 2, 0, 2, 3]; // the corners of a quad, in turn around it

/** A picture whose pixels are the colours of tiles. Each keeps a texture unit of its own. */
export class Picture {
  constructor(gl, unit, wide, high) {
    Object.assign(this, { gl, unit, wide, high });
    this.format = [gl.RGBA, gl.UNSIGNED_BYTE];
    this.texture = gl.createTexture();
    this.bind();
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, wide, high, 0, ...this.format, null);
    smooth(gl, gl.LINEAR);
  }

  bind() {
    this.gl.activeTexture(this.gl.TEXTURE0 + this.unit);
    this.gl.bindTexture(this.gl.TEXTURE_2D, this.texture);
  }

  load(numbers) {
    const { gl } = this;
    this.bind();
    gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, 0, this.wide, this.high, ...this.format, numbers);
  }

  drop() {
    this.gl.deleteTexture(this.texture);
  }
}

function smooth(gl, filter) {
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
}

/** How far the sun sees: whatever lies deeper is in the shade. */
export class Shade {
  constructor(gl, unit, size) {
    Object.assign(this, { gl, unit, size, texture: gl.createTexture() });
    gl.activeTexture(gl.TEXTURE0 + unit);
    gl.bindTexture(gl.TEXTURE_2D, this.texture);
    const kind = [gl.DEPTH_COMPONENT, gl.UNSIGNED_INT];
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.DEPTH_COMPONENT24, size, size, 0, ...kind, null);
    smooth(gl, gl.LINEAR);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    this.frame = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.frame);
    const [target, depth] = [gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT];
    gl.framebufferTexture2D(target, depth, gl.TEXTURE_2D, this.texture, 0);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }

  /** Draws into the shade instead of onto the screen. */
  within(draw) {
    const { gl } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.frame);
    gl.viewport(0, 0, this.size, this.size);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    draw();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null);
  }
}
