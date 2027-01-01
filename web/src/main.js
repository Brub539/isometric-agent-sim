// The page: an island that lives, a look into the brain of whoever is tapped, and what was found.

import { KEPT, memory, network } from "./brain.js";
import { Beside } from "./beside.js";
import { Diary, clock, untilTurn } from "./diary.js";
import { el, ready, theme } from "./dom.js";
import { aboutHome, aboutPerson, aboutTile, fullName, spread } from "./owners.js";
import { DEDICATE, FOUND, MEAL_A_DAY, OFFERS, SAYS, WAGES, aboutStore, canGive, forVillage, storeAt, stores } from "./village.js";
import { connect } from "./gl.js";
import { Limiting, aboutPlaces } from "./limits.js";
import { MiniMap } from "./minimap.js";
import { Placing } from "./placing.js";
import { Sizes } from "./sizes.js";
import { HUT } from "./house.js";
import { ADULT, DAY, GOALS, LIFE_YEAR, SEASONS, STEPS, YEAR, goal, ripeness } from "./names.js";
import { Pace } from "./pace.js";
import { Pulse } from "./pulse.js";
import { results } from "./results.js";
import { Scene } from "./scene.js";
import { SHAPES, Shaping } from "./shaping.js";
import { gestures } from "./gestures.js";
import { outdoors } from "./settlements.js";
import { Training } from "./training.js";
import { WANTS, WorldView } from "./world.js";

const $ = (id) => document.getElementById(id);
const FIRST = "island"; // what one sees when the page opens
const SPEEDS = [1, 4, 16, 32, 64, 128];
const USUAL = 8; // ticks a second
const SLOWER = 0.9; // of the speed that was chosen: from here on it says how fast it really goes
const ISLAND = { size: 128, people: 182 };
const NEAR = 9; // tiles across the screen around someone who is followed, at most
const INDOORS = { spans: 3.2, tilt: 0.85 }; // and around a home that is open, seen from higher up
const LANDING = { wide: 17, tall: 9.5 }; // and around a band when it lands, by the shape of the screen
const CROWDED = 480; // pixels of height below which the small map would cover too much of the island
const READING = 4000; // milliseconds for which it says whose land was tapped
const CLOSE = 2.5; // tiles between plants of one field
const FIELDS = 6; // how many one can go to
const MAP = 140; // pixels along the side of the small map

const page = { playing: true, speed: 1, seed: 15, thoughts: [], focus: null, map: null };
let engine, view, scene, training, pulse, shaping, placing, limiting, sizes;
const pace = new Pace();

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
  $("farm").setAttribute("aria-pressed", "false");
  view.begin();
  scene.begin(view.land);
  pulse.stop();
  Object.assign(page, { thoughts: [], map: null, fitted: false, leaving: false });
  visit(-1);
  follow(-1);
  play(true);
}

async function begin(seed, sizes = page.sizes) {
  Object.assign(page, { seed, sizes, leaving: true });
  if (!(await engine.begin({ ...ISLAND, seed, sizes }, training.brain))) return;
  land();
  await limiting?.again();
}

/** An island out of the training: its story is told again, up to where it is, and from there it lives on. */
async function enter(told, back) {
  visiting(true);
  $("hour").hidden = $("sky").hidden = true;
  $("told").textContent = "Going there";
  page.leaving = true;
  const there = await engine.beginStory(told, (part) => ($("told").textContent = `Going there\n${Math.round(100 * part)}%`));
  if (!there) return;
  land();
  $("back").onclick = () => (visiting(false), back());
}

function visiting(on) {
  document.body.classList.toggle("visiting", on);
  $("back").hidden = !on;
  if (on) show("island");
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
  page.focus = page.weights = null;
  page.diary = new Diary();
  $("diary").replaceChildren();
  document.body.classList.toggle("watching", i >= 0);
  if (i >= 0) {
    view.camera.fly({ far: Math.min(view.camera.goal.far, view.camera.span(NEAR)) });
    ponder(i);
  }
}

/** Flies to the home on tile t and lifts its roof, or closes it with -1. */
function visit(t) {
  view.home = t;
  $("reply").textContent = "";
  if (t < 0) return;
  const { camera, land } = view;
  const [x, y] = land.place(t);
  camera.fly({ x, y, far: camera.span(INDOORS.spans), tilt: INDOORS.tilt });
}

/** What a tap on the island opens: a person, or else a home, or else whose land it is there. */
function tap(x, y) {
  if (placing.on) return placing.judge(view.camera.tileAt(x, y));
  if (shaping.tool) return shape(view.camera.tileAt(x, y));
  const i = view.at(x, y);
  const home = i >= 0 ? -1 : view.homeAt(x, y);
  // Whoever has somebody or a home open closes that first.
  const closes = view.selected >= 0 || view.home >= 0;
  visit(home);
  follow(i);
  tellHome();
  tellLand(i < 0 && home < 0 && !closes ? [x, y] : null);
}

/** What lies under a point of the screen, or else the land there, and whose it is, for a while. */
function tellLand(at) {
  clearTimeout(page.tellingLand);
  const { land, groups, camera } = view;
  const t = at && land.tile(...camera.under(...at));
  if (!groups.land || t === null || land.offshore[t] !== 0) return tip(null);
  const lines = aboutTile(view.now, t) ?? groups.tell(t, land.width) ?? [];
  if (lines.length) tip(lines, ...at);
  else tip(null);
  page.tellingLand = setTimeout(() => tip(null), READING);
  tellPlaces(t, lines, at);
}

/** Adds how many people have a place at what was tapped. */
async function tellPlaces(t, lines, at) {
  const { tellingLand } = page;
  if (!(await engine.more(["places", t]))) return;
  const about = aboutPlaces(engine.ask("places", t));
  if (about && tellingLand === page.tellingLand) tip([about, ...lines], ...at);
}

/** Uses the tool that was picked on tile t, and shows at once what comes of it. */
async function shape(t) {
  view.marked = t;
  const { tool } = shaping;
  const came = await engine.shape(SHAPES[tool], t, about());
  if (!came) return;
  look();
  if (shaping.tool === tool) shaping.tell(t, view.land, came);
}

/** Shows at once what came of a change, and whether it was made. */
function seen(came) {
  if (!came) return false;
  look();
  return came.done;
}

/** Asks for the brain of forager i. Its connections stay as they are for life; its thoughts come with every look. */
async function ponder(i) {
  const { uid } = view;
  if (!(await engine.more(["thought", i], ["wires", i])) || view.selected !== i || view.uid !== uid) return;
  page.weights = engine.weights(i);
  if (!page.thoughts.length) think();
}

function think() {
  const tick = engine.thought(view.selected);
  // It is only asked now and then: in between it does what it set out to do.
  if (tick && tick.said[3] !== page.thoughts.at(-1)?.said[3]) page.thoughts.push(tick);
  if (page.thoughts.length > KEPT) page.thoughts.shift();
  const { now, land, selected } = view;
  if (page.diary.read(now, selected, land)) write();
}

/** The lines of the diary, the newest first. */
function write() {
  const lines = page.diary.lines.toReversed();
  $("diary").replaceChildren(...lines.map(({ hour, text }) => el("li", {}, el("time", {}, hour), text)));
}

function show(name) {
  if (name === "sizes") sizes.show();
  document.body.dataset.view = name;
  for (const b of $("views").children) b.setAttribute("aria-pressed", String(b.value === name));
}

/** What comes of the ticks since the last look: shown, and noted where somebody is followed. */
function look() {
  view.look();
  view.mark(engine.events());
  placing?.look(false, view.now.tick);
  if (view.selected >= 0) think();
  else if (document.body.classList.contains("watching")) follow(-1);
}

/** What a look has to tell besides, for the brain that is open. */
const about = () => (view.selected >= 0 ? [["thought", view.selected]] : []);

let last = 0;
let told = 0;
function frame(ms) {
  requestAnimationFrame(frame);
  const dt = Math.min(0.1, (ms - last) / 1000);
  last = ms;
  if (document.body.dataset.view === "train") training.draw(ms);
  if (document.body.dataset.view === "sizes") sizes.draw(dt);
  if (document.body.dataset.view !== "island" || page.leaving) return;
  const blend = page.playing && !pulse.over ? pulse.go(dt, page.speed * USUAL, about(), look) : 1;
  const { clientWidth: wide, clientHeight: high } = $("world");
  if (!wide) return;
  view.step(blend, dt);
  view.camera.step(wide, high, dt);
  if (!page.fitted) greet();
  scene.fit(pace.after(dt));
  scene.draw(view, dt);
  drawMap();
  if (view.selected >= 0) drawBrain(ms);
  if (ms - told > 300) tell((told = ms));
}

/** Begins close to some of those who have just landed. */
function greet() {
  const { camera, land, now } = view;
  camera.fit();
  const place = outdoors(now, land);
  const spans = LANDING[camera.high > camera.wide ? "tall" : "wide"];
  if (place) camera.leap({ ...place, far: camera.span(spans) });
  page.fitted = true;
}

function drawMap() {
  const canvas = $("map");
  page.map ||= new MiniMap(view, scene.ground, MAP);
  canvas.hidden = !page.map.needed || (view.selected >= 0 && view.camera.high < CROWDED);
  if (!canvas.hidden) page.map.draw(ready(canvas)[0]);
}

function drawBrain(ms) {
  const tick = page.thoughts.at(-1);
  const { weights } = page;
  if (!tick || !weights) return;
  const state = { tick, weights, focus: page.focus, time: ms / 1000 };
  page.unitAt = network(...ready($("network")), theme(), state);
  memory(...ready($("memory")), theme(), { ticks: page.thoughts });
}

/** The shares of grown people who are asleep, and under the roof of a hut or house, as a line to read. */
function sheltered() {
  const { now, land } = view;
  let [all, under, asleep] = [0, 0, 0];
  for (let i = 0; i < now.px.length; i++) {
    if (now.energy[i] <= 0 || now.age[i] < ADULT) continue;
    all++;
    if (now.asleep[i] > 0) asleep++;
    if (now.strength[now.home[land.tile(now.px[i], now.py[i])]] >= HUT) under++;
  }
  return all ? `\n${Math.round((100 * asleep) / all)}% asleep, ${Math.round((100 * under) / all)}% under a roof` : "";
}

/** How fast the days really go by where they can't go as fast as they should. */
function slower() {
  const real = pulse.real / USUAL;
  if (!page.playing || pulse.over || !real || real >= SLOWER * page.speed) return "";
  return `\nGoing at ${real < 10 ? real.toFixed(1) : Math.round(real)}×, the most this device can`;
}

/** What the fields are at, in the days when that matters. */
function fields(now) {
  const all = now.grain?.reduce((sum, some, k) => sum + (now.biomass[k] > 0 ? some : 0), 0) ?? 0;
  return all > 5 && ripeness(now.tick) === 1 ? "\nThe grain is ripe" : "";
}

function tell() {
  const { now, selected } = view;
  const alive = now.energy.reduce((n, e) => n + (e > 0), 0);
  const season = SEASONS[Math.floor(((now.tick % YEAR) / YEAR + 0.125) * 4) % 4];
  const people = alive ? `${alive} alive` : "Everyone has died";
  $("told").textContent = `${season}, year ${Math.floor(now.tick / YEAR) + 1}${fields(now)}\n${people}${alive ? sheltered() : ""}${slower()}`;
  $("hour").hidden = $("sky").hidden = false;
  if (now.grain?.some((some) => some > 0)) page.harvests = true; // not every world has a harvest
  $("fields").hidden = $("farm").hidden = !page.harvests;
  $("hour").firstChild.textContent = clock(now.tick);
  $("hour").lastChild.textContent = untilTurn(now.tick);
  $("sky").firstChild.style.left = `${(100 * (now.tick % DAY)) / DAY}%`;
  tellHome();
  if (selected < 0) return;
  $("who").textContent = `${fullName(now, selected)}, ${Math.floor(now.age[selected] / LIFE_YEAR)}`;
  $("kin").textContent = [aboutPerson(now, selected), ...forVillage(now, selected)].join(", ");
  $("aim").textContent = aim(now, selected);
  $("ask").hidden = now.age[selected] < ADULT / 2; // children can't be asked yet
  $("who").style.setProperty("--group", view.groups.of(now, selected, selected));
}

/** What somebody set out to do, and how far it is with that. */
function aim(now, i) {
  if (now.asleep[i] > 0) return "Asleep";
  const step = STEPS[now.stage[i]];
  return `${GOALS[now.aim[i]][1]}${step ? `, ${step}` : ""}${now.ordered[i] ? " because you asked" : ""}`;
}

/** What one can ask somebody to do. They go about it like anybody else, and drop it only if their life is at stake. */
const ASKS = ["Iron edge", "Barrel", "Bow", "Spear", "Stone tool", "Build a home", "Set stone", "Raise a wall", "Mark the land", "Firewood", "Light a fire", "Gather food", "Put things by", "Hunt", "Tend plants", "Plant trees", "Go along"];

const NEEDS_HOME = new Set(["Barrel", "Set stone", "Firewood", "Put things by"]);

async function askFor(name) {
  const { selected, uid } = view;
  if (selected < 0) return;
  const call = ["order", selected, goal(name)];
  const came = (await engine.more(call)) && engine.ask(...call)?.[0] > 0;
  if (view.uid !== uid) return;
  $("aim").textContent = came ? `${GOALS[goal(name)][1]} because you asked` : NEEDS_HOME.has(name) ? "They need a home of their own for that" : "There is nowhere near to do that";
  told = performance.now() + 1500; // let that be read
}

/** Whose the open home is, and what they have. */
function tellHome() {
  const { now, home, selected } = view;
  $("house").hidden = home < 0 || selected >= 0;
  if ($("house").hidden) return;
  const h = now.home[home];
  const store = storeAt(now, home);
  const { name, lines } = store >= 0 ? aboutStore(now, store) : aboutHome(now, h, clock);
  $("house").firstElementChild.textContent = name;
  $("house").firstElementChild.style.setProperty("--group", view.groups.colour(view.groups.homes.get(home) ?? -1));
  $("theirs").hidden = view.family < 0 || store >= 0;
  $("dedicate").hidden = store >= 0 || !canGive(now, h, HUT);
  $("village").hidden = store < 0;
  $("house").querySelector("dl").replaceChildren(...lines.flatMap(([label, text]) => [el("dt", {}, label), el("dd", {}, text)]));
}

/** Asks something of the home or the village whose panel is open, and says what came of it. */
async function askVillage(what, says) {
  const came = await engine.shape(what, view.home, about());
  if (!came) return;
  look();
  $("reply").textContent = says?.[came.done ? 0 : 1] ?? "";
  tellHome();
}

/** Goes from store to store. Where there is none yet, the best hut on the island becomes one. */
async function meet() {
  let all = stores(view.now);
  const founds = !all.length;
  if (founds) {
    if (!(await engine.shape(FOUND, 0, about()))) return;
    look();
    all = stores(view.now);
  }
  if (!all.length) {
    const { left, top } = $("meet").getBoundingClientRect();
    tip([SAYS.Found[1]], left, top);
    clearTimeout(page.tellingLand);
    page.tellingLand = setTimeout(() => tip(null), 2 * READING);
    return;
  }
  follow(-1);
  visit(all[(all.indexOf(view.home) + 1) % all.length]);
  if (founds) $("reply").textContent = SAYS.Found[0];
  tellHome();
}

/** Fields that lie close together, the largest first: where, how many tiles, and the grain that stands there. */
function fieldsOf(now, land) {
  const all = [...now.plant.keys()].filter((f) => now.biomass[f] > 0 && now.grain[f] > 0.2);
  const around = all.map((f) => ({ at: land.centre(now.plant[f]), grain: now.grain[f] }));
  const groups = [];
  while (around.length) {
    const [group, edge] = [[], [around.pop()]];
    while (edge.length) {
      const one = edge.pop();
      group.push(one);
      for (let k = around.length - 1; k >= 0; k--) {
        const [x, y] = around[k].at;
        if (Math.abs(x - one.at[0]) < CLOSE && Math.abs(y - one.at[1]) < CLOSE) edge.push(...around.splice(k, 1));
      }
    }
    const mean = (k) => group.reduce((s, g) => s + g.at[k], 0) / group.length;
    groups.push({ x: mean(0), y: mean(1), tiles: group.length, grain: group.reduce((s, g) => s + g.grain, 0) });
  }
  return groups.sort((a, b) => b.tiles - a.tiles);
}

/** Goes from field to field. */
function toFields() {
  const { now, land, camera } = view;
  const all = fieldsOf(now, land);
  const { left, top } = $("fields").getBoundingClientRect();
  const says = (...lines) => {
    tip(lines, left, top);
    clearTimeout(page.tellingLand);
    page.tellingLand = setTimeout(() => tip(null), 2 * READING);
  };
  if (!all.length) return says("No grain stands now.", "People work the fields from spring on.");
  page.field = ((page.field ?? -1) + 1) % Math.min(all.length, FIELDS);
  const { x, y, tiles, grain } = all[page.field];
  follow(-1);
  view.follow = false;
  camera.fly({ x, y, far: camera.span(Math.max(9, 3 * Math.sqrt(tiles))) });
  const days = Math.round(grain / MEAL_A_DAY);
  const feeds = days < 1 ? "less than a day" : `${days} day${days === 1 ? "" : "s"}`;
  const when = ripeness(now.tick) === 1 ? "ripe now" : "green until the end of summer";
  says(`${tiles} tile${tiles === 1 ? "" : "s"} of grain, ${when}`, `Food for one person for ${feeds}`);
}

/** Tells everybody to work the fields and to bring the grain home, or leaves it to them again. */
async function farm() {
  const yes = $("farm").getAttribute("aria-pressed") !== "true";
  const call = ["farm", yes ? 1 : 0];
  const told = (await engine.more(call)) && engine.ask(...call)?.[0] > 0;
  $("farm").setAttribute("aria-pressed", String(told));
  const { left, top } = $("farm").getBoundingClientRect();
  tip(told ? ["Everyone tends fields until late summer,", "then brings the grain home."] : ["They choose for themselves again."], left, top);
  clearTimeout(page.tellingLand);
  page.tellingLand = setTimeout(() => tip(null), READING);
}

/** The planner's own offers: what it pays at most. */
function setWage(name) {
  for (const b of $("wages").children) b.setAttribute("aria-pressed", String(b.textContent === name));
  if (view.home >= 0) askVillage(WAGES[name], [name === "Nothing" ? "The planner offers nothing of its own any more." : `The planner offers work for ${name.toLowerCase()} at most.`]);
}

function tip(lines, x, y) {
  const box = $("tip");
  box.hidden = !lines;
  if (!lines) return;
  box.textContent = lines.join("\n");
  box.style.left = `${Math.max(6, Math.min(innerWidth - box.offsetWidth - 6, x + 14))}px`;
  box.style.top = `${Math.max(6, y - box.offsetHeight - 14)}px`;
}

const tells = (what) => parent !== window && parent.postMessage(what, "*");

function wire() {
  shaping = new Shaping($("shaping"), $("shape"), () => (view.marked = -1));
  placing = view.grid = new Placing($("placing"), $("grid"), {
    more: (...calls) => engine.more(...calls),
    ask: (...call) => engine.ask(...call),
    width: () => view.land.width,
    build: async (call) => seen(await engine.build(call, about())),
    shape: async (what, t) => seen(await engine.shape(what, t, about())),
  }, () => {});
  limiting = new Limiting($("limits"), $("limit"), {
    more: (...calls) => engine.more(...calls),
    ask: (...call) => engine.ask(...call),
    build: async (call) => seen(await engine.build(call, about())),
  });
  const only = (one, other, close) => one.addEventListener("click", () => one.getAttribute("aria-pressed") === "true" && other.getAttribute("aria-pressed") === "true" && close());
  only($("grid"), $("shape"), () => shaping.choose(null));
  only($("shape"), $("grid"), () => placing.open(false));
  for (const other of [$("shape"), $("grid")]) only(other, $("limit"), () => limiting.open(false));
  only($("limit"), $("shape"), () => shaping.choose(null));
  only($("limit"), $("grid"), () => placing.open(false));
  $("play").onclick = () => (play(!page.playing), tells({ playing: page.playing }));
  $("new").onclick = () => {
    begin(Math.floor(Math.random() * 1e6));
    tells({ seed: page.seed });
  };
  $("close").onclick = () => follow(-1);
  $("ask").replaceChildren(el("option", { value: "" }, "Ask them to…"), ...ASKS.map((name) => el("option", { value: name }, name)));
  $("ask").onchange = () => {
    if ($("ask").value) askFor($("ask").value);
    $("ask").value = "";
  };
  $("theirs").onclick = () => {
    const { x, y, reach } = spread(view.now, view.land, view.family);
    view.camera.fly({ x, y, far: view.camera.span(Math.max(NEAR, 2.6 * reach)) });
  };
  $("meet").onclick = meet;
  $("fields").onclick = toFields;
  $("farm").onclick = farm;
  $("dedicate").onclick = () => askVillage(DEDICATE, SAYS.Dedicate);
  $("offers").replaceChildren(...Object.keys(OFFERS).map((name) => el("button", { onclick: () => askVillage(OFFERS[name], SAYS[name]) }, name)));
  $("wages").replaceChildren(...Object.keys(WAGES).map((name) => el("button", { "aria-pressed": String(name === "Usual pay"), onclick: () => setWage(name) }, name)));
  for (const b of $("views").children) b.onclick = () => show(b.value);
  const choose = (speed) => {
    page.speed = speed;
    for (const b of $("speeds").children) b.setAttribute("aria-pressed", String(b.textContent === `${speed}×`));
  };
  $("speeds").replaceChildren(
    ...SPEEDS.map((speed) => el("button", { onclick: () => (choose(speed), tells({ speed })) }, `${speed}×`)),
  );
  // Beside another island, in a page that shows both, what is pressed here holds there too.
  addEventListener("message", ({ source, data }) => {
    if (parent === window || source !== parent || !data) return;
    if (SPEEDS.includes(data.speed)) choose(data.speed);
    if (typeof data.playing === "boolean") play(data.playing);
    if (Number.isInteger(data.seed)) begin(data.seed);
  });
  choose(1);
  gestures($("world"), {
    pan: (from, to) => ((view.follow = false), view.camera.pan(from, to)),
    turn: (around, over) => view.camera.turn(around, over),
    zoom: (factor, x, y) => view.camera.zoom(factor, x, y),
    tap,
  });
  $("map").onpointerdown = (e) => {
    view.follow = false;
    view.camera.fly(page.map.under(e.offsetX, e.offsetY));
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
  engine = await Beside.open(wasm, WANTS, () => begin(page.seed));
  [view, pulse] = [new WorldView(engine), new Pulse(engine)];
  const findings = JSON.parse(new TextDecoder().decode(found));
  const school = open(brains.buffer, engine.genes);
  results($("results"), findings, school.brains.at(-1), tip);
  $("views").children[2].hidden = !findings.cards.length;
  const gl = connect($("world"));
  if (!gl) {
    wire();
    show("island");
    return void ($("told").textContent = "This page needs WebGL 2");
  }
  scene = new Scene(gl);
  sizes = new Sizes($("sizes"), wasm, (all) => {
    show("island");
    begin(Math.floor(Math.random() * 1e6), structuredClone(all));
  });
  training = new Training(engine, wasm, school, {
    restart: () => begin(page.seed),
    enter,
    show: (open) => show(open ? "train" : "island"),
  });
  await begin(page.seed);
  wire();
  show(FIRST);
  requestAnimationFrame(frame);
}

main();
