// The page: an island that lives, a look into the brain of whoever is tapped, and what was found.

import { KEPT, memory, network } from "./brain.js";
import { aboutBoat, windNow } from "./boats.js";
import { Beside } from "./beside.js";
import { aboutDead, aboutVault, health } from "./bodies.js";
import { aboutFish } from "./shoals.js";
import { aboutHole } from "./holes.js";
import { aboutAlarm, aboutCore, core } from "./cores.js";
import { Diary, clock, untilTurn } from "./diary.js";
import { el, ready, theme } from "./dom.js";
import { aboutAnimal, aboutHome, aboutPerson, aboutTile, fullName, spread } from "./owners.js";
import { aboutPack } from "./people.js";
import { DEDICATE, FOUND, MEAL_A_DAY, OFFERS, SAYS, aboutStore, canGive, chosenBy, forVillage, savesBy, storeAt, stores } from "./village.js";
import { connect } from "./gl.js";
import { Cutting } from "./cutting.js";
import { Life } from "./life.js";
import { DIED, Lives } from "./lives.js";
import { Learning } from "./learning.js";
import { aboutPlaces } from "./limits.js";
import { Moments } from "./moments.js";
import { MiniMap } from "./minimap.js";
import { Driving, herdAt } from "./drives.js";
import { Placing } from "./placing.js";
import { Sizes } from "./sizes.js";
import { HUT } from "./house.js";
import { ADULT, DAY, GOALS, LIFE_YEAR, SEASONS, STEPS, TRADES, YEAR, doing, goal, ripeness } from "./names.js";
import { Guess } from "./guess.js";
import { Hours } from "./hours.js";
import { Opening } from "./opening.js";
import { Islets } from "./islets.js";
import { Pace } from "./pace.js";
import { Pulse } from "./pulse.js";
import { nameOf, results } from "./results.js";
import { Scene } from "./scene.js";
import { SHAPES, Shaping } from "./shaping.js";
import { Settings } from "./settings.js";
import { Story, StoryView, dayOf, sentence, short } from "./story.js";
import { TRAINED, UNTRAINED } from "./groups.js";
import { because, weighed } from "./why.js";
import { gestures } from "./gestures.js";
import { Skills } from "./skills.js";
import { tradeSign } from "./signs.js";
import { printOf, unbundled } from "./squeeze.js";
import { Seen } from "./seen.js";
import { FIRST, Start, THEM, hearth } from "./start.js";
import { Appears } from "./appears.js";
import { First, OF_GOAL } from "./first.js";
import { Home, LAST, placeOf } from "./home.js";
import { Run } from "./run.js";
import { SWITCHES } from "./switches.js";
import { Views } from "./views.js";
import { outdoors } from "./settlements.js";
import { Training } from "./training.js";
import { WANTS, WorldView } from "./world.js";

const $ = (id) => document.getElementById(id);
const SPEEDS = [1, 4, 16, 32, 64, 128];
const USUAL = 8; // ticks a second
const SLOWER = 0.9; // of the speed that was chosen: from here on it says how fast it really goes
/** What one lands on, unless the page is told of another size under World. */
const ISLAND = { size: 128, people: 182 };
const CLOSE_BY = 4.4; // tiles across the screen around whoever one lives along with
const TURNS = 0.03; // radians a second by which the eye goes round them then
const NEAR = 9; // tiles across the screen around someone who is followed, at most
const INDOORS = { spans: 3.2, tilt: 0.85 }; // and around a home that is open, seen from higher up
const LANDING = { wide: 17, tall: 9.5 }; // and around a band when it lands, by the shape of the screen
const CROWDED = 480; // pixels of height below which the small map would cover too much of the island
const BOAT_REACH = 26; // pixels around a tap within which a boat is meant
const READING = 4000; // milliseconds for which it says whose land was tapped
const [CAVE_SPAN, CAVE_TILT, CAVE_LOWER] = [22, 1, 5]; // tiles across the screen around an entrance, and how steep one looks into it
const CLOSE = 2.5; // tiles between plants of one field
const FIELDS = 6; // how many one can go to
const RAISED = 0.2; // of the height: how far the island goes up when a view opens over its lower part
const MAP = 140; // pixels along the side of the small map
const SMALL = 820; // pixels of width below which a panel and the island can't both be seen, as in style.css
const SURVEY = 1.05; // the angle at which one looks down on all villages at once
const AROUND = 9; // tiles across the screen around where something happened
const STANDS = 2000; // milliseconds between two looks at how the groups stand
/** The sheets over the bar, one at a time: what each is called, and what part of the page it is. */
const SHEETS = { day: ["", "day-view"], family: ["", "family-view"], more: ["More", "all"], seen: ["What you have seen", "seen"], story: ["What happened", "story"], learning: ["What they learned", "learning"], build: ["Build", "build"], world: ["World", "rules"] };

/** What stands behind More: the sheet or the view, and a few words on it. */
const ALL = [["skills", "Skills", "What each village can do"], ["seen", "Seen", "Trades and big moments"], ["learning", "Learning", "Trained against untrained"], ["story", "Story", "What happened so far"], ["build", "Build", "Put up homes, shape land"], ["world", "World", "Rules, or a new island"]];

const MAPPED = "skills"; // the development map, which is no sheet: it lies over the whole island

const USUAL_ONE = 15; // the seed of the island that the page begins with where no village is kept
const page = { playing: true, speed: 1, seed: USUAL_ONE, thoughts: [], focus: null, map: null, sheet: null };
const story = new Story();
let opening, views, moments, life, album, guess, start, appears, first, home, run;
let engine, view, scene, training, pulse, shaping, driving, placing, settings, sizes, annals, learning, cutting, skills;
const pace = new Pace();

/** Files packed into the page by web/build.py, or beside it while developing. */
async function load(name) {
  // The village that one watches comes last, and nobody has to wait for it who plays.
  if (globalThis.part && globalThis.PACKED && name.endsWith("grown.bin") && !globalThis.allHere) await new Promise((here) => addEventListener("all-here", here, { once: true }));
  const packed = globalThis.PACKED?.[name]?.join?.("") ?? globalThis.PACKED?.[name];
  if (!packed && name.endsWith("grown.bin") && (globalThis.PACKED || !SWITCHES.opening)) return null; // it can do without
  if (!packed) return new Uint8Array(await (await fetch(name)).arrayBuffer());
  const raw = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0));
  if (raw[0] !== 0x1f || raw[1] !== 0x8b) return raw;
  const stream = new Blob([raw]).stream().pipeThrough(new DecompressionStream("gzip"));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

/** Everything on the page starts anew with an island that has just begun. */
function land() {
  view.begin();
  scene.begin(view.land);
  pulse.stop();
  openMap(false);
  story.begin();
  moments?.begin();
  guess?.begin(`${page.seed} ${page.by ?? 0}`);
  learning?.hear(null);
  Object.assign(page, { thoughts: [], map: null, fitted: false, leaving: false, why: null, stood: 0, told: undefined });
  page.hours = new Hours();
  page.hours.hear(view.now);
  page.lives = new Lives();
  page.lives.hear(view.now, []);
  cutting?.begin();
  skills?.begin();
  visit(-1);
  follow(-1);
  play(true);
}

async function begin(seed, sizes = page.sizes) {
  Object.assign(page, { seed, sizes, by: 0, leaving: true });
  const { untrained } = training.who;
  if (!(await engine.begin({ ...ISLAND, ...page.island, seed, sizes, untrained, ...settings?.lands }, training.brain))) return;
  page.beside = untrained === 1;
  land();
  await settings?.again();
  if (page.custom) seen(await engine.build(["custom", page.custom], about()));
}

/** Opens a sheet, or closes the one that is open. Only one thing is open over the island at a time. */
function open(name) {
  if (name && view.selected >= 0) follow(-1);
  if (name && view.home >= 0) visit(-1);
  if (name && cutting?.on) cutting.open(false);
  // What the sheet covers of the island goes up with it.
  const raised = (name) => (name === "day" || name === "family") && innerWidth <= SMALL;
  if (raised(name) !== raised(page.sheet)) raise(raised(name) ? RAISED : -RAISED);
  page.sheet = name;
  if (name) moments.close();
  views.open(name);
  tip(null);
  const grows = name === MAPPED; // over the island, in place of it
  $("sheet").hidden = !name || grows;
  $("grown").hidden = !grows;
  if (!grows) $("piece").hidden = true;
  document.body.classList.toggle("reading", !!name); // the line of news makes room for the sheet
  document.body.classList.toggle("growing", grows);
  const tab = !name ? "" : ["day", "family"].includes(name) ? name : "more";
  for (const b of $("bar").children) b.setAttribute("aria-pressed", String(b.value === tab));
  for (const [key, [title, part]] of Object.entries(SHEETS)) {
    $(part).hidden = key !== name;
    if (key === name) $("sheet").firstElementChild.firstElementChild.textContent = title;
  }
  if (views.on) tellViews();
  build(name === "build" ? (page.kind ?? "Buildings") : null);
  if (name === "story") stand();
  if (name === "seen") album.show();
  if (grows) {
    skills.open(story.group);
    stand();
  }
  if (name === "learning") {
    learning.picked = null;
    learning.tell();
  }
  $("speeds").hidden = true;
  $("speed").setAttribute("aria-expanded", "false");
}

/** Moves the island up on the screen by so much of its height, or down. */
function raise(by) {
  const { camera } = view;
  const [x, y] = [camera.wide / 2, camera.high / 2];
  const [a, b] = [camera.under(x, y), camera.under(x, y + by * camera.high)];
  camera.fly({ x: camera.goal.x + b[0] - a[0], y: camera.goal.y + b[1] - a[1] });
}

/** Goes to a place, and shows it above what covers the lower part of a small screen. */
function toward(x, y, span) {
  const { camera } = view;
  const far = Math.min(camera.goal.far, camera.span(span));
  const { turn, tilt } = camera.goal;
  const lower = innerWidth <= SMALL ? (RAISED * camera.pixel * camera.high * far) / Math.sin(tilt) : 0;
  view.follow = false;
  camera.fly({ x: x + lower * Math.sin(turn), y: y + lower * Math.cos(turn), far });
}

/** Looks at several places at once, from higher up, above a card that covers the lower half of a small screen. */
function survey(tiles) {
  const { camera, land } = view;
  const at = tiles.map((t) => land.place(t));
  const middle = [0, 1].map((k) => at.map((place) => place[k])).map((all) => (Math.min(...all) + Math.max(...all)) / 2);
  const reach = Math.max(AROUND, ...at.map(([x, y]) => Math.hypot(x - middle[0], y - middle[1])));
  page.was ??= { ...camera.goal };
  const { turn } = camera.goal;
  const small = innerWidth <= SMALL;
  const far = camera.span((small ? 2.1 : 3) * reach);
  const lower = small ? (1.4 * RAISED * camera.pixel * camera.high * far) / Math.sin(SURVEY) : 0;
  const aside = small ? 0 : 200 * camera.pixel * far; // half the width of the card at the side
  camera.fly({ x: middle[0] + lower * Math.sin(turn) - aside * Math.cos(turn), y: middle[1] + lower * Math.cos(turn) + aside * Math.sin(turn), far, tilt: SURVEY });
}

/** A few words over the island for a while. */
function hint(words) {
  tip([words], innerWidth / 2 - 110, innerHeight - 150);
  clearTimeout(page.tellingLand);
  page.tellingLand = setTimeout(() => tip(null), READING);
}

/** Whether nothing is open over the island, and nobody is followed. */
const unused = () => !start?.on && !first?.on && !home?.open && !opening?.on && !page.sheet && !page.map?.open && view.selected < 0 && view.home < 0 && !cutting.on && !driving.picks && !document.body.classList.contains("visiting");

function tellViews() {
  $("sheet").firstElementChild.firstElementChild.textContent = views.tell();
}

/** What one builds with a tap: a building, the ground, or a village. */
function build(kind) {
  if (kind) page.kind = kind === "Village" ? page.kind : kind;
  for (const b of $("kinds").children) b.setAttribute("aria-pressed", String(b.textContent === kind));
  if (placing.on !== (kind === "Buildings")) placing.open(kind === "Buildings");
  if (!!shaping.tool !== (kind === "Ground")) shaping.open(kind === "Ground");
  $("founds").hidden = kind !== "Village";
  if (kind === "Village") meet();
}

/** Looks at how the groups stand, and tells the story anew where it is open. */
async function stand() {
  page.stood = last;
  if (!(await engine.more(["standings"]))) return;
  story.stand(engine.ask("standings"));
  if (page.sheet === "story") annals.tell(everyone());
  if (page.sheet === MAPPED) skills.look();
}

/** Goes to where something happened, and says it there. */
function go(line) {
  const [x, y] = view.land.place(line.tile);
  view.follow = false;
  view.camera.fly({ x, y, far: view.camera.span(AROUND) });
  if (innerWidth >= SMALL) return;
  open(null);
  const { clientWidth, clientHeight } = $("world");
  clearTimeout(page.tellingLand);
  tip([`Day ${dayOf(line.tick)}`, story.say(line)], clientWidth / 2 - 60, clientHeight / 2 - 30);
  page.tellingLand = setTimeout(() => tip(null), READING);
}

/** The line under the island: the last thing of note that happened. */
function news(ms) {
  const line = story.newest(ms);
  if (line === page.told) return;
  page.told = line;
  const who = line && line.name !== "Landed" && el("b", { style: `--group: ${view.groups.colour(line.group)}` }, sentence(story.name(line.group)));
  $("news").replaceChildren(el("time", {}, `Day ${line ? dayOf(line.tick) : 1}`), el("span", {}, who, line ? story.say(line) : `${alive()} came ashore`));
  $("news").hidden = false;
}

/** Who is who where trained people live beside others. */
function legend() {
  const { both } = learning;
  if (view.ailing) return; // then it says what the colours are
  $("legend").hidden = !page.beside || !both;
  if ($("legend").hidden) return;
  const say = (side, name, colour) => el("span", { class: "dot", style: `--group: ${colour}` }, `${name}: ${side[1]} of ${side[0]} alive`);
  $("legend").replaceChildren(say(both[0], "Trained", TRAINED), say(both[1], "Untrained", UNTRAINED));
}

/** An island out of the training: its story is told again, up to where it is, and from there it lives on. */
async function enter(told, back) {
  visiting(true);
  for (const id of ["hour", "sky"]) $(id).setAttribute("hidden", "");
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
  if (on) open(null);
}

function play(on) {
  page.playing = on;
  $("play").dataset.on = String(on);
  $("play").setAttribute("aria-label", on ? "Pause" : "Play");
}

/** Comes so close that so many tiles show across, also once the picture has made room for a panel. */
function close(tiles) {
  const { camera } = view;
  page.close = { tiles, high: camera.high };
  camera.fly({ far: camera.span(tiles) });
}

/** Opens the brain of forager i, or closes it with -1. */
function follow(i) {
  view.select(i);
  page.followed = i >= 0 ? { uid: view.now.uid[i], name: fullName(view.now, i) } : null;
  page.thoughts = [];
  page.focus = page.weights = page.why = null;
  page.diary = new Diary();
  $("diary").replaceChildren();
  document.body.classList.toggle("watching", i >= 0);
  if (i >= 0) {
    if (page.sheet) open(null);
    close(run ? CLOSE_BY : NEAR);
    wonder(i);
    if ($("inside").open) ponder(i);
  }
  life?.open(SWITCHES.lives ? i : -1);
}

/** Flies to the home on tile t and lifts its roof, or closes it with -1. */
function visit(t) {
  view.home = t;
  page.store = null;
  $("reply").textContent = "";
  if (t < 0) return;
  if (page.sheet) open(null);
  const { camera, land } = view;
  const [x, y] = land.place(t);
  camera.fly({ x, y, far: camera.span(INDOORS.spans), tilt: INDOORS.tilt });
}

/** What a tap on the island opens: a person, or else a home, or else whose land it is there. */
function tap(x, y) {
  if (page.map?.open) return openMap(false);
  if (placing.on) return placing.judge(view.camera.tileAt(x, y));
  if (shaping.tool) return shape(view.camera.tileAt(x, y));
  if (driving.picks) return driving.to(view.camera.tileAt(x, y));
  moments.close();
  const i = view.at(x, y);
  if (!(i >= 0 && cutting.on) && tellBelow(x, y)) return;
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
  driving.offer(at && herdAt(view.now, camera.under(...at)));
  const boat = at && view.fleet.at(camera, ...at, BOAT_REACH);
  if (boat) {
    tip(aboutBoat(view.now, boat.b), ...at);
    page.tellingLand = setTimeout(() => tip(null), READING);
    return;
  }
  const t = at && land.tile(...camera.under(...at));
  const fish = at && (aboutHole(view.now, t) ?? aboutFish(view.now, ...camera.under(...at)));
  if (fish) {
    tip(fish, ...at);
    page.tellingLand = setTimeout(() => tip(null), READING);
    return;
  }
  if (!groups.land || t === null || land.offshore[t] !== 0) return tip(null);
  const lines = aboutAnimal(view.now, camera.under(...at)) ?? aboutVault(view.now, t) ?? aboutDead(view.now, t) ?? aboutTile(view.now, t) ?? groups.tell(t, land.width) ?? [];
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

/** What a wonder means for people, under the top of the picture, for a while. */
function tellSight(words) {
  clearTimeout(page.tellingLand);
  tip([words], innerWidth / 2, innerHeight * 0.36);
  page.tellingLand = setTimeout(() => tip(null), 1.6 * READING);
}

/** What the cut runs through at a point of the screen. False where the grass still lies there. */
function tellBelow(x, y) {
  const t = view.camera.tileAt(x, y);
  const { stack } = view;
  const ground = cutting.on ? stack.tell(t) : null;
  if (!ground) return false;
  const lines = [...((stack.top(t).sunk && aboutVault(view.now, t, stack.cell(t, stack.top(t).high))) || []), ...ground];
  clearTimeout(page.tellingLand);
  tip(lines, x, y);
  page.tellingLand = setTimeout(() => tip(null), READING);
  return true;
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

/** Why somebody does what they do: at once, not with the next look. */
async function wonder(i) {
  const { uid } = view;
  if (!(await engine.more(["reasons", i], ["regarded", i])) || view.selected !== i || view.uid !== uid) return;
  why();
}

/** Writes why, where there is something new to say. */
function why() {
  const { now, selected } = view;
  const numbers = engine.ask("reasons", selected);
  const at = now.aim[selected];
  const state = { at, ordered: now.ordered[selected] > 0, carried: now.carried?.[selected] > 0 };
  const key = [at, state.ordered, state.carried, ...(numbers ?? []).slice(0, 12)].join();
  if (key === page.why) return;
  page.why = key;
  $("why").replaceChildren(el("h2", {}, "Why"), ...because(weighed(numbers), state));
}

function think() {
  if ($("inside").open) {
    const tick = engine.thought(view.selected);
    // It is only asked now and then: in between it does what it set out to do.
    if (tick && tick.said[3] !== page.thoughts.at(-1)?.said[3]) page.thoughts.push(tick);
    if (page.thoughts.length > KEPT) page.thoughts.shift();
  }
  why();
  const { now, land, selected } = view;
  if (page.diary.read(now, selected, land)) write();
}

/** The lines of the diary, the newest first. */
function write() {
  const lines = page.diary.lines.toReversed();
  $("diary").replaceChildren(...lines.map(({ hour, text }) => el("li", {}, el("time", {}, hour), text)));
}

/** Another view of the page: the island, the sizes of buildings or the training. */
function show(name) {
  if (name === "sizes") sizes.show();
  document.body.dataset.view = name;
}

/** What comes of the ticks since the last look: shown, and noted where somebody is followed. */
function look() {
  if (page.beside) beside();
  view.look();
  page.hours.hear(view.now);
  const events = engine.events();
  view.mark(events);
  page.lives.hear(view.now, events);
  story.hear(engine.seen.answers);
  moments?.hear();
  first?.hear(events);
  if (run && !start.on) advance();
  placing?.look(false, view.now.tick);
  if (view.selected >= 0) think();
  else if (document.body.classList.contains("watching")) {
    const { uid, name } = page.followed;
    follow(-1);
    const end = SWITCHES.lives && life.farewell(uid, name);
    if (end) moments.part(end);
  }
}

/** Whoever plays comes to the next place of the path, or to its end. */
function advance() {
  const { tick } = view.now;
  run.tick = tick;
  if (run.due(performance.now())) keepRun();
  if (first?.on || home.open) return;
  if (tick >= DAY && !appears.met.has("pace")) {
    appears.meet("pace");
    page.speed = 1;
  }
  const place = placeOf(run.year);
  if (!alive()) return toPath("Everyone has died", "Start again");
  if (place === appears.place) return;
  appears.at(place);
  toPath(`${alive()} alive`, "Go on");
}

/** Keeps the game in this browser. */
const keepRun = () => run?.keep(engine, { hours: page.hours.counts, lives: page.lives.numbers });

/** Shows the path, and lets the island wait meanwhile. */
function toPath(says, on, besides = [], near = false) {
  play(false);
  follow(-1);
  visit(-1);
  open(null);
  tip(null);
  home.show({ says, on, besides, near });
  if (!page.arrives && alive()) keepRun();
}

/** How trained and untrained people fare, and which of them has which colour. */
function beside() {
  const numbers = engine.ask("sides");
  if (!numbers) return;
  learning.hear(numbers);
  view.groups.trained = numbers.slice(2 * SIDES);
}

/** What a look has to tell besides: what happened, and what the panel that is open needs. */
function about() {
  const { selected } = view;
  const all = [story.call];
  if (page.beside) all.push(["sides"]);
  if (selected >= 0) all.push(["reasons", selected], ["regarded", selected]);
  if (selected >= 0 && $("inside").open) all.push(["thought", selected]);
  return all;
}

let last = 0;
let told = 0;
let frames = 0;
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
  if (life?.living && !globalThis.matchMedia("(prefers-reduced-motion: reduce)").matches) view.camera.fly({ turn: view.camera.goal.turn + dt * TURNS });
  view.step(blend, dt);
  start?.step(view.camera, dt);
  if (first && !start.on && !home.open) first.look(dt);
  view.hush = !!first?.on || !!start?.on;
  view.camera.step(wide, high, dt);
  if (view.follow && page.close && page.close.high !== high) close(page.close.tiles);
  if (!page.fitted) greet();
  if (page.cheer?.sign.isConnected) cheer();
  scene.fit(pace.after(dt));
  pulse.late = pace.late;
  if (page.sheet === "seen" && album.wishes.length && album.draw((skills.islets ??= new Islets(scene.gl)), scene.shade)) scene.frame = 0; // the shadows are to be drawn anew
  if (home?.open && home.draw((skills.islets ??= new Islets(scene.gl)), scene.shade)) scene.frame = 0;
  if (page.sheet === MAPPED) skills.draw(scene.gl, wide, high, dt, scene.shade);
  else scene.draw(view, dt);
  if (page.sheet === MAPPED) $("map").hidden = true;
  else if (!pace.late || (frames = (frames + 1) % 2)) drawMap();
  if (view.selected >= 0 && $("inside").open) drawBrain(ms);
  views.draw();
  guess.step();
  moments.step(ms);
  if (ms - page.stood > STANDS) stand();
  news(ms);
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
  if (canvas.hidden) return;
  page.map.fit(canvas.clientWidth);
  page.map.draw(ready(canvas)[0]);
}

/** The map of a large world opens over the picture, with the names of its places. A tap on one leads there. */
function openMap(on) {
  if (page.map) page.map.open = on;
  if (on && page.sheet) open(null);
  document.body.classList.toggle("map-open", on);
}

function drawBrain(ms) {
  const tick = page.thoughts.at(-1);
  const { weights } = page;
  if (!tick || !weights) return;
  const state = { tick, weights, focus: page.focus, time: ms / 1000 };
  page.unitAt = network(...ready($("network")), theme(), state);
  memory(...ready($("memory")), theme(), { ticks: page.thoughts });
}

/** How many live, and the shares of grown people who are asleep and under the roof of a hut or house, to read. */
function everyone() {
  const { now, land } = view;
  let [all, under, asleep] = [0, 0, 0];
  for (let i = 0; i < now.px.length; i++) {
    if (now.energy[i] <= 0 || now.age[i] < ADULT) continue;
    all++;
    if (now.asleep[i] > 0) asleep++;
    if (now.strength[now.home[land.tile(now.px[i], now.py[i])]] >= HUT) under++;
  }
  return all ? `${alive()} alive. Of those who are grown, ${Math.round((100 * asleep) / all)}% are asleep and ${Math.round((100 * under) / all)}% are under a roof.` : "Everyone has died.";
}

const alive = () => view.now.energy.reduce((n, e) => n + (e > 0), 0);

/** How fast the days really go by where they can't go as fast as they should. */
function slower() {
  const real = pulse.real / USUAL;
  if (!page.playing || pulse.over || !real || real >= SLOWER * page.speed) return "";
  return `\nRuns at ${real < 10 ? real.toFixed(1) : Math.round(real)}×`;
}

/** What the fields are at, in the days when that matters. */
function fields(now) {
  const all = now.grain?.reduce((sum, some, k) => sum + (now.biomass[k] > 0 ? some : 0), 0) ?? 0;
  return all > 5 && ripeness(now.tick) === 1 ? "\nHarvest time" : "";
}

/** Shows who is ill and where the dead have spoiled something, or stops showing it. */
function ail(on) {
  view.ailing = on;
  told = 0;
  if (!on) legend();
}

/** How many are ill and lie dead, and how much ground is fouled. With what the colours mean, while they show. */
function ailing(now) {
  if (!now.bodies && !now.foul) return "";
  const { ill, beasts, dead, foul } = health(now);
  const many = (n, one, more) => `${n} ${n === 1 ? one : more}`;
  if (view.ailing) $("legend").hidden = false;
  if (view.ailing) $("legend").textContent = `Green: ill. Yellow: ${many(dead, "body", "bodies")}. Purple: foul ground.`;
  return ill || dead ? `\n${[ill && `${ill} ill`, dead && `${dead} dead`].filter(Boolean).join(", ")}` : "";
}

function tell() {
  const { now, selected } = view;
  const named = SEASONS[Math.floor(((now.tick % YEAR) / YEAR + 0.125) * 4) % 4];
  const season = now.dry_year?.[0] ? `Dry ${named.toLowerCase()}` : named;
  const many = alive();
  const [stands, rest] = [many ? `${many} alive` : "Everyone has died", `${season}, year ${Math.floor(now.tick / YEAR) + 1}${fields(now)}${ailing(now)}`];
  $("told").textContent = `${run ? `Year ${1 + Math.floor(now.tick / LIFE_YEAR)}` : `Day ${dayOf(now.tick)}`}\n${stands}${page.clock ? `\n${rest}` : ""}${appears && !appears.has("pace") ? "" : slower()}`;
  for (const id of ["hour", "sky"]) $(id).removeAttribute("hidden");
  $("wind").hidden = !now.wind || !page.clock;
  if (now.wind) {
    const { text, points, hard } = windNow(view.fleet.wind, view.camera.now.turn);
    $("wind").setAttribute("title", text);
    $("wind").lastChild.textContent = "Wind";
    $("wind").firstChild.style.transform = `rotate(${points}rad) scale(${0.6 + 0.4 * Math.min(1.4, hard)})`;
  }
  if (now.grain?.some((some) => some > 0)) page.harvests = true; // not every world has a harvest
  if (page.harvests) settings?.allow("harvest");
  if (settings?.lands.chain ?? true) settings?.allow("teams");
  if (view.stack?.exists) settings?.allow("mines");
  $("hour").firstChild.textContent = clock(now.tick);
  $("hour").setAttribute("title", untilTurn(now.tick));
  $("hand").setAttribute("transform", `rotate(${(360 * (now.tick % DAY)) / DAY - 90} 22 22)`); // the day begins at six, and noon is up
  opening?.tell(many, now.age.reduce((n, age, i) => n + (age < ADULT && now.energy[i] > 0), 0));
  if (views.on) tellViews();
  tellHome();
  cutting.count();
  legend();
  if (SWITCHES.seen) album.meet(now, selected);
  if (page.sheet === "seen") album.show();
  if (page.sheet === "learning") learning.sides();
  if (selected < 0) return;
  const says = `${fullName(now, selected)}, ${Math.floor(now.age[selected] / LIFE_YEAR)}`;
  const trade = now.age[selected] >= ADULT ? now.trade?.[selected] : undefined;
  if (page.who !== `${says} ${trade}`) {
    page.who = `${says} ${trade}`;
    const sign = el("i", { class: "sign" });
    if (trade >= 0) sign.innerHTML = tradeSign(TRADES[trade], 22);
    $("who").replaceChildren(trade >= 0 ? sign : "", says);
  }
  const share = view.groups.trained?.[selected] ?? -1;
  const taught = share < 0 ? [] : [share > 0.99 ? "trained" : share < 0.01 ? "untrained" : "mixed parents"];
  // What they are first, then how they stand with others: each a few words on its own.
  const tags = [...forVillage(now, selected), ...taught, ...aboutAlarm(now, selected), ...aboutPack(now, selected), ...aboutPerson(now, selected, engine.ask("regarded", selected))];
  if (page.tags !== tags.join("|")) {
    page.tags = tags.join("|");
    $("kin").replaceChildren(...tags.map((tag) => el("span", {}, tag.replace(/^./, (c) => c.toUpperCase()))));
  }
  $("aim").textContent = aim(now, selected);
  // One says what one thinks of a deed once, and of the next one again.
  const deed = run && OF_GOAL.get(now.aim[selected]);
  $("judges").hidden = !deed || now.asleep[selected] > 0 || page.judged === `${view.uid} ${deed}`;
  life.tell();
  $("ask").hidden = now.age[selected] < ADULT / 2; // children can't be asked yet
  $("who").style.setProperty("--group", view.groups.of(now, selected, selected));
}

/** What somebody set out to do, and how far it is with that. */
function aim(now, i) {
  if (now.asleep[i] > 0) return "Asleep";
  const step = STEPS[now.stage[i]];
  return `${doing(now, i)}${step ? `, ${step}` : ""}${now.ordered[i] ? ", your ask" : ""}`;
}

/** What one can ask somebody to do. They go about it like anybody else, and drop it only if their life is at stake. */
const ASKS = ["Iron edge", "Barrel", "Bow", "Spear", "Stone tool", "Build a home", "Set stone", "Raise a wall", "Mark the land", "Firewood", "Light a fire", "Gather food", "Put things by", "Hunt", "Make a pen", "Bring an animal", "Keep animals", "Slaughter", "Tend plants", "Plant trees", "Go along", "Build a boat", "Load a boat", "Go by boat", "Go fishing", "Unload a boat", "Mine", "Prop up", "Lay rails", "Bury in an animal", "Bury the dead", "Carry a body off"];

const NEEDS_HOME = new Set(["Barrel", "Set stone", "Firewood", "Put things by", "Make a pen", "Bring an animal", "Keep animals", "Slaughter"]);

async function askFor(name) {
  const { selected, uid } = view;
  if (selected < 0) return;
  const call = ["order", selected, goal(name)];
  const came = (await engine.more(call)) && engine.ask(...call)?.[0] > 0;
  if (view.uid !== uid) return;
  $("aim").textContent = came ? `${GOALS[goal(name)][1]}, your ask` : NEEDS_HOME.has(name) ? "Needs a home first" : "No place for it nearby";
  told = performance.now() + 1500; // let that be read
}

/** Whose the open home is, and what they have. */
function tellHome() {
  const { now, home, selected } = view;
  $("house").hidden = home < 0 || selected >= 0;
  if ($("house").hidden) return;
  const h = now.home[home];
  const store = storeAt(now, home);
  if (store < 0 && page.store === home) $("reply").textContent = "The village fell apart.";
  page.store = store >= 0 ? home : null;
  const { name, lines, more = [] } = store >= 0 ? aboutStore(now, store) : core(now, h) ? aboutCore(now, h) : aboutHome(now, h, clock);
  $("house").firstElementChild.textContent = name;
  $("house").firstElementChild.style.setProperty("--group", view.groups.colour(view.groups.homes.get(home) ?? -1));
  $("theirs").hidden = view.family < 0 || store >= 0;
  $("dedicate").hidden = store >= 0 || core(now, h) > 0 || !canGive(now, h, HUT);
  $("village").hidden = store < 0;
  const write = (box, all) => box.replaceChildren(...all.flatMap(([label, text]) => [el("dt", {}, label), el("dd", {}, text)]));
  write($("house").querySelector("dl"), lines);
  $("more").hidden = !more.length;
  write($("more").querySelector("dl"), more);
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
  if (!all.length) return void ($("founds").textContent = SAYS.Found[1]);
  follow(-1);
  page.met = all[(all.indexOf(page.met) + 1) % all.length];
  visit(page.met);
  $("village").open = true;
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
  const { clientWidth, clientHeight } = $("world");
  const says = (...lines) => {
    tip(lines, clientWidth / 2 - 90, clientHeight / 2 - 30);
    clearTimeout(page.tellingLand);
    page.tellingLand = setTimeout(() => tip(null), 2 * READING);
  };
  if (!all.length) return open(null), says("No grain now.");
  page.field = ((page.field ?? -1) + 1) % Math.min(all.length, FIELDS);
  const { x, y, tiles, grain } = all[page.field];
  open(null);
  view.follow = false;
  camera.fly({ x, y, far: camera.span(Math.max(9, 3 * Math.sqrt(tiles))) });
  const days = Math.round(grain / MEAL_A_DAY);
  const feeds = days < 1 ? "less than a day" : `${days} day${days === 1 ? "" : "s"}`;
  const when = ripeness(now.tick) === 1 ? "ripe now" : "still green";
  says(`Grain, ${when}`, `${feeds} of food`);
}

function tip(lines, x, y) {
  const box = $("tip");
  box.hidden = !lines;
  if (!lines) return;
  box.textContent = lines.join("\n");
  box.style.left = `${Math.max(6, Math.min(innerWidth - box.offsetWidth - 6, x + 14))}px`;
  box.style.top = `${Math.max(6, y - box.offsetHeight - 14)}px`;
}

const LINGERS = 160; // the tick up to which the start screen may last before the first day begins anew
const SIDES = 24; // numbers for each side: see `sides` in the engine
const tells = (what) => parent !== window && parent.postMessage(what, "*");

const HEART = '<svg viewBox="0 0 24 24"><path fill="#fff" d="M12 20.500C5 15.500 2.500 12 2.500 8.300A4.800 4.800 0 0 1 12 6.800a4.800 4.800 0 0 1 9.500 1.500c0 3.700-2.500 7.200-9.500 12.200z"/></svg>';
const CROSS = '<svg viewBox="0 0 24 24"><path d="M5.500 5.500l13 13M18.500 5.500l-13 13"/></svg>';
const NIGHTLY = 0.6; // how steep one looks down on them, so that no tree stands before them
const HEAD = 0.9; // tiles over the ground at which what one thinks of somebody shows
const NIGHT = 4; // times as fast goes the first night, in which there is nothing to do
const WINTER = 3000; // the tick of a year at which winter begins
const CREW = 8; // people who are sent into a mine at once

function wire() {
  const act = {
    more: (...calls) => engine.more(...calls),
    ask: (...call) => engine.ask(...call),
    width: () => view.land.width,
    build: async (call) => seen(await engine.build(call, about())),
    shape: async (what, t) => seen(await engine.shape(what, t, about())),
    show,
    fields: toFields,
    below: () => (open(null), cutting.open(true)),
    miners: () => (open(null), cutting.open(true), cutting.send()),
    ailing: ail,
    guess: (on) => ((guess.on = on && SWITCHES.guess), guess.hide()),
    moments: (on) => ((moments.on = on && SWITCHES.moments), moments.close()),
  };
  driving = new Driving($("driving"), async (...to) => ((await engine.more(["send_drive", ...to])) ? engine.ask("send_drive", ...to)[0] : 0));
  shaping = new Shaping($("shaping"), () => (view.marked = -1));
  placing = view.grid = new Placing($("placing"), act, () => {});
  cutting = new Cutting($("cutting"), {
    under: () => view.stack,
    middle: () => view.camera.now,
    fly: (t, close) => {
      const [x, y] = view.land.centre(t);
      view.follow = false;
      // The panel covers the lower part of the screen, so the entrance goes above the middle.
      const { turn } = view.camera.goal;
      const lower = close ? CAVE_LOWER / 2 : CAVE_LOWER;
      view.camera.fly({ x: x + lower * Math.sin(turn), y: y + lower * Math.cos(turn), far: view.camera.span(close ? CAVE_SPAN / 2 : CAVE_SPAN), tilt: CAVE_TILT });
    },
    below: (i) => view.now.below[i],
    miners: () => Array.from(view.now.below ?? []).flatMap((c, i) => (c >= 0 && view.now.energy[i] > 0 ? [i] : [])),
    changed: () => {},
    digging: (mine = goal("Mine")) => view.now.aim.reduce((sum, goal, i) => sum + (goal === mine && view.now.energy[i] > 0), 0),
    // The grown who are nearest to the middle of the view go to the entrance nearest to them.
    send: async () => {
      const { now, camera } = view;
      const far = (i) => Math.hypot(now.px[i] - camera.now.x, now.py[i] - camera.now.y);
      const grown = [...now.px.keys()].filter((i) => now.energy[i] > 0 && now.age[i] >= ADULT && !(now.below[i] >= 0));
      const calls = grown.sort((a, b) => far(a) - far(b)).slice(0, CREW).map((i) => ["order", i, goal("Mine")]);
      let went = 0;
      for (const call of calls) went += (await engine.more(call)) && engine.ask(...call)?.[0] > 0 ? 1 : 0;
      return went;
    },
  });
  life = new Life(Object.fromEntries(["from", "life", "live", "folk", "kinfolk"].map((id) => [id, $(id)])), {
    now: () => view.now,
    lives: () => page.lives,
    follow: (i) => follow(i),
    near: (on) => close(on ? CLOSE_BY : NEAR),
  });
  for (const id of ["from", "life", "ways"]) $(id).hidden = !SWITCHES.lives;
  $("mind").open = !SWITCHES.lives || innerWidth > SMALL;
  views = new Views({ day: $("day-view"), family: $("family-view"), marks: $("marks") }, {
    now: () => view.now,
    view: () => view,
    hours: () => page.hours,
    fly: toward,
  });
  album = new Seen({ box: $("seen"), badge: $("found") }, {
    now: () => view.now,
    lines: () => story.lines,
    tell: (line) => (open(null), moments.tell(line)),
    follow: (i) => follow(i),
    near: (i, words) => {
      open(null);
      toward(...view.moves.place(i), AROUND);
      hint(words);
    },
  });
  $("found").onclick = () => open("seen");
  moments = new Moments({ card: $("moment"), light: $("light") }, {
    story,
    now: () => view.now,
    free: () => !guess.open && unused() && (!run || run.tick >= DAY),
    go: (tile) => (toward(...view.land.place(tile), AROUND), (view.marked = tile)),
    seen: (name) => SWITCHES.seen && album.add("firsts", name),
    left: (tile) => view.marked === tile && (view.marked = -1),
    follow: (i) => follow(i),
    colour: (group) => view.groups.colour(group),
    when: (tick) => (run ? `year ${1 + Math.floor(tick / LIFE_YEAR)}` : `day ${dayOf(tick)}`),
  });
  guess = new Guess($("guess"), {
    now: () => view.now,
    free: () => !moments.line && unused() && (!appears || appears.has("guess")),
    colour: (tile) => view.groups.colourOfVillage(view.now, tile),
    cause: (uid) => page.lives.of.get(uid)?.findLast(([, kind]) => kind === DIED)?.[2],
    clan: (number) => Math.max(0, view.now.clan?.[view.now.village.indexOf(number)] ?? 0),
    over: survey,
    left: () => (page.was = null),
    back: (says) => {
      if (page.was) view.camera.fly(page.was);
      page.was = null;
      if (says) hint(says);
    },
  });
  guess.on = SWITCHES.guess;
  moments.on = SWITCHES.moments;
  moments.hear();
  settings = new Settings($("settings"), act);
  annals = new StoryView($("story"), story, {
    go,
    look: (x, y) => ((view.follow = false), view.camera.fly({ x, y, far: view.camera.span(2 * AROUND) })),
    colour: (group) => view.groups.colour(group),
    ask: async (...call) => ((await engine.more(call)) ? engine.ask(...call) : null),
  });
  skills = new Skills({ over: $("grown"), card: $("piece") }, page.reached, {
    ...act,
    name: (group) => short(story.name(group)),
    village: (group) => story.standings.find((one) => one.group === group)?.village ?? -1,
    colour: (group) => view.groups.colour(group),
    now: () => view.now,
    // Does what a village's planners choose wait until they chose it? Else anything can be begun at any time.
    locks: () => (settings.chose("planners") ?? 1) === 1,
    // Who chose what a village is at, and why, or what it saves for.
    why: (group, saves) => (saves ? savesBy : chosenBy)(view.now, view.now.villages.number.indexOf(story.standings.find((one) => one.group === group)?.village ?? -1)),
    follow: (i) => follow(i),
    close: () => open(null),
  });
  learning = new Learning($("learning"), training, page.learned, { land: () => (open(null), begin(page.seed)), train: () => (open(null), training.go(training.phase)) });
  if (page.findings) learning.box.append(page.findings);
  $("kinds").replaceChildren(...["Buildings", "Ground", "Village"].map((kind) => el("button", { onclick: () => build(kind) }, kind)));
  for (const b of $("bar").children) b.onclick = () => open(!b.value || page.sheet === b.value ? null : b.value);
  $("all").replaceChildren(...ALL.filter(([value]) => SWITCHES.seen || value !== "seen").map(([value, name, about]) => el("button", { value, onclick: () => open(value) }, name, el("small", {}, about))));
  $("news").onclick = () => open(page.sheet === "story" ? null : "story");
  $("shut").onclick = () => open(null);
  $("speed").onclick = () => {
    const on = $("speeds").hidden;
    $("speeds").hidden = !on;
    $("speed").setAttribute("aria-expanded", String(on));
  };
  $("inside").addEventListener("toggle", () => $("inside").open && view.selected >= 0 && ponder(view.selected));
  addEventListener("keydown", ({ key }) => key === "Escape" && (page.sheet === MAPPED ? skills.out() : page.sheet ? open(null) : view.selected >= 0 ? follow(-1) : visit(-1)));
  $("clock").onclick = () => {
    page.clock = !page.clock;
    $("clock").setAttribute("aria-expanded", String(page.clock));
    tell();
  };
  $("clock").onkeydown = ({ key }) => key === "Enter" && $("clock").onclick();
  $("play").onclick = () => (play(!page.playing), tells({ playing: page.playing }));
  $("new").onclick = () => {
    open(null);
    begin(Math.floor(Math.random() * 1e6));
    tells({ seed: page.seed });
  };
  $("close").onclick = () => (life.living ? life.near(false) : follow(-1));
  $("ask").replaceChildren(el("option", { value: "" }, "Ask for…"), ...ASKS.map((name) => el("option", { value: name }, name)));
  $("ask").onchange = () => {
    if ($("ask").value) askFor($("ask").value);
    $("ask").value = "";
  };
  $("theirs").onclick = () => {
    const { x, y, reach } = spread(view.now, view.land, view.family);
    view.camera.fly({ x, y, far: view.camera.span(Math.max(NEAR, 2.6 * reach)) });
  };
  $("dedicate").onclick = () => askVillage(DEDICATE, SAYS.Dedicate);
  $("offers").replaceChildren(...Object.keys(OFFERS).map((name) => el("button", { onclick: () => askVillage(OFFERS[name], SAYS[name]) }, name)));
  const choose = (speed) => {
    page.speed = speed;
    $("speed").textContent = `${speed}×`;
    $("speed").setAttribute("aria-label", `Speed: ${speed} times`);
    for (const b of $("speeds").children) b.setAttribute("aria-pressed", String(b.textContent === `${speed}×`));
    $("speeds").hidden = true;
    $("speed").setAttribute("aria-expanded", "false");
  };
  $("speeds").replaceChildren(
    ...SPEEDS.map((speed) => el("button", { onclick: () => (choose(speed), tells({ speed })) }, `${speed}×`)),
  );
  // Beside another island, in a page that shows both, what is pressed here holds there too.
  addEventListener("message", ({ source, data }) => {
    if (parent === window || source !== parent || !data) return;
    if (SPEEDS.includes(data.speed)) choose(data.speed);
    if (typeof data.playing === "boolean") play(data.playing);
    if (typeof data.ailing === "boolean") view.ailing = data.ailing;
    if (data.camera) Object.assign(view.camera.goal, data.camera), (view.follow = false);
    if (Number.isInteger(data.custom)) page.custom = data.custom;
    if (typeof data.alone === "boolean") document.body.classList.toggle("paired", !data.alone);
    if (data.island) (document.body.classList.add("paired"), (page.island = data.island));
    if (Number.isInteger(data.seed)) begin(data.seed);
  });
  choose(1);
  for (const b of $("judges").children) {
    b.onclick = () => {
      const deed = OF_GOAL.get(view.now.aim[view.selected]);
      if (!deed) return;
      page.judged = `${view.uid} ${deed}`;
      judged(deed, b.value, view.selected);
      tell();
    };
  }
  if (appears) plays();
  const shows = () => tells({ camera: { ...view.camera.goal } });
  const mapped = () => page.sheet === MAPPED;
  gestures($("world"), {
    pan: (from, to) => (mapped() ? skills.pan(from, to) : ((view.follow = false), view.camera.pan(from, to), shows())),
    turn: (around, over) => mapped() || (view.camera.turn(around, over), shows()),
    zoom: (factor, x, y) => mapped() || (view.camera.zoom(factor, x, y), shows()),
    tap: (x, y) => (mapped() ? skills.tap(x, y) : tap(x, y)),
  });
  $("map").onclick = (e) => {
    if (page.map.opens) return openMap(true);
    view.follow = false;
    const { about: words, ...there } = page.map.under(e.offsetX, e.offsetY);
    view.camera.fly(there);
    openMap(false);
    if (words) tellSight(words);
  };
  $("network").onclick = (e) => {
    const unit = page.unitAt?.(e.offsetX, e.offsetY);
    page.focus = unit === page.focus ? null : unit;
  };
}

/** Counts what one thinks of somebody, and has it rise over their head. */
function judged(deed, kind, i) {
  run.judge(kind, deed);
  page.cheer?.sign.remove();
  const sign = el("i", { class: `cheer ${kind}`, "aria-hidden": "true" });
  sign.innerHTML = kind === "praise" ? HEART : CROSS;
  $("stage").append(sign);
  page.cheer = { sign, uid: view.now.uid[i] };
  cheer();
  setTimeout(() => sign.remove(), 1600);
}

/** Keeps it over their head while they walk on. */
function cheer() {
  const { sign, uid } = page.cheer;
  const i = view.now.uid.indexOf(uid);
  if (i < 0 || !view.moves.bodies[i]) return;
  const [x, y] = view.moves.place(i);
  const [left, top] = view.camera.screen(x, view.land.at(x, y) + HEAD, y);
  [sign.style.left, sign.style.top] = [`${left}px`, `${top}px`];
}

/** What there is only for whoever plays: the first minutes, and the path. */
function plays() {
  first = new First({ says: $("does"), judge: $("judge") }, {
    now: () => view.now,
    appears,
    place: (i) => view.moves.place(i),
    far: (i) => Math.hypot(view.moves.place(i)[0] - view.camera.now.x, view.moves.place(i)[1] - view.camera.now.y),
    free: () => view.selected < 0 && view.home < 0,
    go: (x, y, tiles) => ((view.follow = true), view.camera.fly({ x, y, far: view.camera.span(tiles) })),
    ring: (i) => (view.ringed = i),
    judged,
    evening: () => {
      run.first = true;
      moments.waits = null; // what was before is nobody's news any more
      page.speed = NIGHT;
      toPath(`${alive()} alive. Winter in ${Math.round((WINTER - view.now.tick) / DAY)} days.`, "Go on");
    },
  });
  first.on = !run.first;
  if (run.first) appears.meet("clock");
  home = new Home($("path"), {
    path: () => ({ place: appears.place, year: Math.min(LAST, 1 + Math.floor(run.year)) }),
    goes: async (where) => {
      if (where === "watch") return leavePath();
      if (where === "again" || !alive()) return again();
      play(true);
      if (run.tick < DAY) page.speed = NIGHT;
      if (where) return open(where);
      toThem();
      page.arrives = false;
    },
  });
}

/** Down to where most people sit together, and with something over the lower part of the screen, above that. */
function toThem(over) {
  const [x, y] = hearth(view.now, view.land);
  const { camera } = view;
  const tilt = over ? THEM.tilt : NIGHTLY;
  const far = camera.span(THEM.span);
  // What covers it lies below on a high screen, and to the right on a wide one.
  const high = camera.high > camera.wide;
  const lower = over && high ? (RAISED * camera.pixel * camera.high * far) / Math.sin(tilt) : 0;
  const aside = over && !high ? 0.24 * camera.wide * camera.pixel * far : 0;
  const [sin, cos] = [Math.sin(THEM.turn), Math.cos(THEM.turn)];
  camera.fly({ x: x + lower * sin + aside * cos, y: y + lower * cos - aside * sin, far, tilt, turn: THEM.turn });
}

/** Another try from the start, on the same island. */
async function again() {
  await run.forget();
  appears.met.clear();
  appears.at(1);
  await landFirst();
  toThem();
  page.fitted = true;
  plays();
}

/** From playing to watching: everything there is, on the village that stands already. */
async function leavePath() {
  [first, run] = [null, null];
  view.plain = false;
  appears.at();
  document.body.classList.remove("playing");
  await page.watch();
}

/** The island on which one plays, some time after its people landed. */
async function landFirst() {
  page.island = { people: FIRST.people, size: FIRST.size };
  await begin(FIRST.seed);
  await engine.change({ live: { ticks: FIRST.ahead, longest: Infinity, whole: true } });
  look();
}

/** Goes on with an island that was left, and with what the page knew of it. */
async function goBack() {
  const { lists } = run;
  Object.assign(page, { island: { people: FIRST.people, size: FIRST.size }, seed: FIRST.seed, leaving: true });
  if (!(await engine.beginKept(await run.island()))) return;
  land();
  [page.hours, page.lives] = [new Hours(lists.hours, view.now.tick), new Lives(lists.lives)];
  if (await engine.more(story.call)) story.hear({ [story.call.join(" ")]: engine.ask(...story.call) });
}

/** data/school.bin: how many brains, after how many millions of steps each was saved, then their genes. */
function brainsOf(file, genes) {
  const [n] = new Float32Array(file, 0, 1);
  const steps = [...new Float32Array(file, 4, n)];
  const brains = steps.map((_, k) => new Float32Array(file, 4 * (1 + n + k * genes), genes));
  return { steps, brains };
}

/**
 * Opens on an island that was kept, and before it, for one picture, on what became of the same one where nobody had
 * learned anything: see keep.mjs. False where there is none for this engine.
 */
async function openKept(file, engineIs) {
  if (!SWITCHES.opening || !file?.length) return false;
  const { about, lists } = unbundled(file);
  if (about.engine !== engineIs) return false;
  const of = (kind) => Object.fromEntries(Object.entries(lists).flatMap(([name, list]) => (name.startsWith(kind) ? [[name.slice(kind.length), list]] : [])));
  opening = new Opening($("opening"), {
    goes: (where, { x, y }) => {
      view.camera.fly({ x, y });
      if (where) return open(where);
      clearTimeout(page.tellingLand);
      tip(["Tap a person or a home"], innerWidth / 2 - 98, innerHeight - 150);
      page.tellingLand = setTimeout(() => tip(null), READING);
    },
  });
  page.leaving = true;
  engine.seen = { tick: about.tick, lists: of("list:"), answers: of("call:") };
  view.begin();
  scene.begin(view.land);
  opening.take(view, scene);
  // Up to here it is the same island for everybody. What becomes of it is another story on every visit.
  page.by = new URLSearchParams(location.search).has("lab") ? 0 : 1 + Math.floor(Math.random() * 2 ** 31);
  if (!(await engine.beginKept({ words: about.words, by: page.by, ...lists }))) return false;
  page.seed = about.seed;
  land();
  [page.hours, page.lives] = [new Hours(lists.hours, view.now.tick), new Lives(lists.lives)];
  opening.begin(view, scene, about, dayOf(about.tick));
  page.fitted = true;
  if (await engine.more(story.call)) story.hear({ [story.call.join(" ")]: engine.ask(...story.call) });
  return true;
}

async function main() {
  const [wasm, brains, found, learned, reached] = await Promise.all(["engine.wasm", "data/school.bin", "data/results.json", "data/learned.json", "data/advances.json"].map(load));
  engine = await Beside.open(wasm, WANTS, () => begin(page.seed));
  [view, pulse] = [new WorldView(engine), new Pulse(engine)];
  const [findings, counted, advances] = [found, learned, reached].map((file) => JSON.parse(new TextDecoder().decode(file)));
  const school = brainsOf(brains.buffer, engine.genes);
  page.reached = advances;
  page.learned = counted.brain === nameOf(school.brains.at(-1)) ? counted : null;
  if (findings.cards.length) {
    const box = el("div", { id: "results" });
    results(box, findings, school.brains.at(-1), tip);
    page.findings = el("details", {}, el("summary", {}, "More results"), box);
  }
  const gl = connect($("world"));
  if (!gl) {
    // Nothing else may lie over the words.
    for (const id of ["start", "opening"]) $(id).remove();
    document.body.classList.remove("starting", "opening");
    show("island");
    return void ($("told").textContent = "Needs WebGL 2");
  }
  scene = new Scene(gl);
  sizes = new Sizes($("sizes"), wasm, (all) => {
    show("island");
    begin(Math.floor(Math.random() * 1e6), structuredClone(all));
  }, () => show("island"));
  training = new Training(engine, wasm, school, {
    restart: () => begin(page.seed),
    enter,
    show: (open) => show(open ? "train" : "island"),
  });
  /** The village that stands already, or where there is none a new island. */
  const watch = async () => {
    view.plain = false;
    [first, run] = [null, null];
    appears?.at();
    document.body.classList.add("opening");
    delete page.island;
    if (await openKept(await load("data/grown.bin"), printOf(wasm))) return;
    $("opening").remove();
    document.body.classList.remove("opening");
    await begin(USUAL_ONE);
  };
  if (SWITCHES.start) {
    page.watch = watch;
    run = await Run.open(printOf(wasm));
    appears = new Appears(1);
    if (run.kept) appears.at(placeOf(run.year));
    start = new Start($("start"), {
      watch,
      // Who has been here before sees how far they came. Otherwise the day begins anew, if one looked on for long.
      play: async () => {
        document.body.classList.add("playing");
        if (view.now.tick > LINGERS && !run.first) await landFirst();
        view.plain = false;
      },
    });
    await (run.kept ? goBack() : landFirst());
    document.addEventListener("visibilitychange", () => document.hidden && !start.on && keepRun());
  } else {
    $("start").remove();
    document.body.classList.remove("starting");
    await watch();
  }
  wire();
  open(null);
  show("island");
  tells({ ready: true });
  if (start) {
    page.fitted = view.plain = true;
    scene.fit(1);
    Object.assign(view.camera, { wide: $("world").clientWidth, high: $("world").clientHeight });
    start.ready(view.camera, hearth(view.now, view.land));
    if (run.kept) start.back = () => ((page.arrives = true), document.body.classList.add("playing"), (view.plain = false), toPath(`${alive()} alive`, "Continue", [...(album.any ? ["seen"] : []), "watch", "again"], true), toThem(true));
  }
  if (new URLSearchParams(location.search).has("lab")) globalThis.isosim = { page, skills, view, scene, engine, play, begin, look, live: async (ticks) => (await engine.change({ live: { ticks, longest: 1e9, whole: true } }), look()) };
  requestAnimationFrame(frame);
}

main();
