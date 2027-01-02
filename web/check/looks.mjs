// Lives an island for some days, looks at its busiest places the way a phone would, and counts what would spoil the
// picture: bodies that reach into each other, people one cannot see for the crowd, more bubbles than anybody reads,
// things that have outgrown their place or stand before a door, and more triangles than a phone should be asked for. It
// reads only what would be drawn, and needs no browser. After building the page:
//
//     node web/check/looks.mjs [seed] [days] [tiles along a side]
//
// It ends with an error if one of LIMITS is passed. Whoever changes how something looks runs it before and after.

import fs from "fs";

const [SEED = "3", DAYS = "4.35", TILES = "256"] = process.argv.slice(2);
const DAY = 800; // ticks
const [WIDE, HIGH, DENSE] = [390, 780, 2]; // pixels of a phone's screen, and how many of the canvas lie in each
const NEAR = 9; // tiles across the screen: as most people look
const FARTHER = [20, 45];
const [SETTLES, LOOKS, BETWEEN] = [1.5, 4, 0.7]; // seconds after the eye has moved, looks at each place, and seconds between them
const STORES = 5; // the fullest, which are looked at too
const PICTURES = 20; // in a second
const TICKS = 8; // in a second, at the usual speed
const DEEP = 0.75; // of the sum of two radii: any closer, and one sees them go through each other
const LIMITS = {
  touching: 0.08, // pairs of bodies that reach into each other, for each body in sight
  hidden: 0.11, // the share of all bodies of which less than half shows
  bubbles: 4,
  clogged: 0, // things that stand in the way to a door
  walled: 0.02, // bodies that reach into the wall of a building, for each in sight: some are on the way in, and a herd may stand against one
  outgrown: 0, // loose things that are larger than LARGEST, or stand in a building
  triangles: 700e3, // in one picture, with its shadows
  map: 1000e3, // and when the whole map is in sight
  calls: 190,
};

// What lies or goes about, and may never hide what is around it: tiles from its middle to its farthest side, and how high it is.
// Buildings, walls, boats, trees and rocks have sizes of their own.
const LARGEST = [0.62, 1.05];
const LOOSE = new Set(["Food", "Hay", "Dung", "Weapons", "Buckets", "Plants", "People", "Animals", "Fish", "Bodies", "Diggings", "Turf"]);
const THIN = new Set(["flies", "haze", "poles", "ropes"]); // which hide nothing
const CARRIED = 0.32; // size of the largest bundle of hay that somebody carries
const STORED = new Set(["Food", "Hay"]);

// A page that isn't there, and a graphics chip that only counts.
globalThis.devicePixelRatio = DENSE;
globalThis.matchMedia = () => ({ matches: false });
const drawn = { calls: 0, triangles: 0 };
const counts = (corners, copies) => {
  drawn.calls++;
  drawn.triangles += (corners * copies) / 3;
};
const gl = new Proxy(
  {
    canvas: { width: 0, height: 0, clientWidth: WIDE, clientHeight: HIGH },
    drawArrays: (_, from, corners) => counts(corners, 1),
    drawElements: (_, corners) => counts(corners, 1),
    drawArraysInstanced: (_, from, corners, copies) => counts(corners, copies),
    getProgramParameter: (_, what) => (what === "ACTIVE_UNIFORMS" ? 0 : true),
    getShaderParameter: () => true,
  },
  { get: (known, name) => (name in known ? known[name] : /^[A-Z_\d]+$/.test(name) ? name : () => ({})) },
);

const { Engine } = await import("../src/engine.js");
const { Scene } = await import("../src/scene.js");
const { WorldView } = await import("../src/world.js");
const { Model } = await import("../src/gl.js");
const { outside, seen: before } = await import("../src/room.js");

// Every model remembers how far it reaches from where it is put, and how high.
const { shape } = Model.prototype;
Model.prototype.shape = function measured(solid) {
  if (!this.extent) {
    this.extent = [0, 0];
    for (let k = 0; k < solid.points.length; k += 11) this.extent = [Math.max(this.extent[0], Math.hypot(solid.points[k], solid.points[k + 2])), Math.max(this.extent[1], solid.points[k + 1])];
  }
  return shape.call(this, solid);
};
const at = (path) => new URL(path, import.meta.url);

const engine = await Engine.load(fs.readFileSync(at("../../target/wasm32-unknown-unknown/release/isosim_engine.wasm")));
const school = fs.readFileSync(at("../data/school.bin"));
const genes = engine.calls.genes_each();
const brain = new Float32Array(Uint8Array.from(school.subarray(school.length - 4 * genes)).buffer); // the last is the best
engine.begin({ size: Number(TILES), people: 182, seed: Number(SEED), untrained: 0 }, brain);
for (let left = Math.round(Number(DAYS) * DAY); left > 0; left -= 200) engine.tick(Math.min(200, left));
engine.ask("events");

const [view, scene] = [new WorldView(engine), new Scene(gl)];
view.begin();
view.camera.step(WIDE, HIGH, 0);
scene.begin(view.land);
const kind = (name) => scene.solids.find((one) => one.constructor.name === name);
const [people, animals, talk, hay] = ["People", "Animals", "Talk", "Hay"].map(kind);

let part = 1;
function live(seconds) {
  for (let left = seconds * PICTURES; left > 0; left--) {
    part += TICKS / PICTURES;
    if (part >= 1) {
      part %= 1;
      engine.tick(1);
      view.look();
      view.mark(engine.events());
    }
    view.step(part, 1 / PICTURES);
    view.camera.step(WIDE, HIGH, 1 / PICTURES);
    Object.assign(drawn, { calls: 0, triangles: 0 });
    scene.fit(1);
    scene.draw(view, 1 / PICTURES);
  }
}

/** The places where the most of `all`, each an x and a y, stand within three tiles, far from each other. */
function busiest(all, many) {
  const found = [];
  const around = all.map(([x, y]) => [x, y, all.filter(([u, v]) => Math.abs(u - x) <= 3 && Math.abs(v - y) <= 3).length]).sort((a, b) => b[2] - a[2]);
  for (const one of around) if (found.length < many && found.every(([x, y]) => Math.hypot(x - one[0], y - one[1]) > 14)) found.push(one);
  return found;
}

const each = ({ numbers, length, wide }) => Array.from({ length }, (_, k) => numbers.subarray(k * wide, (k + 1) * wide));

/** Everybody in sight: what it is, where its discs lie, how wide they are, and how high it stands and is. */
function bodies() {
  const all = each(people.rows).filter((row) => row[3] > 0).map((row) => ({ parts: (row[11] > 0.5 ? [-0.28, 0, 0.28] : [0.5 * Math.sin(row[9])]).map((z) => [row[0] + z * row[3] * Math.sin(row[7]), row[2] + z * row[3] * Math.cos(row[7])]), r: 0.27 * row[3], foot: row[1], tall: (row[11] > 0.5 ? 0.35 : 1) * row[3], row, half: (row[11] > 0.5 ? 0.5 : 0.27) * row[3] }));
  animals.kinds.slice(0, 3).forEach(({ rows }) => {
    for (const row of each(rows)) {
      const [s, c] = [Math.sin(row[7]), Math.cos(row[7])];
      const aside = Math.abs(Math.sin(row[7] - view.camera.now.turn));
      all.push({ beast: true, parts: [-0.24, 0, 0.24, 0.62].map((z) => [row[0] + z * row[3] * s, row[2] + z * row[3] * c]), r: 0.17 * row[3], foot: row[1], tall: 0.7 * row[3], row, half: (0.2 + 0.3 * aside) * row[3] });
    }
  });
  return all;
}

const WALLS = { thick: 0.05, eaves: 0.1 }; // tiles from the eaves to the wall at least, and how far in a body may be before it goes through something
/** How many bodies reach into the wall of a building: of those inside, and of those around it. */
function walled(all) {
  const { land, room, now, moves } = view;
  let many = 0;
  for (const { parts, r, row } of all) {
    const home = now.home[land.tile(row[0], row[2])];
    const inside = home >= 0 && now.strength[home] >= 2 && !now.what?.[home];
    const [cx, cy] = inside ? land.place(now.house[home]) : [];
    const half = inside ? moves.within(now, now.house[home]) + WALLS.thick : 0;
    const through = inside
      ? parts.some(([x, y]) => Math.max(Math.abs(x - cx), Math.abs(y - cy)) < 1 && Math.hypot(x - cx, y - cy) + 0.7 * r > half)
      : parts.some(([x, y]) => room.near(x, y).some((plot) => plot.round && outside(plot, x, y) < -WALLS.eaves));
    if (through) many++;
  }
  return many;
}

const STANDS = new Set(["Food", "Hay", "Dung", "Buckets", "Reeds", "Mines", "Trees", "Plants", "Bodies", "Posts"]);
const PASSED = 0.095; // a little more than the size of food on its way from hand to hand
const ROCKS = new Set(["1", "2"]); // which are part of the land
/** All that stands in the way to a door: where, and what it is. */
function clogged() {
  const all = new Map();
  for (const solid of [...scene.solids, scene.dead]) {
    const what = solid.constructor.name;
    if (!STANDS.has(what)) continue;
    for (const [name, , rows] of what === "Mines" ? [["barrel", 0, solid.kinds.barrel.rows]] : drawnBy(solid)) {
      if (THIN.has(name) || ROCKS.has(name)) continue;
      for (const [x, , y, scale] of each(rows)) {
        const plot = Math.abs(scale) > PASSED && view.room.near(x, y).find((one) => one.door && Math.abs(before(one, x, y)[0]) < 0.2 && before(one, x, y)[1] > 0 && before(one, x, y)[1] < 0.8);
        if (plot) all.set(`${what} ${name} at ${x.toFixed(1)} ${y.toFixed(1)}`, `before the door at ${plot.x} ${plot.y}`);
      }
    }
  }
  return all;
}

/** How many pairs of them reach into each other. A child on a back does not count. */
function touching(all) {
  let pairs = 0;
  all.forEach((a, k) => {
    for (const b of all.slice(k + 1)) {
      const rides = Math.hypot(a.row[0] - b.row[0], a.row[2] - b.row[2]) < 0.02 || Math.abs(a.foot - b.foot) > 0.15;
      if (!rides && a.parts.some(([x, y]) => b.parts.some(([u, v]) => Math.hypot(x - u, y - v) < DEEP * (a.r + b.r)))) pairs++;
    }
  });
  return pairs;
}

/** Of how many less than half shows. Each is an upright oval on the screen, and the nearer one covers the farther. */
function hidden(all) {
  const m = view.camera.view;
  const seen = ([x, y, z]) => {
    const [a, b, , d] = [0, 1, 2, 3].map((k) => m[k] * x + m[k + 4] * y + m[k + 8] * z + m[k + 12]);
    return [((a / d + 1) * WIDE) / 4, ((1 - b / d) * HIGH) / 4, d]; // a dot for two pixels each way is enough
  };
  const oval = ({ row, half, tall }, body) => {
    const [[x, foot, far], [, head]] = [seen([row[0], row[1], row[2]]), seen([row[0], row[1] + tall, row[2]])];
    const scale = WIDE / 2 / view.camera.spans;
    return { x, y: (foot + head) / 2, a: half * scale, b: Math.max((foot - head) / 2, 0.6 * half * scale), far, body };
  };
  const ovals = [...all.map((one) => oval(one, true)), ...each(hay.rows).map((row) => oval({ row, half: 0.42 * row[3], tall: 0.6 * row[3] }, false))].sort((a, b) => b.far - a.far);
  const [wide, high] = [WIDE / 2, HIGH / 2];
  const dots = new Int32Array(wide * high).fill(-1);
  const whole = ovals.map(({ x, y, a, b }, n) => {
    let dotted = 0;
    for (let v = Math.max(0, Math.ceil(y - b)); v <= Math.min(high - 1, y + b); v++)
      for (let u = Math.max(0, Math.ceil(x - a)); u <= Math.min(wide - 1, x + a); u++) {
        if (((u - x) / a) ** 2 + ((v - y) / b) ** 2 > 1) continue;
        dots[v * wide + u] = n;
        dotted++;
      }
    return dotted;
  });
  const left = ovals.map(() => 0);
  for (const n of dots) if (n >= 0) left[n]++;
  const shown = ovals.map(({ body }, n) => n * (body && whole[n] > 12 ? 1 : NaN)).filter((n) => n >= 0);
  return [shown.filter((n) => left[n] < whole[n] / 2).length, shown.length];
}

/** Everything in `one` that is drawn many times: its model and its rows, under its name there. */
function drawnBy(one, name = "", deep = 0, found = []) {
  if (!one || typeof one !== "object" || deep > 3 || ArrayBuffer.isView(one) || one === gl || one === view.land) return found;
  if (one.model instanceof Model && one.rows?.numbers) found.push([name, one.model, one.rows]);
  else if (!(one instanceof Model)) for (const [key, inner] of one instanceof Map ? one : Object.entries(one)) drawnBy(inner, /^\d+$/.test(key) ? name : key, deep + 1, found);
  return found;
}

/** Loose things that are too large, or that stand in the walls of a building: where, and what is wrong. */
function outgrown() {
  const all = new Map();
  for (const solid of scene.solids) {
    const what = solid.constructor.name;
    if (!LOOSE.has(what)) continue;
    for (const [name, { extent }, rows] of drawnBy(solid)) {
      if (THIN.has(name)) continue;
      for (const [x, , y, scale] of each(rows)) {
        const [wide, high] = extent.map((far) => far * Math.abs(scale));
        if (wide > LARGEST[0] || high > LARGEST[1]) all.set(`${what} ${name} at ${Math.round(x)} ${Math.round(y)}`, `${wide.toFixed(2)} wide, ${high.toFixed(2)} high`);
        const plot = STORED.has(what) && wide > 0.1 && !(what === "Hay" && scale < CARRIED) && view.room.near(x, y).find((one) => outside(one, x, y) < -0.1);
        if (plot) all.set(`${what} ${name} at ${plot.x} ${plot.y}`, "in a building");
      }
    }
  }
  return all;
}

const { now } = view;
const on = (xs, ys, lives) => Array.from(xs, (x, k) => [x, ys[k], lives(k)]).filter(([, , alive]) => alive);
const crowds = busiest(on(now.px, now.py, (i) => now.energy[i] > 0 && !(now.below?.[i] >= 0)), 3);
const herds = busiest(on(now.ax, now.ay, (a) => now.afood[a] > 0), 2);
const sum = { walled: 0, touching: 0, bodies: 0, hidden: 0, shown: 0 };
const [large, blocked, twice] = [new Map(), new Map(), new Set()];
// What stands there at two looks: when somebody has just built, trees take a moment to step aside.
const block = (where, how) => (twice.has(where) ? blocked.set(where, how) : twice.add(where));
const most = { bubbles: 0, triangles: 0, map: 0, calls: 0 };
for (const [x, y] of [...crowds, ...herds]) {
  for (const span of [NEAR, ...FARTHER]) {
    view.camera.leap({ x, y, turn: Math.PI / 4, tilt: 0.58, far: view.camera.span(span) });
    live(span === NEAR ? SETTLES : 0.2);
    for (let k = 0; span === NEAR && k < LOOKS; k++) {
      live(BETWEEN);
      const all = bodies();
      const [covered, shown] = hidden(all);
      for (const [where, how] of outgrown()) large.set(where, how);
      for (const [where, how] of clogged()) block(where, how);
      sum.walled += walled(all);
      sum.touching += touching(all);
      sum.bodies += all.length;
      sum.hidden += covered;
      sum.shown += shown;
      most.bubbles = Math.max(most.bubbles, talk.said.reduce((many, { rows }) => many + rows.length, 0));
    }
    most.triangles = Math.max(most.triangles, drawn.triangles);
    most.calls = Math.max(most.calls, drawn.calls);
  }
}

// And where there is most food, which the crowds may not be near.
const full = [...now.places.pile].sort((a, b) => now.pile[b] - now.pile[a]).slice(0, STORES);
for (const t of full) {
  const [x, y] = view.land.centre(t);
  view.camera.leap({ x, y, turn: Math.PI / 4, tilt: 0.58, far: view.camera.span(NEAR) });
  live(0.3);
  for (const [where, how] of outgrown()) large.set(where, how);
  for (let k = 0; k < 2; k++) {
    for (const [where, how] of clogged()) block(where, how);
    live(1.3);
  }
}

view.camera.fit();
live(0.3);
[most.map, most.calls] = [drawn.triangles, Math.max(most.calls, drawn.calls)];

const found = { touching: sum.touching / sum.bodies, hidden: sum.hidden / sum.shown, outgrown: large.size, clogged: blocked.size, walled: sum.walled / sum.bodies, ...most };
console.log(`Seed ${SEED}, ${TILES} tiles, day ${DAYS}: ${now.energy.filter((left) => left > 0).length} people, ${sum.bodies / (LOOKS * (crowds.length + herds.length))} bodies in a picture`);
for (const [name, limit] of Object.entries(LIMITS)) console.log(`${found[name] > limit ? "TOO MUCH" : "fine    "}  ${name.padEnd(10)} ${+found[name].toFixed(3)}  (at most ${limit})`);
for (const [where, how] of [...[...large].slice(0, 12), ...[...blocked].slice(0, 12)]) console.log(`  ${where}: ${how}`);
process.exitCode = Object.entries(LIMITS).some(([name, limit]) => found[name] > limit) ? 1 : 0;
