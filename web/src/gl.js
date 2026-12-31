// The little that the island needs of WebGL 2: programs, solids drawn many at a time, pictures of numbers.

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

  /** Moves those rows to the front of which `good` holds, given their first three numbers. Returns how many. */
  first(good) {
    const { numbers, wide, length } = this;
    let front = 0;
    for (let k = 0; k < length; k++) {
      const at = k * wide;
      if (!good(numbers[at], numbers[at + 1], numbers[at + 2])) continue;
      const to = front++ * wide;
      if (to !== at) for (let n = 0; n < wide; n++) [numbers[to + n], numbers[at + n]] = [numbers[at + n], numbers[to + n]];
    }
    return front;
  }

  get filled() {
    return this.numbers.subarray(0, this.length * this.wide);
  }
}

const POINT = [3, 3, 4, 1]; // numbers for the place, normal, paint and part of each corner
const FIRST = POINT.length; // where the numbers of each copy begin

const REACHES = 2.5; // tiles from the spot of a copy to its farthest corner, at most

/** One solid, drawn as many times as there are rows, in a single call. */
export class Model {
  /** `solid`: a Solid of solids.js. `wide`: numbers in a row, read as lists of four. */
  constructor(gl, solid, wide) {
    this.gl = gl;
    this.count = solid.points.length / POINT.reduce((a, b) => a + b);
    this.shapes = gl.createVertexArray();
    this.rows = gl.createBuffer();
    this.copies = 0;
    gl.bindVertexArray(this.shapes);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(solid.points), gl.STATIC_DRAW);
    attributes(gl, 0, POINT, 0);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    attributes(gl, FIRST, Array(Math.ceil(wide / 4)).fill(4), 1);
    gl.bindVertexArray(null);
  }

  /**
   * Each row begins with the spot: x, height and y. With a camera those that only cast their shadows into its
   * picture come last, and are left out when the eye looks.
   */
  load(rows, camera = null) {
    const { gl } = this;
    this.copies = this.shown = rows.length;
    if (!rows.length) return;
    if (camera) this.shown = rows.first((x, height, y) => camera.shows(x, height, y, REACHES));
    gl.bindBuffer(gl.ARRAY_BUFFER, this.rows);
    gl.bufferData(gl.ARRAY_BUFFER, rows.filled, gl.DYNAMIC_DRAW);
  }

  /** `shading`: for the shadows, so with those beside the picture. */
  draw({ shading } = {}) {
    const copies = shading ? this.copies : this.shown;
    if (!copies) return;
    this.gl.bindVertexArray(this.shapes);
    this.gl.drawArraysInstanced(this.gl.TRIANGLES, 0, this.count, copies);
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

  drop() {
    this.gl.deleteVertexArray(this.shape);
    this.buffers.forEach((buffer) => this.gl.deleteBuffer(buffer));
  }

  /** Draws the triangles from corner `first` of the list on. */
  draw(first = 0, count = this.count) {
    this.gl.bindVertexArray(this.shape);
    this.gl.drawElements(this.gl.TRIANGLES, count, this.gl.UNSIGNED_INT, first * 4);
  }

  /** Draws those pieces that `sees` says are in sight; pieces side by side go in one call. */
  drawPieces(all, sees) {
    let run = null;
    for (const { x, y, first, count } of [...all, { count: 0 }]) {
      const seen = count && sees(x, y, PIECE * 0.75);
      if (seen && run) run.count += count;
      else if (seen) run = { first, count };
      if (seen || !run) continue;
      this.draw(run.first, run.count);
      run = null;
    }
  }
}

export const PIECE = 10; // tiles along the side of the pieces of a surface that are left out when out of sight

/** Has `lay` add the triangles of each tile to the list, piece by piece. Returns where each piece lies in it. */
export function pieces({ width, height }, triangles, lay) {
  const all = [];
  for (let y0 = 0; y0 < height; y0 += PIECE)
    for (let x0 = 0; x0 < width; x0 += PIECE) {
      const first = triangles.length;
      for (let y = y0; y < Math.min(height, y0 + PIECE); y++) for (let x = x0; x < Math.min(width, x0 + PIECE); x++) lay(x, y);
      const count = triangles.length - first;
      if (count) all.push({ x: x0 + PIECE / 2, y: y0 + PIECE / 2, first, count });
    }
  return all;
}

/** A picture whose pixels are numbers: colours of tiles, or heights. Each keeps a texture unit of its own. */
export class Picture {
  constructor(gl, unit, wide, high, { heights = false } = {}) {
    Object.assign(this, { gl, unit, wide, high });
    this.format = heights ? [gl.RED, gl.FLOAT] : [gl.RGBA, gl.UNSIGNED_BYTE];
    this.texture = gl.createTexture();
    this.bind();
    const inside = heights ? gl.R32F : gl.RGBA8;
    gl.texImage2D(gl.TEXTURE_2D, 0, inside, wide, high, 0, ...this.format, null);
    smooth(gl, heights ? gl.NEAREST : gl.LINEAR);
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
