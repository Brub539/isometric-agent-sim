// The page: an island that lives, a look into the brain of whoever is tapped, and what was found.

import { KEPT, memory, network } from "./brain.js";
import { el, ready, theme } from "./dom.js";
import { Engine } from "./engine.js";
import { MiniMap } from "./minimap.js";
import { inside } from "./home.js";
import { LIFE_YEAR, SEASONS, STAGES, YEAR } from "./names.js";
import { results } from "./results.js";
import { gestures } from "./gestures.js";
import { Training } from "./training.js";
import { WorldView } from "./world.js";

const $ = (id) => document.getElementById(id);
const SPEEDS = { "1×": 5, "4×": 20, "16×": 80 }; // ticks a second
const ISLAND = { size: 80, people: 70 };
const CATCH_UP = 4; // share of what it is behind a batch that is made up for in a second
const FRAME = 13; // milliseconds a frame may spend on the simulation

const page = { playing: true, speed: 20, owed: 0, seed: 6, thoughts: [], focus: null, map: null };
let engine, view, training;

/** Files packed into the page by web/build.py, or beside it while developing. */
async function load(name) {
  const packed = globalThis.PACKED?.[name];
  if (!packed) return new Uint8Array(await (await fetch(name)).arrayBuffer());
  const raw = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0));
  if (raw[0] !== 0x1f || raw[1] !== 0x8b) return raw;
  const stream = new Blob([raw]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

/** Everything on the page starts anew with an island that has just begun. */
function land() {
  view.begin();
  Object.assign(page, { owed: 0, thoughts: [], map: null, fitted: false, over: false, batch: null });
  visit(-1);
  follow(-1);
  play(true);
}

function begin(seed) {
  page.seed = seed;
  engine.begin({ ...ISLAND, seed }, training.brain);
  land();
}

/** The first island of the batch that is being lived in the background, at the pace of that batch. */
function beginBatch(island, count) {
  engine.beginBatch(island);
  land();
  page.batch = { count, tick: 0 };
}

function play(on) {
  page.playing = on;
  $("play").setAttribute("aria-pressed", String(on));
  $("play").setAttribute("aria-label", on ? "Pause" : "Play");
}

/** Opens the brain of forager i, or closes it with -1. */
function follow(i) {
  view.select(i);
  page.thoughts = [];
  page.focus = null;
  document.body.classList.toggle("watching", i >= 0);
  if (i >= 0) {
    view.camera.size = Math.max(view.camera.size, 46);
    think();
  }
}

/** Opens the home on tile t, or closes it with -1. */
function visit(t) {
  view.home = t;
  document.body.classList.toggle("visiting", t >= 0);
  if (t < 0) return;
  view.camera.size = Math.max(view.camera.size, 46);
  view.camera.aim((t % engine.width) + 0.5, Math.floor(t / engine.width) + 0.5);
}

/** What a tap on the island opens: a person, or else a home, or nothing. */
function tap(x, y) {
  const i = view.at(x, y);
  visit(i >= 0 ? -1 : view.homeAt(x, y));
  follow(i);
}

function think() {
  const tick = engine.thought(view.selected);
  if (tick) page.thoughts.push(tick);
  if (page.thoughts.length > KEPT) page.thoughts.shift();
}

function show(name) {
  document.body.dataset.view = name;
  for (const b of $("views").children) b.setAttribute("aria-pressed", String(b.value === name));
}

/** Runs the ticks that are due; returns how far the clock is on its way to the next one. */
function advance(dt) {
  const behind = page.batch ? page.batch.tick - view.now.tick : 0;
  page.owed += dt * (page.batch ? Math.max(0, behind) * CATCH_UP : page.speed);
  const start = performance.now();
  while (page.owed >= 1 && !page.over && performance.now() - start < FRAME) {
    page.over = engine.tick() === 0;
    page.owed -= 1;
    view.look();
    view.mark(engine.events());
    if (view.home < 0 && document.body.classList.contains("visiting")) visit(-1);
    if (view.selected >= 0) think();
    else if (document.body.classList.contains("watching")) follow(-1);
  }
  if (page.owed > 1) page.owed = 0; // too slow to keep up: never pile up a debt
  return page.owed;
}

let last = 0;
let told = 0;
function frame(ms) {
  requestAnimationFrame(frame);
  const dt = Math.min(0.1, (ms - last) / 1000);
  last = ms;
  if (document.body.dataset.view !== "island") return;
  const blend = page.playing && !page.over ? advance(dt) : 1;
  const [g, wide, high] = ready($("world"));
  if (!wide) return;
  if (!page.fitted) view.camera.fit(wide, high);
  page.fitted = true;
  view.draw(g, wide, high, blend, dt);
  drawMap(blend);
  if (view.selected >= 0) drawBrain(ms);
  else if (view.home >= 0) drawHome(ms);
  if (ms - told > 300) tell((told = ms));
}

function drawMap(blend) {
  const canvas = $("map");
  page.map ||= new MiniMap(view, 150, Math.min(3, devicePixelRatio || 1));
  canvas.hidden = !page.map.needed;
  if (canvas.hidden) return;
  canvas.style.height = `${page.map.high}px`;
  page.map.draw(ready(canvas)[0], blend);
}

function drawBrain(ms) {
  const tick = page.thoughts.at(-1);
  if (!tick) return;
  const weights = engine.weights(view.selected);
  const state = { tick, weights, focus: page.focus, time: ms / 1000 };
  page.unitAt = network(...ready($("network")), theme(), state);
  memory(...ready($("memory")), theme(), { ticks: page.thoughts });
}

function drawHome(ms) {
  const home = view.indoors();
  const title = $("home").querySelector("h1");
  title.textContent = STAGES[Math.floor(home.strength)];
  title.style.setProperty("--family", home.colour);
  page.guestAt = inside(...ready($("home").querySelector("canvas")), theme(), home, ms / 1000);
}

function tell() {
  const { now, selected } = view;
  const alive = now.energy.reduce((n, e) => n + (e > 0), 0);
  const season = SEASONS[Math.floor(((now.tick % YEAR) / YEAR + 0.125) * 4) % 4];
  const batch = page.batch ? `Batch ${page.batch.count}\n` : "";
  $("clock").textContent = `${batch}${season}, year ${Math.floor(now.tick / YEAR) + 1}\n${alive} alive`;
  if (selected < 0) return;
  $("who").textContent = `Age ${Math.floor(now.age[selected] / LIFE_YEAR)}`;
  $("who").style.setProperty("--family", view.families.of(now, selected, selected));
}

function tip(lines, x, y) {
  const box = $("tip");
  box.hidden = !lines;
  if (!lines) return;
  box.textContent = lines.join("\n");
  box.style.left = `${Math.max(6, Math.min(innerWidth - box.offsetWidth - 6, x + 14))}px`;
  box.style.top = `${Math.max(6, y - box.offsetHeight - 14)}px`;
}

function wire() {
  $("play").onclick = () => play(!page.playing);
  $("new").onclick = () => begin(Math.floor(Math.random() * 1e6));
  $("close").onclick = () => follow(-1);
  $("home").querySelector("button").onclick = () => visit(-1);
  $("home").querySelector("canvas").onclick = (e) => follow(page.guestAt?.(e.offsetX, e.offsetY) ?? -1);
  for (const b of $("views").children) b.onclick = () => show(b.value);
  const choose = (name) => {
    page.speed = SPEEDS[name];
    for (const b of $("speeds").children) b.setAttribute("aria-pressed", String(b.textContent === name));
  };
  $("speeds").replaceChildren(
    ...Object.keys(SPEEDS).map((name) => el("button", { onclick: () => choose(name) }, name)),
  );
  choose("4×");
  gestures($("world"), {
    pan: (dx, dy) => ((view.follow = false), view.camera.pan(dx, dy)),
    zoom: (factor, x, y) => view.camera.zoom(factor, x, y),
    tap,
  });
  $("map").onpointerdown = (e) => {
    view.follow = false;
    view.camera.aim(...page.map.under(e.offsetX, e.offsetY));
  };
  $("network").onclick = (e) => {
    const unit = page.unitAt?.(e.offsetX, e.offsetY);
    page.focus = unit === page.focus ? null : unit;
  };
}

/** data/school.bin: how many brains, after how many millions of steps each was saved, then their genes. */
function open(file, genes) {
  const [n] = new Float32Array(file, 0, 1);
  const steps = [...new Float32Array(file, 4, n)];
  const brains = steps.map((_, k) => new Float32Array(file, 4 * (1 + n + k * genes), genes));
  return { steps, brains };
}

async function main() {
  const [wasm, brains, found] = await Promise.all(
    ["engine.wasm", "data/school.bin", "data/results.json"].map(load),
  );
  engine = await Engine.load(wasm);
  view = new WorldView(engine);
  const findings = JSON.parse(new TextDecoder().decode(found));
  results($("results"), findings, tip);
  $("views").hidden = !findings.length;
  wire();
  training = new Training(engine, wasm, open(brains.buffer, engine.calls.genes_each()), {
    restart: () => begin(page.seed),
    show: beginBatch,
    goes: (tick) => page.batch && (page.batch.tick = tick),
  });
  begin(page.seed);
  show("island");
  requestAnimationFrame(frame);
}

main();
