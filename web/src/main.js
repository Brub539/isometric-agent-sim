// The page: time, tabs, and what each tab shows.

import { BRAIN, Engine, SHAPES } from "./engine.js";
import { Record } from "./record.js";
import { WorldView } from "./world.js";
import { choose, el, figure, key, ready, theme, tip } from "./dom.js";
import { QUESTIONS } from "./questions.js";
import * as chart from "./charts.js";
import * as life from "./life.js";
import * as sums from "./sums.js";
import { ABOUT } from "./about.js";
import { along, css, diverge, mix, number, rgb } from "./theme.js";
import { DAY, DEATHS, DOING, GENES, LIFE_YEAR, YEAR, bits } from "./names.js";

const $ = (id) => document.getElementById(id);
const FAMILY = ["#8b6cff", "#ff8a3c", "#15b8b0", "#f2588a", "#f4c430", "#4d9bff", "#7cc243"];
const OTHERS = "#b9c4ca";
const PALE = FAMILY.map((c) => "#" + mix(rgb(c), [236, 240, 240], 0.55).map((v) => Math.round(v).toString(16).padStart(2, "0")).join(""));
const SPEEDS = { Slow: 6, Normal: 20, Fast: 80, Most: Infinity };
const TABS = { island: "Island", life: "One life", questions: "Questions", experiments: "Experiments", about: "How it works" };
const COLOURS = { family: "Family", doing: "What they do", knows: "What they know of plants", energy: "How full they are", age: "Age", generation: "Generation" };
const WORLD_PARTS = { births: "Births", sexes: "Two sexes", ageing: "Ageing", genes: "Body genes", social: "Giving and company", sun: "Day and night", temperature: "Heat and cold", thirst: "Thirst",
  seasons: "Seasons", weather: "Storms and droughts", soil: "Soil that tires", slopes: "Steep slopes", disease: "Disease", animals: "Animals", shuffled_plants: "Plants differ by island",
  shuffled_places: "Waters differ by island", shuffled_animals: "Animals differ by island", faces: "Faces", hidden_body: "Own body unknown", calls: "Calls", treatments: "Treating food", building: "Fire and building" };
const BRAIN_PARTS = { LEARNS: "Learns from what happens", TASTES: "Remembers tastes and fears", WATCHES: "Copies elders", CURIOUS: "Curiosity", REMEMBERS: "Working memory", PLACES: "Remembers places", PEOPLE: "Remembers others",
  CHEMISTRY: "Decides when to learn", WANTS: "Wants that evolve", COSTS: "Thinking costs energy" };

const app = { tab: "island", playing: true, speed: "Normal", colour: "family", owed: 0, question: "know", choices: {}, record: null, run: "live", span: null, trail: null };
let engine, view;

/** Files packed into the page by web/build.py, or beside it while developing. */
async function load(name) {
  const packed = globalThis.PACKED?.[name];
  if (!packed) return new Uint8Array(await (await fetch(name)).arrayBuffer());
  const raw = Uint8Array.from(atob(packed), (c) => c.charCodeAt(0));
  return new Uint8Array(await new Response(new Blob([raw]).stream().pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
}

const DEFAULT = { width: 80, height: 80, shape: "island", slots: 300, food: 1900, regrow: 2, animals: 72, seed: 6, founders: 220, off: 0, brain: BRAIN.ALL, rate: 0.01, size: 0.1, brains: "evolved" };
let plan = { ...DEFAULT };

function begin() {
  $("loading").hidden = false;
  // One breath, so that the page can say what it is doing.
  setTimeout(() => {
    engine.begin(plan, plan.brains === "evolved" ? app.stock : null);
    engine.record({ moments: 20, beliefs: 100, days: 20 });
    view.begin();
    app.owed = 0;
    app.record = null;
    app.span = null;
    app.families = null;
    app.fitted = false;
    app.playing = true;
    app.over = false;
    $("play").textContent = "Pause";
    $("loading").hidden = true;
    show(app.tab);
  }, 30);
}

// --- time --------------------------------------------------------------------------------------------------------

let last = 0, shown = 0;
function frame(ms) {
  requestAnimationFrame(frame);
  const dt = Math.min(0.1, (ms - last) / 1000 || 0.016);
  last = ms;
  if (!engine.set) return;
  let blend = 1;
  if (app.playing && !app.over) {
    app.owed += dt * SPEEDS[app.speed];
    const start = performance.now();
    let ran = 0, alive = 1;
    while (app.owed >= 1 && alive && (ran === 0 || performance.now() - start < 13)) {
      if (ran === 0 || SPEEDS[app.speed] < 60) view.catchUp();
      alive = engine.tick(1);
      ran++;
      app.owed -= 1;
    }
    if (ran) {
      view.catchUp();
      if (!alive) stop();
    }
    if (app.owed > 1) app.owed = 0; // the machine can't keep up; don't pile up a debt
    blend = SPEEDS[app.speed] < 60 ? app.owed : 1;
    if (ran && view.selected >= 0) remember();
  }
  const canvas = $("world"), wide = canvas.clientWidth, high = canvas.clientHeight, scale = Math.min(2, devicePixelRatio || 1);
  if (!wide || !high) return;
  if (canvas.width !== Math.round(wide * scale) || canvas.height !== Math.round(high * scale)) (canvas.width = Math.round(wide * scale)), (canvas.height = Math.round(high * scale));
  if (!app.fitted) view.fit(wide, high), (app.fitted = true);
  const g = canvas.getContext("2d");
  g.setTransform(scale, 0, 0, scale, 0, 0);
  view.colourOf = painter();
  view.draw(g, wide, high, blend, dt, daylight());
  if (ms - shown > (app.tab === "life" ? 140 : 500)) (shown = ms), tell();
}

function stop() {
  app.over = true;
  $("clock").textContent += "\nThey died out";
}

function daylight() {
  if (plan.off & bits("sun")) return 1;
  const at = (view.now.tick % DAY) / DAY;
  return at > 0.6 ? 0 : Math.sin((at / 0.6) * Math.PI) ** 0.6;
}

function clock() {
  const t = view.now.tick, hour = (((t % DAY) / DAY) * 24 + 6) % 24, season = ["Spring", "Summer", "Autumn", "Winter"][Math.floor(((t % YEAR) / YEAR) * 4)];
  const sky = view.now.weather[0] > 0 ? ", storm" : view.now.weather[1] > 0 ? ", drought" : "";
  return `Day ${Math.floor(t / DAY) + 1}, ${String(Math.floor(hour)).padStart(2, "0")}:${String(Math.floor((hour % 1) * 6) * 10).padStart(2, "0")}\n${season}${sky}`;
}

// --- colours ------------------------------------------------------------------------------------------------------

function painter() {
  const now = view.now, t = theme();
  if (app.colour === "family") {
    if (!app.families || now.tick - app.families.tick > 200) {
      const count = new Map();
      now.line.forEach((line, i) => now.energy[i] > 0 && count.set(line, (count.get(line) || 0) + 1));
      // A family keeps its colour for as long as it stays among the largest.
      const big = [...count].sort((a, b) => b[1] - a[1] || a[0] - b[0]).slice(0, FAMILY.length).map((f) => f[0]), old = app.families?.of || new Map(), of = new Map();
      big.forEach((line) => old.has(line) && of.set(line, old.get(line)));
      const free = FAMILY.filter((c) => ![...of.values()].includes(c));
      big.forEach((line) => of.has(line) || of.set(line, free.shift()));
      app.families = { of, tick: now.tick, count };
    }
    return (i) => app.families.of.get(now.line[i]) || PALE[now.line[i] % PALE.length];
  }
  if (app.colour === "doing") return (i) => ({ 0: "#4d9bff", 9: "#f4c430", 10: "#15b8b0", 14: "#e5484d", 13: "#f2588a" })[now.last_action[i]] || (now.last_action[i] <= 8 ? OTHERS : "#8b6cff");
  const ramp = (v) => css(along(t.ramp, v));
  if (app.colour === "energy") return (i) => ramp(now.energy[i] / now.cap[i]);
  if (app.colour === "age") return (i) => ramp(now.age[i] / 3600);
  if (app.colour === "generation") {
    const g = engine.get("generation").slice(), alive = [...g].filter((_, i) => now.energy[i] > 0), a = Math.min(...alive), b = Math.max(...alive);
    return (i) => ramp((g[i] - a) / (b - a || 1));
  }
  if (!app.known || Math.abs(now.tick - app.known.tick) > 60) app.known = { tick: now.tick, of: engine.known() };
  return (i) => css(diverge(t, app.known.of[i * 2] * 2.5));
}

const COLOUR_KEYS = {
  doing: () => key([["#4d9bff", "rest"], [OTHERS, "walk"], ["#f4c430", "eat"], ["#15b8b0", "drink"], ["#f2588a", "give"], ["#e5484d", "hit"], ["#8b6cff", "anything else"]]),
  knows: () => key([[theme().hot, "poison looks better"], [theme().middle, "no idea"], [theme().cold, "knows food from poison"]]),
};
const ramped = (low, high) => () => key([[theme().ramp[0], low], [theme().ramp[6], high]]);
Object.assign(COLOUR_KEYS, { energy: ramped("starving", "full"), age: ramped("newborn", "60 years"), generation: ramped("earliest alive", "latest") });

// --- tabs ----------------------------------------------------------------------------------------------------------

function show(tab) {
  app.tab = tab;
  document.body.dataset.tab = tab;
  tip();
  $("tabs").replaceChildren(...Object.entries(TABS).map(([id, name]) => el("button", { role: "tab", "aria-selected": String(id === tab), onclick: () => show(id) }, name)));
  $("page").replaceChildren(...{ island, life: oneLife, questions, experiments, about }[tab]());
  $("page").scrollTop = 0;
  tell();
}

/** Refreshes whatever on the page follows the clock. */
function tell() {
  if (!view.now) return;
  if (!app.over) $("clock").textContent = clock();
  app.live?.();
}

const figures = (items) => el("dl", { class: "figures" }, items.map(([name, id]) => el("div", {}, el("dt", {}, name), el("dd", { id }))));
const put = (id, text) => $(id) && $(id).textContent !== text && ($(id).textContent = text);

function island() {
  const legend = el("div");
  const families = () => key([...app.families.of].map(([line, colour]) => [colour, `Family ${line} (${app.families.count.get(line) || 0})`]).concat([[PALE[0], "pale: all others"]]));
  const curve = figure({ title: "Foragers alive", high: 120, draw: (g, w, h) => {
    const { x, y } = app.past || { x: [0], y: [0] };
    return chart.lines(g, w, h, theme(), { x, xWords: (t) => `Day ${Math.floor(t / DAY) + 1}`, series: [{ name: "alive", colour: theme().series[0], y }] });
  } });
  app.live = () => {
    const now = view.now, alive = [...now.energy].reduce((n, e) => n + (e > 0), 0), age = [...now.age].filter((_, i) => now.energy[i] > 0), gen = engine.get("generation"), kids = [...now.age].filter((a, i) => now.energy[i] > 0 && a < 840).length;
    put("n-alive", number(alive));
    put("n-kids", number(kids));
    put("n-age", String(Math.round(sums.mean(age) / LIFE_YEAR || 0)));
    put("n-gen", sums.mean([...gen].filter((_, i) => now.energy[i] > 0)).toFixed(1));
    legend.replaceChildren(app.colour === "family" ? (app.families ? families() : "") : COLOUR_KEYS[app.colour]());
    app.past ||= { x: [], y: [] };
    if (now.tick < app.past.x[app.past.x.length - 1]) app.past = { x: [], y: [] };
    if (app.past.x[app.past.x.length - 1] !== now.tick) app.past.x.push(now.tick), app.past.y.push(alive);
    if (app.past.x.length > 600) (app.past.x = app.past.x.filter((_, k) => k % 2)), (app.past.y = app.past.y.filter((_, k) => k % 2));
    curve.paint();
  };
  return [
    el("h2", {}, "Every forager has a brain of its own"),
    el("p", {}, "It grows from its parents' genes and keeps learning until it dies. Nobody programmed what they do. Which plants feed and which kill differs from island to island, so each life has to find out."),
    figures([["alive", "n-alive"], ["children", "n-kids"], ["mean age, years", "n-age"], ["generation", "n-gen"]]),
    el("div", { class: "row" }, choose("Colour them by", COLOURS, app.colour, (v) => ((app.colour = v), tell()))),
    legend, curve,
    el("h3", {}, "Start another island"), ...planner(),
    el("p", { class: "small" }, "Tap a forager to follow it. Drag to move, scroll or pinch to zoom."),
  ];
}

function planner() {
  const next = { ...plan }, seed = el("input", { type: "number", min: 0, max: 999999999, value: Math.floor(Math.random() * 1000), id: "seed" });
  const check = (parts, get, set) => el("div", { class: "checks" }, Object.entries(parts).map(([k, name]) => {
    const box = el("input", { type: "checkbox", id: "part-" + k, checked: get(k), onchange: () => set(k, box.checked) });
    return el("label", {}, box, name);
  }));
  return [
    el("div", { class: "row" },
      choose("Shape", Object.fromEntries(SHAPES.map((s) => [s, s[0].toUpperCase() + s.slice(1)])), next.shape, (v) => (next.shape = v)),
      choose("First brains", { evolved: "Evolved beforehand", random: "Random" }, next.brains, (v) => (next.brains = v)),
      el("label", {}, "Island number", seed)),
    el("details", {}, el("summary", {}, "Switch parts of the world off"), check(WORLD_PARTS, (k) => !(next.off & bits(k)), (k, on) => (next.off = on ? next.off & ~bits(k) : next.off | bits(k)))),
    el("details", {}, el("summary", {}, "Switch parts of the brain off"), check(BRAIN_PARTS, (k) => !!(next.brain & BRAIN[k]), (k, on) => (next.brain = on ? next.brain | BRAIN[k] : next.brain & ~BRAIN[k]))),
    el("div", { class: "row" }, el("button", { class: "main", onclick: () => ((plan = { ...next, seed: Math.max(0, Math.floor(+seed.value || 0)) }), begin()) }, "Start this island")),
  ];
}

// --- one life --------------------------------------------------------------------------------------------------------

function remember() {
  const m = engine.minds(), i = view.selected;
  if (!app.trail || app.trail.uid !== view.uid) app.trail = { uid: view.uid, tick: [], value: [], error: [] };
  const t = app.trail;
  t.tick.push(view.now.tick);
  t.value.push(m[i * 6]);
  t.error.push(m[i * 6 + 1]);
  if (t.tick.length > 240) for (const k of ["tick", "value", "error"]) t[k].shift();
}

/** The hidden facts of the live island. */
function truth() {
  const look = [...engine.get("animal_look")], kindOf = [];
  look.forEach((l, kind) => (kindOf[l] = kind));
  return { nature: engine.get("nature").slice(), kindOf };
}

function oneLife() {
  app.live = null;
  if (view.selected < 0) {
    const pick = (score) => () => {
      const now = view.now;
      let best = -1, most = -Infinity;
      now.energy.forEach((e, i) => e > 0 && score(now, i) > most && ((most = score(now, i)), (best = i)));
      follow(best);
    };
    const kids = engine.get("children").slice();
    return [
      el("h2", {}, "Look inside one of them"), el("p", {}, app.gone || "Tap a forager on the island, or pick one here."),
      el("div", { class: "asks" }, el("button", { onclick: pick((n, i) => n.age[i]) }, "The oldest"), el("button", { onclick: pick((_, i) => kids[i]) }, "The one with most children"),
        el("button", { onclick: pick((n, i) => (n.age[i] < 840 ? n.age[i] : -1)) }, "A child"), el("button", { onclick: pick(() => Math.random()) }, "Anyone")),
    ];
  }
  const i = view.selected, facts = truth(), others = [];
  for (let j = 0; j < view.now.energy.length && others.length < 60; j += 1 + Math.floor(view.now.energy.length / 90)) if (view.now.energy[j] > 0) others.push(engine.inspect(j).temper);
  let head = engine.inspect(i);
  const draws = [
    figure({ title: "What it will do next", high: 170, draw: (g, w, h) => life.decides(g, w, h, theme(), head) }),
    figure({ title: "What weighs on it", high: 128, draw: (g, w, h) => life.needs(g, w, h, theme(), head) }),
    figure({ title: "How good life seems to it", high: 150, draw: (g, w, h) => app.trail?.tick.length > 1 && life.mood(g, w, h, theme(), app.trail) }),
    figure({ title: "Its brain at work", high: 330, draw: (g, w, h) => life.network(g, w, h, theme(), head), legend: [[theme().series[0], "excites"], [theme().series[1], "holds back"]] }),
    figure({ title: "Would it eat it? Would it step away?", high: 330, draw: (g, w, h) => life.likes(g, w, h, theme(), head, facts) }),
    figure({ title: "What draws it, and what repels it", high: 290, draw: (g, w, h) => life.draws(g, w, h, theme(), head), legend: [[theme().cold, "draws"], [theme().hot, "repels"]] }),
    figure({ title: "Places it remembers", high: 200, draw: (g, w, h) => life.remembers(g, w, h, theme(), head, view.now.px[i], view.now.py[i]) }),
    figure({ title: "What it expects to come of what it is doing", high: 200, draw: (g, w, h) => life.expects(g, w, h, theme(), head) }),
    figure({ title: "Which senses it has learned to read differently", high: 180, draw: (g, w, h) => life.rewired(g, w, h, theme(), head) }),
    figure({ title: "Its character, against the others", high: 380, draw: (g, w, h) => life.character(g, w, h, theme(), head, others) }),
  ];
  app.live = () => {
    if (view.selected !== i) return show("life");
    const n = view.now, now = engine.inspect(i);
    if (!now) return;
    head = now;
    const mother = engine.get("mother")[i], kids = engine.get("children")[i];
    put("l-doing", (n.carried[i] ? "carried by its mother" : DOING[n.last_action[i]]));
    put("l-age", String(Math.floor(n.age[i] / LIFE_YEAR)));
    put("l-kids", String(kids));
    put("l-units", String(now.units));
    put("l-learned", (now.knows[0] - now.bornKnowing[0] >= 0 ? "+" : "") + (now.knows[0] - now.bornKnowing[0]).toFixed(2));
    put("l-from", mother < 0 ? "One of the first." : `Child of forager ${mother}, of family ${n.line[i]}.`);
    draws.forEach((d) => d.paint());
  };
  if (!app.trail || app.trail.uid !== view.uid) remember();
  return [
    el("h2", {}, `Forager ${view.uid} is `, el("span", { id: "l-doing" })), el("p", { id: "l-from" }),
    figures([["years old", "l-age"], ["children", "l-kids"], ["hidden units", "l-units"], ["learned of plants", "l-learned"]]),
    ...draws,
    el("p", { class: "small" }, `Every number is read from its brain as it runs: ${life.WEIGHTS_NOTE}.`),
    el("button", { onclick: () => (view.select(-1), (app.gone = null), show("life")) }, "Let it go"),
  ];
}

function follow(i) {
  if (i < 0) return;
  view.select(i);
  if (view.camera.size < 34) view.camera.size = 46;
  app.gone = null;
  app.trail = null;
  show("life");
}

// --- questions -------------------------------------------------------------------------------------------------------

function record() {
  if (app.run !== "live") return app.saved;
  if (!app.record || view.now.tick - app.record.about.ended > 100) app.record = new Record(engine.recorded());
  return app.record;
}

function questions() {
  app.live = null;
  const r = record(), q = QUESTIONS.find((v) => v.id === app.question), a = r.about, span = app.span || [a.began, a.ended];
  const choice = (app.choices[q.id] ||= Object.fromEntries(Object.entries(q.choices || {}).map(([k, v]) => [k, q.start?.[k] ?? Object.keys(v)[0]])));
  const place = el("div"), t = theme();
  const reply = () => {
    const [from, to] = app.span || [a.began, a.ended], out = q.answer(r, { from, to, choice, theme: t });
    const charts = out.charts.map((c) => figure(c, { name: q.id + c.title, pick: app.run === "live" ? (uid) => follow(view.now.uid.findIndex((u, i) => u === uid && view.now.energy[i] > 0)) : undefined }));
    place.replaceChildren(...[el("p", { class: "say" }, out.say), out.small && el("p", { class: "small" }, out.small), out.legend && key(out.legend), ...charts].filter(Boolean));
    charts.forEach((c) => c.paint());
  };
  const file = el("input", { type: "file", id: "file", hidden: true, onchange: async () => {
    try {
      open(new Record(new Uint8Array(await file.files[0].arrayBuffer())), file.files[0].name);
    } catch (e) {
      alertly(e.message);
    }
  } });
  const runs = { live: "This island, live", ...Object.fromEntries(app.runs.map((n) => [n.file, n.name])), ...(app.run === "file" ? { file: app.fileName } : {}), open: "Open a recording…" };
  const pick = async (v) => {
    if (v === "open") return file.click();
    if (v === "live") (app.run = "live"), (app.span = null), show("questions");
    else open(new Record(await load(v)), v, v);
  };
  setTimeout(reply, 0);
  return [
    el("h2", {}, "Ask the run a question"),
    el("div", { class: "row" }, choose("Run", runs, app.run, pick), app.run === "live" && el("button", { onclick: () => ((app.record = null), (app.span = null), show("questions")) }, "Read it again"), app.run === "live" && el("button", { onclick: save }, "Save")),
    timeline(r, reply), el("p", { class: "small", id: "span" }, spanWords(r)),
    el("div", { class: "asks" }, QUESTIONS.map((v) => el("button", { "aria-pressed": String(v.id === q.id), onclick: () => ((app.question = v.id), show("questions")) }, v.title))),
    el("h2", {}, q.title),
    q.choices && el("div", { class: "row" }, Object.entries(q.choices).map(([k, v]) => choose(k[0].toUpperCase() + k.slice(1), v, choice[k], (x) => ((choice[k] = x), reply())))),
    place, file,
  ].filter(Boolean);
}

function open(r, name, id = "file") {
  app.saved = r;
  app.run = id;
  app.fileName = name;
  app.span = null;
  show("questions");
}

function alertly(text) {
  document.querySelector("#page h2").after(el("p", { class: "say", role: "alert" }, text));
}

function save() {
  const url = URL.createObjectURL(new Blob([engine.recorded()])), a = el("a", { href: url, download: `island-${plan.seed}.iso` });
  a.click();
  setTimeout(() => URL.revokeObjectURL(url), 5000);
}

const spanWords = (r) => {
  const [a, b] = app.span || [r.about.began, r.about.ended];
  return `Looking at day ${Math.floor(a / DAY) + 1} to day ${Math.floor(b / DAY) + 1}, ${number(r.lives.rows)} lives in all. Drag on the strip to choose a stretch of time.`;
};

/** Population through the run, with storms, droughts and changed facts; dragging chooses a stretch. */
function timeline(r, changed) {
  const canvas = el("canvas", { id: "timeline", "aria-label": "Choose a stretch of time" }), d = r.days, a = r.about, t = theme();
  const paint = () => {
    const [g, w, h] = ready(canvas), X = (v) => ((v - a.began) / (a.ended - a.began || 1)) * w, top = Math.max(1, ...d.population);
    g.fillStyle = t.wash;
    g.fillRect(0, 0, w, h);
    for (let k = 0; k < d.rows; k++) {
      if (!d.storm[k] && !d.drought[k]) continue;
      g.fillStyle = css(d.storm[k] ? [37, 125, 224] : [230, 160, 20], 0.18);
      g.fillRect(X(d.tick[k]), 0, X(a.began + a.rhythm.days) + 1, h);
    }
    g.fillStyle = t.series[0];
    g.beginPath();
    g.moveTo(0, h);
    for (let k = 0; k < d.rows; k++) g.lineTo(X(d.tick[k]), h - (d.population[k] / top) * (h - 14));
    g.lineTo(w, h);
    g.globalAlpha = 0.35;
    g.fill();
    g.globalAlpha = 1;
    g.fillStyle = t.accent;
    for (let k = 1; k < r.truths.rows; k++) g.fillRect(X(r.truths.tick[k]) - 1, 0, 2, h);
    if (app.span) {
      g.fillStyle = css(t.dark ? [12, 26, 32] : [255, 255, 255], 0.72);
      g.fillRect(0, 0, X(app.span[0]), h);
      g.fillRect(X(app.span[1]), 0, w, h);
      g.fillStyle = t.ink;
      app.span.forEach((s) => g.fillRect(X(s) - 1.5, 0, 3, h));
    }
  };
  let from = null;
  const at = (e) => {
    const b = canvas.getBoundingClientRect();
    return a.began + Math.max(0, Math.min(1, (e.clientX - b.left) / b.width)) * (a.ended - a.began);
  };
  canvas.onpointerdown = (e) => ((from = at(e)), canvas.setPointerCapture(e.pointerId));
  canvas.onpointermove = (e) => {
    if (from === null) return;
    const to = at(e);
    app.span = Math.abs(to - from) < (a.ended - a.began) * 0.02 ? null : [Math.min(from, to), Math.max(from, to)];
    paint();
  };
  canvas.onpointerup = canvas.onpointercancel = () => {
    if (from === null) return;
    from = null;
    $("span").textContent = spanWords(r);
    changed();
  };
  new ResizeObserver(paint).observe(canvas);
  return canvas;
}

// --- experiments and explanations --------------------------------------------------------------------------------------

/** How long they lived as training went on, for each way of training, against agents written by hand. */
function trained(all, t) {
  const { curves, deaths } = all.training, least = Math.log10(Math.min(...curves.map((c) => c.steps[0]))), most = Math.log10(Math.max(...curves.map((c) => c.steps[c.steps.length - 1])));
  const x = Array.from({ length: 121 }, (_, k) => least + ((most - least) * k) / 120), words = (v) => number(10 ** v);
  const at = (c, v) => {
    const s = 10 ** v, k = c.steps.findIndex((n) => n >= s * 0.999);
    if (k < 0 || s < c.steps[0] * 0.999) return NaN;
    if (!k) return c.life[0];
    return c.life[k - 1] + ((c.life[k] - c.life[k - 1]) * (s - c.steps[k - 1])) / (c.steps[k] - c.steps[k - 1]);
  };
  const decades = curves.map((c) => `${c.name.toLowerCase()} ended at ${Math.round(c.life.slice(-5).reduce((a, b) => a + b) / Math.min(5, c.life.length))}`);
  const causes = deaths.causes[0].map((_, k) => k).filter((k) => k && deaths.causes.reduce((s, d) => s + d[k], 0) > 0.01 * deaths.causes.flat().reduce((a, b) => a + b, 0));
  const colours = [t.series[0], t.series[1], t.series[2], t.series[3], t.series[4], t.series[5], t.rest, t.soft, t.line];
  return el("section", {},
    el("h3", {}, "How did they get this good?"),
    el("p", { class: "say" }, `Everybody starts out random and lives about ${Math.round(curves[0].life[0])} ticks. In ticks lived per death, ${decades.join("; ")}.`),
    figure({ title: "Length of life while training", high: 300, draw: (g, w, h) => chart.lines(g, w, h, t, { x, xWords: words, xName: "ticks lived by all foragers together (logarithmic)", yName: "ticks lived per death", series: curves.map((c, k) => ({ name: c.name, colour: t.series[k], y: x.map((v) => at(c, v)) })) }) }),
    el("p", { class: "small" }, "These are the numbers written down during training, on the islands trained on. The comparisons below are on islands nobody was trained on."),
    figure({ title: "What they died of, as they evolved", high: 260, draw: (g, w, h) => {
      const sum = deaths.causes.map((d) => d.reduce((a, b) => a + b, 0) || 1);
      return chart.layers(g, w, h, t, { x: deaths.steps, xWords: number, xName: "ticks lived by all foragers together", yName: "share of deaths, %", layers: causes.map((c, k) => ({ name: DEATHS[c], colour: colours[k], y: deaths.causes.map((d, n) => (d[c] / sum[n]) * 100) })) });
    } }));
}

/** One long recorded run next to published biology. */
function alive(all, t) {
  const { survival: s, heredity, helping, patches, population: p } = all.biology, pc = (v) => Math.round(v * 100) + "%";
  const genes = Object.entries(heredity || {}).filter(([, v]) => v), help = Object.entries(helping).filter(([, v]) => v.compared);
  return el("section", {},
    el("h3", {}, "Do they behave like living things?"),
    el("p", { class: "say" }, `Of ${number(s.born)} children born on one island in ${p.days} days, ${pc(s.to_15)} reached the age of 15 and ${pc(s.to_45)} reached 45. Among real hunter-gatherers it is ${pc(s.real[15])} and ${pc(s.real[45])}.`),
    figure({ title: "Still alive at each age", high: 240, draw: (g, w, h) => chart.lines(g, w, h, t, { x: s.ages, xName: "age in years", yName: "share alive, %", y: [0, 100], series: [{ name: "Here", colour: t.series[0], y: s.alive.map((v) => v * 100) }, { name: "Hunter-gatherers", colour: t.soft, dash: [6, 4], y: s.real.map((v) => v * 100) }] }) }),
    genes.length > 0 && figure({ title: "How much children take after their parents (1 is entirely)", high: 14 + genes.length * 30, draw: (g, w, h) => chart.bars(g, w, h, t, { rows: genes.map(([name, [value, low, high]]) => ({ name: name === "length of life" ? "Length of life" : GENES[["hacns1", "bipedalism", "dietary_flexibility", "social_bonding", "body_size", "coat", "resistance"].indexOf(name)], value, low, high, colour: name === "length of life" ? t.series[1] : t.series[0] })), range: [Math.min(0, ...genes.map(([, v]) => v[1])), 1.2], words: (v) => v.toFixed(2) }) }),
    help.length > 0 && figure({ title: "Who gets the gifts and the blows (relatedness; a parent or child is 0.5)", high: 14 + help.length * 68, draw: (g, w, h) => chart.bars(g, w, h, t, { rows: help.flatMap(([kind, v]) => [{ name: kind === "gift" ? "Given food" : "Hit", value: v.to, colour: t.series[0], note: `${v.compared} times` }, { name: "Others nearby", value: v.around, colour: t.rest }]), words: (v) => v.toFixed(2) }) }),
    patches && figure({ title: "Food taken from a plant, by how long the way to it was", high: 220, draw: (g, w, h) => chart.lines(g, w, h, t, { x: patches.way, xName: "ticks since leaving the last plant", yName: "biomass taken", y: [0, Math.max(...patches.took) * 1.25], series: [{ name: "", colour: t.series[0], y: patches.took }] }) }),
    el("p", { class: "small" }, "Human curve: Gurven and Kaplan 2007. Hamilton's rule says help should go to kin more than chance would send it there. The marginal value theorem says a longer way should be followed by a bigger meal. One run, so these describe it and prove nothing."));
}

function experiments() {
  app.live = null;
  const all = app.experiments, t = theme();
  return [
    el("h2", {}, "Did it matter?"),
    all.training && trained(all, t),
    el("p", {}, all.about),
    ...all.list.map((x) => {
      if (x.lines) {
        const f = figure({ title: x.unit, high: 260, draw: (g, w, h) => chart.lines(g, w, h, t, { x: x.x, xName: "ticks before and after everything changed", series: x.lines.map((s, k) => ({ ...s, colour: k ? t.soft : t.series[0] })), marks: [{ x: 0, name: "every fact changes" }] }) });
        return el("section", {}, el("h3", {}, x.question), el("p", { class: "say" }, x.answer), f, el("p", { class: "small" }, x.how));
      }
      const low = Math.min(0, ...x.arms.flatMap((a) => [a.low])), high = Math.max(...x.arms.flatMap((a) => [a.high, a.mean]));
      const f = figure({ title: x.unit, high: 14 + x.arms.length * 34, draw: (g, w, h) => {
        return chart.bars(g, w, h, t, { rows: x.arms.map((a) => ({ name: a.name, value: a.mean, low: a.low, high: a.high, colour: a.plain ? t.rest : t.series[0], note: `${a.runs.length} islands` })), range: [low, high * 1.02], words: number });
      } });
      return el("section", {}, el("h3", {}, x.question), el("p", { class: "say" }, x.answer), f, el("p", { class: "small" }, x.how));
    }),
    all.biology && alive(all, t),
  ].filter(Boolean);
}

function about() {
  app.live = null;
  return ABOUT(el);
}

// --- hands on the island ------------------------------------------------------------------------------------------------

function hands() {
  const canvas = $("world"), fingers = new Map();
  let moved = 0, apart = 0;
  const spot = (e) => {
    const r = canvas.getBoundingClientRect();
    return [e.clientX - r.left, e.clientY - r.top];
  };
  canvas.onpointerdown = (e) => {
    fingers.set(e.pointerId, spot(e));
    canvas.setPointerCapture(e.pointerId);
    if (fingers.size === 1) moved = 0;
    apart = 0;
  };
  canvas.onpointermove = (e) => {
    const was = fingers.get(e.pointerId), now = spot(e);
    if (!was) return;
    fingers.set(e.pointerId, now);
    if (fingers.size === 1) {
      moved += Math.abs(now[0] - was[0]) + Math.abs(now[1] - was[1]);
      if (moved > 6) view.pan(now[0] - was[0], now[1] - was[1]);
    } else {
      const [a, b] = [...fingers.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]);
      if (apart) view.zoom(d / apart, (a[0] + b[0]) / 2, (a[1] + b[1]) / 2);
      apart = d;
      moved = 99;
    }
  };
  canvas.onpointerup = (e) => {
    if (fingers.size === 1 && moved <= 6) {
      const i = view.at(...spot(e));
      if (i >= 0) follow(i);
      else if (view.selected >= 0) view.select(-1), app.tab === "life" && show("life");
    }
    fingers.delete(e.pointerId);
    apart = 0;
  };
  canvas.onpointercancel = (e) => fingers.delete(e.pointerId);
  canvas.onwheel = (e) => {
    e.preventDefault();
    view.zoom(Math.exp(-e.deltaY * 0.0015), ...spot(e));
  };
  addEventListener("keydown", (e) => {
    if (/INPUT|SELECT|TEXTAREA/.test(e.target.tagName)) return;
    const step = { ArrowLeft: [60, 0], ArrowRight: [-60, 0], ArrowUp: [0, 60], ArrowDown: [0, -60] }[e.key];
    if (step) view.pan(...step);
    else if (e.key === "+" || e.key === "=") view.zoom(1.2);
    else if (e.key === "-") view.zoom(1 / 1.2);
    else if (e.key === " " && e.target.tagName !== "BUTTON") $("play").click();
    else return;
    e.preventDefault();
  });
}

async function start() {
  engine = await Engine.load(await load("engine.wasm"));
  view = new WorldView(engine);
  view.lost = (uid) => {
    app.gone = `Forager ${uid} has died. Pick another.`;
    if (app.tab === "life") setTimeout(() => show("life"), 0);
  };
  const stock = await load("founders.bin");
  // Genes are packed as whole numbers, 8192 to one.
  if (stock.byteLength % (2 * engine.calls.genes_each())) throw new Error("its first brains were made for another version");
  app.stock = Float32Array.from(new Int16Array(stock.buffer, stock.byteOffset, stock.byteLength / 2), (v) => v / 8192);
  const text = new TextDecoder();
  app.experiments = JSON.parse(text.decode(await load("experiments.json")));
  app.runs = JSON.parse(text.decode(await load("runs.json")));
  $("speeds").replaceChildren(...Object.keys(SPEEDS).map((name) => el("button", { "aria-pressed": String(name === app.speed), onclick: (e) => {
    app.speed = name;
    [...$("speeds").children].forEach((b) => b.setAttribute("aria-pressed", String(b === e.currentTarget)));
  } }, name)));
  $("play").onclick = () => ((app.playing = !app.playing), ($("play").textContent = app.playing ? "Pause" : "Play"));
  $("fit").onclick = () => ((app.fitted = false), (view.follow = false));
  hands();
  matchMedia("(prefers-color-scheme: dark)").addEventListener("change", () => show(app.tab));
  begin();
  requestAnimationFrame(frame);
}

start().catch((e) => {
  $("loading").textContent = `This browser could not start the island (${e.message}).`;
});
