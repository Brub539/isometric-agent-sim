// The page: an island that lives, a look into the brain of whoever is tapped, and what was found.

import { KEPT, memory, network } from "./brain.js";
import { el, ready, theme } from "./dom.js";
import { Engine } from "./engine.js";
import { MiniMap } from "./minimap.js";
import { DAY, LIFE_YEAR } from "./names.js";
import { results } from "./results.js";
import { gestures } from "./gestures.js";
import { WorldView } from "./world.js";

const $ = (id) => document.getElementById(id);
const SPEEDS = { "1×": 5, "4×": 20, "16×": 80 }; // ticks a second
const ISLAND = { width: 80, height: 80, slots: 1200, food: 1900, regrow: 2, animals: 72, founders: 220 };
const MUTATION = { rate: 0.01, size: 0.1 };
const FRAME = 13; // milliseconds a frame may spend on the simulation

const page = { playing: true, speed: 20, owed: 0, seed: 6, thoughts: [], focus: null, map: null };
let engine, view, founders;

/** Files packed into the page by web/build.py, or beside it while developing. */
async function load(name) {
  const packed = globalThis.PACKED?.[name];
  if (!packed) return new Uint8Array(await (await fetch(name)).arrayBuffer());
  const raw = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0));
  const stream = new Blob([raw]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

function begin(seed) {
  engine.begin({ ...ISLAND, ...MUTATION, seed }, founders);
  view.begin();
  Object.assign(page, { seed, owed: 0, thoughts: [], map: null, fitted: false, over: false });
  follow(-1);
  play(true);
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
  page.owed += dt * page.speed;
  const start = performance.now();
  while (page.owed >= 1 && !page.over && performance.now() - start < FRAME) {
    page.over = engine.tick() === 0;
    page.owed -= 1;
    view.look();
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

function tell() {
  const { now, selected } = view;
  const alive = now.energy.reduce((n, e) => n + (e > 0), 0);
  $("clock").textContent = `Day ${Math.floor(now.tick / DAY) + 1}\n${alive} alive`;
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
    tap: (x, y) => follow(view.at(x, y)),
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

async function main() {
  const [wasm, genomes, found] = await Promise.all(
    ["engine.wasm", "data/founders.bin", "data/results.json"].map(load),
  );
  engine = await Engine.load(wasm);
  founders = Float32Array.from(new Int16Array(genomes.buffer), (v) => v / 8192);
  view = new WorldView(engine);
  results($("results"), JSON.parse(new TextDecoder().decode(found)), tip);
  wire();
  begin(page.seed);
  show("island");
  requestAnimationFrame(frame);
}

main();
