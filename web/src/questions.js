// The questions one can ask of a run. Each works its answer out from the record: a sentence, and pictures.
//
// answer(record, { from, to, choice, theme, turn }) returns { say, charts: [{ title, high, draw }], small }.

import * as chart from "./charts.js";
import { TEMPERS } from "./engine.js";
import { Island } from "./island.js";
import { along, clamp, css, diverge, mix, number, rgb } from "./theme.js";
import { ACTIONS, ANIMALS, DAY, DEATHS, GENES, LIFE_YEAR, NATURES, PLANTS, FRESH, SEA, TEMPER } from "./names.js";
import * as sums from "./sums.js";

const day = (t) => "Day " + (Math.floor(t / DAY) + 1);
const percent = (v) => Math.round(v * 100) + "%";
const signed = (v) => (v > 0 ? "+" : "") + v.toFixed(2);
const word = (n) => ["No", "One", "Two", "Three", "Four", "Five", "Six", "Seven", "Eight"][n] || String(n);

/** The rows of a table with a tick inside the chosen stretch of time. */
function within(table, from, to) {
  const out = [];
  for (let k = 0; k < table.rows; k++) if (table.tick[k] >= from && table.tick[k] <= to) out.push(k);
  return out;
}

const livesIn = (l, from, to) => Array.from({ length: l.rows }, (_, k) => k).filter((k) => l.born[k] <= to && (l.died[k] < 0 || l.died[k] >= from));

function weather(record, theme) {
  const d = record.days, out = [], every = record.about.rhythm.days;
  for (let k = 0; k < d.rows; k++) {
    if (d.storm[k]) out.push({ from: d.tick[k], to: d.tick[k] + every, colour: css(rgb(theme.series[0]), 0.09) });
    if (d.drought[k]) out.push({ from: d.tick[k], to: d.tick[k] + every, colour: css(rgb(theme.series[3]), 0.13) });
  }
  return out;
}

const changes = (record, from, to) => {
  const t = record.truths;
  return Array.from({ length: t.rows }, (_, k) => k).filter((k) => k && t.tick[k] >= from && t.tick[k] <= to).map((k) => ({ x: t.tick[k], name: "a fact changes" }));
};

/** At most about n evenly spread members of a list. */
const thin = (list, n) => (list.length <= n ? list : list.filter((_, k) => k % Math.ceil(list.length / n) === 0));

function islandOf(record) {
  return (record.island ||= new Island({ width: record.about.width, height: record.about.height, level: record.land.level, kind: record.land.kind, warmth: record.land.warmth }));
}

export const LAYERS = {
  live: "Where they spend their time", die: "Where they die", eat: "Where they eat", born: "Where children are born", learn: "Where they copy others",
  surprise: "Where they are surprised", value: "Where they think life is good",
};

function heat(record, what, from, to) {
  const { width: w, height: h } = record.about, sum = new Float32Array(w * h), n = new Float32Array(w * h), m = record.moments, e = record.events;
  const add = (x, y, v) => {
    const t = Math.min(h - 1, sums.tile(y) | 0) * w + Math.min(w - 1, sums.tile(x) | 0);
    sum[t] += v;
    n[t]++;
  };
  if (what === "die" || what === "eat" || what === "born") {
    const kind = { born: 0, die: 1, eat: 2 }[what];
    for (let k = 0; k < e.rows; k++) if (e.kind[k] === kind && e.tick[k] >= from && e.tick[k] <= to) add(e.x[k], e.y[k], 1);
  } else
    for (let k = 0; k < m.rows; k++) {
      if (m.tick[k] < from || m.tick[k] > to) continue;
      add(m.x[k], m.y[k], what === "live" ? 1 : what === "learn" ? +(m.teacher[k] >= 0) : what === "surprise" ? m.surprise[k] : m.value[k]);
    }
  const average = what === "surprise" || what === "value";
  // Soften over the neighbours, so that a place counts and not a single tile.
  const a = new Float32Array(w * h), b = new Float32Array(w * h);
  for (let t = 0; t < w * h; t++) {
    if (!n[t]) continue;
    const x = t % w, y = (t / w) | 0;
    for (let dy = -2; dy <= 2; dy++)
      for (let dx = -2; dx <= 2; dx++) {
        const q = 1 / (1 + dx * dx + dy * dy), nx = x + dx, ny = y + dy;
        if (nx < 0 || ny < 0 || nx >= w || ny >= h) continue;
        a[ny * w + nx] += q * sum[t];
        b[ny * w + nx] += q * n[t];
      }
  }
  const out = new Float32Array(w * h);
  for (let t = 0; t < w * h; t++) out[t] = average ? (b[t] > 1.5 ? a[t] / b[t] : NaN) : a[t];
  return { out, count: n.reduce((s, v) => s + v, 0), total: sum.reduce((s, v) => s + v, 0) };
}

/** How strongly each tile shows a layer, from 0 to 1, or NaN where nothing is known. */
function strength(out, average) {
  const values = [...out].filter(Number.isFinite).sort((a, b) => a - b), high = values[Math.min(values.length - 1, (values.length * 0.985) | 0)] || 1;
  if (!average) return (t) => clamp(out[t] / high);
  // An average can sit far from zero with little between the best place and the worst, so places are ranked.
  const rank = new Map(values.map((v, k) => [v, k / Math.max(1, values.length - 1)]));
  return (t) => rank.get(out[t]) ?? NaN;
}

const isAverage = (what) => what === "surprise" || what === "value";

/** The colour of each tile under a heatmap. */
export function heatOn(record, what, from, to, theme) {
  const isl = islandOf(record), k = strength(heat(record, what, from, to).out, isAverage(what)), ramp = chart.shade(theme), grey = theme.dark ? [44, 62, 70] : [222, 228, 226];
  return (t) => {
    const base = mix(grey, isl.kind[t] === FRESH ? rgb("#7fc4d6") : grey, 0.8), up = mix(base, [255, 255, 255], (isl.level[t] / isl.top) * 0.25), v = k(t) || 0;
    return v > 0.02 ? mix(up, ramp(0.18 + 0.82 * v), Math.min(1, 0.35 + v * 1.2)) : up;
  };
}

const TERRAINS = ["sea", "fresh water", "sand", "grass", "forest", "marsh", "rock", "snow"];

export const QUESTIONS = [
  {
    id: "where", title: "Where does life happen?", choices: { layer: LAYERS },
    answer(record, { from, to, choice, theme }) {
      const what = choice.layer, isl = islandOf(record), { out, count, total } = heat(record, what, from, to), paint = heatOn(record, what, from, to, theme);
      const share = new Float32Array(8), land = new Float32Array(8);
      for (let t = 0; t < out.length; t++) if (Number.isFinite(out[t])) (share[isl.kind[t]] += out[t]), land[isl.kind[t]]++;
      const all = share.reduce((s, v) => s + v, 0) || 1, average = isAverage(what);
      const rank = [...share].map((v, k) => [average ? v / (land[k] || 1) : v / all, k]).filter(([, k]) => land[k] > 20).sort((a, b) => b[0] - a[0]);
      const top = rank[0] || [0, 3], verb = { live: "of their time is spent", die: "of deaths happen", eat: "of meals are eaten", born: "of births happen", learn: "of the copying happens" }[what];
      const say = !count ? "Nothing of this kind was recorded in this stretch of time." : average
        ? `${what === "value" ? "Life looks best to them" : "Most surprises come"} on ${TERRAINS[top[1]]}, and ${what === "value" ? "worst" : "fewest"} on ${TERRAINS[rank[rank.length - 1][1]]}.`
        : `${percent(top[0])} ${verb} on ${TERRAINS[top[1]]}${rank[1] ? `, and ${percent(rank[1][0])} on ${TERRAINS[rank[1][1]]}` : ""}.`;
      return {
        say, small: `${number(average ? count : total)} ${{ live: "moments", die: "deaths", eat: "meals", born: "births", learn: "moments of copying", surprise: "moments", value: "moments" }[what]} counted, softened over two tiles.${average ? " The colour ranks the places from least to most." : ""}`,
        charts: [{
          title: LAYERS[what], high: 420, wide: true,
          draw(g, w, h) {
            const [l, t0, r, b] = isl.shores(1), size = Math.min((w * 0.97) / (r - l), (h - 44) / (b - t0)), ox = w / 2 - ((l + r) / 2) * size, oy = (h - 30) / 2 - ((t0 + b) / 2) * size;
            g.save();
            g.translate(ox, oy);
            const ramp = chart.shade(theme);
            isl.backToFront((t) => isl.kind[t] !== SEA && isl.tile(g, t, size, {}, paint(t)));
            g.restore();
            chart.key(g, w / 2 - 80, h - 26, 160, (t) => ramp(0.18 + 0.82 * t), average ? "less" : "none", average ? "more" : "most", theme);
            return (px, py) => {
              let best;
              isl.backToFront((t) => {
                if (isl.kind[t] === SEA) return;
                const [x, y] = isl.place((t % isl.width) + 0.5, ((t / isl.width) | 0) + 0.5, isl.ground(t), size);
                if (Math.abs(x + ox - px) / size + (2 * Math.abs(y + oy - py)) / size < 0.6) best = t;
              });
              if (best !== undefined) return { x: px, y: py, lines: [TERRAINS[isl.kind[best]], Number.isFinite(out[best]) ? number(out[best]) : "nobody was here"] };
            };
          },
        }],
      };
    },
  },
  {
    id: "know", title: "What do they know, and since when?", choices: { about: { plants: "About plants", animals: "About animals" } },
    answer(record, { from, to, choice, theme }) {
      const plants = choice.about === "plants", now = (k) => (plants ? k.plants : k.animals), born = (k) => (plants ? k.born : k.bornAnimals);
      const seen = sums.knowledge(record).filter((k) => k.tick >= from && k.tick <= to), by = sums.groups(seen, (k) => k.tick), x = by.map((g) => g[0]);
      const line = (f) => by.map(([, g]) => sums.around(g.map(f)));
      const a = line(now), b = line(born), last = by.length ? by[by.length - 1][1] : [], truth = sums.truthAt(record, to);
      const aged = sums.groups(seen, (k) => Math.min(40, Math.floor(k.age / LIFE_YEAR / 5) * 5)).filter(([, g]) => g.length >= 12), gain = aged.map(([, g]) => sums.around(g.map((k) => now(k) - born(k))));
      const end = sums.around(last.map(now)), start = sums.around(last.map(born));
      const opinion = (field, looks) => looks.map((k) => sums.mean(last.map((s) => (field === "now" ? record.beliefs.opinion[s.at * 12 + k] : record.lives.instinct[s.row * 12 + k]))));
      const looks = plants ? [...Array(8).keys()].sort((p, q) => order(truth.nature[p]) - order(truth.nature[q])) : [8, 9, 10, 11].sort((p, q) => truth.kindOf[p - 8] - truth.kindOf[q - 8]);
      const more = end.mean - start.mean, sure = end.low > start.high;
      const say = !seen.length ? "No beliefs were recorded in this stretch of time."
        : plants
          ? sure ? `They were born knowing next to nothing about these plants (${signed(start.mean)}) and have learned to tell food from poison (${signed(end.mean)}).`
            : `They tell food from poison no better than they did at birth: ${signed(end.mean)} now, ${signed(start.mean)} then.`
          : sure ? `They shun hunters more than they did at birth: ${signed(end.mean)} now, ${signed(start.mean)} then.` : `They have not learned to tell hunters from grazers: ${signed(end.mean)} now, ${signed(start.mean)} at birth.`;
      const colours = [theme.series[0], theme.series[1]];
      const matrix = looks.map((k) => [opinion("born", [k])[0], opinion("now", [k])[0]]), top = Math.max(0.05, ...matrix.flat().map(Math.abs));
      return {
        say, small: plants ? "Knowledge is how much likelier they are to eat a plant that feeds than one that poisons, asked in the same made-up scene each time. 0 is knowing nothing, 1 is perfect." : "Knowledge is how much more they step away from animals that bite than from ones that do not, asked in the same made-up scene each time.",
        charts: [
          { title: "What they know, over time", high: 230, draw: (g, w, h) => chart.lines(g, w, h, theme, { x, xWords: day, marks: changes(record, from, to), series: [
            { name: "now", colour: colours[0], y: a.map((v) => v.mean), low: a.map((v) => v.low), high: a.map((v) => v.high) },
            { name: "at birth", colour: colours[1], y: b.map((v) => v.mean), low: b.map((v) => v.low), high: b.map((v) => v.high) }] }) },
          { title: "What a life adds, by age", high: 210, draw: (g, w, h) => chart.lines(g, w, h, theme, { x: aged.map((v) => v[0]), xName: "Age in years", yName: "Learned since birth", reference: { y: 0, name: "nothing learned" },
            series: [{ name: "learned", colour: colours[0], y: gain.map((v) => v.mean), low: gain.map((v) => v.low), high: gain.map((v) => v.high) }] }) },
          { title: plants ? "Would they eat it?" : "Would they step away?", high: 40 + looks.length * 27, draw: (g, w, h) => chart.grid(g, w, h, theme, {
            rows: looks.map((k) => (plants ? `${PLANTS[k]} (${NATURES[truth.nature[k]]})` : ANIMALS[truth.kindOf[k - 8]])), columns: ["At birth", "Now"], cells: matrix,
            words: plants ? percent : signed, paint: (v) => (plants ? along(theme.ramp, v / top) : diverge(theme, v / top)) }) },
        ],
      };
    },
  },
  {
    id: "how", title: "How did they come to know it?",
    answer(record, { from, to, theme }) {
      const l = record.lives, rows = livesIn(l, from, to).filter((k) => (l.died[k] < 0 ? record.about.ended : l.died[k]) - l.born[k] >= 200);
      const lives = rows.map((k) => {
        const truth = sums.truthAt(record, l.died[k] < 0 ? to : l.died[k]);
        let tried = 0;
        for (let p = 0; p < 8; p++) tried += l.bites[k * 8 + p] > 0;
        return { tried, copied: l.lessons[k], gain: sums.judge(l.opinion, k * 12, truth)[0] - sums.judge(l.instinct, k * 12, truth)[0], born: sums.judge(l.instinct, k * 12, truth)[0] };
      });
      const copies = lives.map((v) => v.copied).sort((a, b) => a - b), middle = copies[copies.length >> 1] || 0, tryBins = [[0, 2], [3, 4], [5, 6], [7, 8]];
      const cells = [false, true].map((much) => tryBins.map(([a, b]) => lives.filter((v) => v.copied > middle === much && v.tried >= a && v.tried <= b)));
      const values = cells.map((r) => r.map((c) => (c.length >= 5 ? sums.mean(c.map((v) => v.gain)) : null))), top = Math.max(0.05, ...values.flat().filter((v) => v !== null).map(Math.abs));
      const byTrying = sums.linked(lives.map((v) => v.tried), lives.map((v) => v.gain)), byCopying = sums.linked(lives.map((v) => v.copied), lives.map((v) => v.gain)), genes = sums.around(lives.map((v) => v.born)), gained = sums.around(lives.map((v) => v.gain));
      const say = lives.length < 20 ? "Too few long lives in this stretch of time to tell."
        : `Life taught them ${signed(gained.mean)}, their genes ${signed(genes.mean)}. ${byTrying.low > 0 ? "Those who tasted more kinds of plant learned more" : "Tasting more kinds of plant made no clear difference"}, and ${byCopying.low > 0 ? "so did those who copied others more" : "copying others more made no clear difference"}.`;
      return {
        say, small: `${number(lives.length)} lives of at least 200 ticks. These are links, not proof of cause: the experiments switch copying off to test it.`,
        charts: [
          { title: "Where the knowledge comes from", high: 96, draw: (g, w, h) => chart.bars(g, w, h, theme, { rows: [{ name: "Born with it", value: genes.mean, low: genes.low, high: genes.high, colour: theme.series[1] }, { name: "Learned in life", value: gained.mean, low: gained.low, high: gained.high, colour: theme.series[0] }], words: signed }) },
          { title: "Learned, by tasting and by copying", high: 128, draw: (g, w, h) => chart.grid(g, w, h, theme, { rows: ["Copied little", "Copied much"], columns: tryBins.map(([a, b]) => `${a} to ${b}`), columnName: "Kinds of plant tasted", cells: values, words: signed, paint: (v) => diverge(theme, v / top), note: (j, k) => `${cells[j][k].length} lives` }) },
          { title: "How closely each goes with learning", high: 96, draw: (g, w, h) => chart.bars(g, w, h, theme, { rows: [{ name: "Tasting", ...byTrying }, { name: "Copying", ...byCopying }], range: [-0.4, 1], words: signed, xName: "Correlation, -1 to 1" }) },
        ],
      };
    },
  },
  {
    id: "space", title: "How do families drift apart?", choices: { of: { body: "By their bodies", character: "By their character", both: "By both" } }, turns: true,
    answer(record, { from, to, choice, theme, turn }) {
      const l = record.lives, rows = thin(livesIn(l, from, to), 900), use = choice.of;
      const names = [...(use !== "character" ? GENES.slice(0, 7) : []), ...(use !== "body" ? TEMPER : [])];
      const table = rows.map((k) => [...(use !== "character" ? l.genes.subarray(k * 11, k * 11 + 7) : []), ...(use !== "body" ? [...l.temper.subarray(k * TEMPERS, (k + 1) * TEMPERS)].map((v) => Math.log(Math.max(1e-6, v))) : [])]);
      const space = sums.directions(table, names), big = sums.families(record, from, to, 3), colour = (line) => (big.includes(line) ? theme.series[big.indexOf(line)] : theme.rest);
      const spread = (line) => {
        const own = rows.map((k, j) => [k, j]).filter(([k]) => l.line[k] === line).map(([, j]) => space.at[j]);
        return own.length ? [0, 1, 2].map((c) => sums.mean(own.map((p) => p[c]))) : [0, 0, 0];
      };
      const gap = big.length > 1 ? Math.hypot(...spread(big[0]).map((v, c) => v - spread(big[1])[c])) : 0, share = space.axes.reduce((s, a) => s + a.share, 0);
      return {
        say: big.length < 2 ? "Only one family is left in this stretch of time." : gap > 0.45 ? "The two largest families have grown clearly apart." : gap > 0.2 ? "The two largest families differ, but still overlap." : "The largest families are still mixed together.",
        small: `Each dot is one life. The three directions along which ${names.length} genes differ most hold ${percent(share)} of all differences; each is named after the two genes that count most in it.`,
        legend: [...big.map((line, k) => [theme.series[k], `Family ${line}`]), [theme.rest, "All others"]],
        charts: [{ title: "Drag to turn", high: 400, wide: true, turns: true, draw: (g, w, h, t) => chart.cloud(g, w, h, theme, { turn: t || turn, names: space.axes.map((a) => a.name),
          points: rows.map((k, j) => ({ at: space.at[j], colour: colour(l.line[k]), size: big.includes(l.line[k]) ? 4.5 : 3, pick: l.uid[k], lines: [`Forager ${l.uid[k]}`, `Family ${l.line[k]}, generation ${l.generation[k]}`, `${l.children[k]} children`] })) }) }],
      };
    },
  },
  {
    id: "favour", title: "What does selection favour?", turns: true,
    choices: { across: Object.fromEntries([...GENES.slice(0, 7), ...TEMPER].map((n, k) => [k, n])), along: Object.fromEntries([...GENES.slice(0, 7), ...TEMPER].map((n, k) => [k, n])), measure: { children: "Children", age: "Length of life" } },
    start: { across: 4, along: 2, measure: "children" },
    answer(record, { from, to, choice, theme, turn }) {
      const l = record.lives, names = [...GENES.slice(0, 7), ...TEMPER], rows = livesIn(l, from, to).filter((k) => l.died[k] >= 0);
      const gene = (k, n) => (n < 7 ? l.genes[k * 11 + n] : Math.log(Math.max(1e-6, l.temper[k * TEMPERS + n - 7]))), reward = (k) => (choice.measure === "children" ? l.children[k] : l.died[k] - l.born[k]);
      const out = rows.map(reward), all = names.map((name, n) => ({ name, n, ...sums.linked(rows.map((k) => gene(k, n)), out) })).filter((v) => Number.isFinite(v.value)).sort((a, b) => Math.abs(b.value) - Math.abs(a.value));
      const clear = all.filter((v) => v.low > 0 || v.high < 0), a = +choice.across, b = +choice.along, size = 9;
      const span = (n) => {
        const v = rows.map((k) => gene(k, n)).sort((x, y) => x - y);
        return [v[(v.length * 0.03) | 0], v[Math.min(v.length - 1, (v.length * 0.97) | 0)]];
      };
      const [a0, a1] = span(a), [b0, b1] = span(b), values = [], heights = [];
      for (let j = 0; j < size; j++) {
        values.push([]);
        for (let k = 0; k < size; k++) {
          // Every life counts, those with similar genes the most.
          const x = a0 + ((a1 - a0) * k) / (size - 1), y = b0 + ((b1 - b0) * j) / (size - 1);
          let s = 0, n = 0;
          rows.forEach((r, i) => {
            const q = Math.exp(-(((gene(r, a) - x) / (a1 - a0 || 1)) ** 2 + ((gene(r, b) - y) / (b1 - b0 || 1)) ** 2) * 28);
            s += q * out[i];
            n += q;
          });
          values[j].push(n > 2.5 ? s / n : NaN);
        }
      }
      const flat = values.flat().filter(Number.isFinite), low = Math.min(...flat), high = Math.max(...flat), scaled = (v) => (v - low) / (high - low || 1);
      for (const r of values) heights.push(r.map((v) => (Number.isFinite(v) ? scaled(v) * 1.7 - 0.85 : null)));
      const unit = choice.measure === "children" ? "children" : "ticks";
      const say = rows.length < 40 ? "Too few finished lives in this stretch of time to tell."
        : clear.length ? `${clear[0].name} counts most: ${clear[0].value > 0 ? "more" : "less"} of it goes with ${choice.measure === "children" ? "more children" : "a longer life"}. ${clear.length > 1 ? `${word(clear.length - 1)} other${clear.length > 2 ? "s stand" : " stands"} out from chance.` : "Nothing else stands out from chance."}`
          : "No gene stands out from chance in this stretch of time.";
      return {
        say, small: `${number(rows.length)} finished lives. With ${names.length} genes tested at 95%, about one would stand out by luck alone.`,
        charts: [
          { title: `${choice.measure === "children" ? "Children" : "Length of life"}, over two genes. Drag to turn`, high: 360, wide: true, turns: true, draw: (g, w, h, t) => (flat.length ? chart.surface(g, w, h, theme, { z: heights, values, turn: t || turn, names: [names[a], names[b], choice.measure === "children" ? "Children" : "Life"], paint: (v) => along(theme.ramp, 0.12 + 0.88 * scaled(v)), note: (j, k, v) => [`${number(v)} ${unit}`, `${names[a]} step ${k + 1}, ${names[b]} step ${j + 1} of ${size - 1}`] }) : undefined) },
          { title: "Every gene, by how closely it goes with it", high: 30 + 12 * 24, draw: (g, w, h) => chart.bars(g, w, h, theme, { rows: all.slice(0, 12).map((v) => ({ ...v, colour: v.low > 0 || v.high < 0 ? theme.series[0] : theme.rest })), words: signed, xName: "Correlation, with its 95% range" }) },
        ],
      };
    },
  },
  {
    id: "families", title: "Which families rise, and which end?",
    answer(record, { from, to, theme }) {
      const l = record.lives, big = sums.families(record, from, to, 6), steps = 90, x = Array.from({ length: steps }, (_, k) => from + ((to - from) * k) / (steps - 1));
      const alive = (k, t) => l.born[k] <= t && (l.died[k] < 0 || l.died[k] > t), size = big.map(() => new Array(steps).fill(0)), rest = new Array(steps).fill(0);
      const lines = x.map(() => new Set());
      for (let k = 0; k < l.rows; k++) {
        const b = big.indexOf(l.line[k]);
        for (let j = 0; j < steps; j++) if (alive(k, x[j])) (b < 0 ? rest : size[b])[j]++, lines[j].add(l.line[k]);
      }
      const total = x.map((_, j) => rest[j] + size.reduce((s, v) => s + v[j], 0)), first = big.length ? size[0][steps - 1] / (total[steps - 1] || 1) : 0;
      const oldest = big[0], members = Array.from({ length: l.rows }, (_, k) => k).filter((k) => l.line[k] === oldest);
      return {
        say: `${lines[0].size} families at the start, ${lines[steps - 1].size} at the end. The largest now holds ${percent(first)} of everyone.`, small: "A family is everyone who descends from one founder through their mothers.",
        charts: [
          { title: "Foragers alive, by family", high: 250, draw: (g, w, h) => chart.layers(g, w, h, theme, { x, xWords: day, layers: [...big.map((line, k) => ({ name: `Family ${line}`, colour: theme.series[k], y: size[k] })), { name: "All others", colour: theme.rest, y: rest }] }) },
          { title: "Families left", high: 170, draw: (g, w, h) => chart.lines(g, w, h, theme, { x, xWords: day, series: [{ name: "families", colour: theme.series[0], y: lines.map((s) => s.size) }] }) },
          ...(members.length > 1 ? [{ title: `The tree of family ${oldest}`, high: Math.min(420, 60 + members.length * 5), wide: true, draw: (g, w, h) => tree(g, w, h, theme, record, thinTree(record, members), from, to) }] : []),
        ],
      };
    },
  },
  {
    id: "death", title: "What do they die of, and when?",
    answer(record, { from, to, theme }) {
      const l = record.lives, dead = Array.from({ length: l.rows }, (_, k) => k).filter((k) => l.died[k] >= from && l.died[k] >= 0 && l.died[k] <= to), count = new Array(10).fill(0);
      dead.forEach((k) => count[l.cause[k]]++);
      const rank = count.map((n, k) => [n, k]).filter(([n]) => n).sort((a, b) => b[0] - a[0]), curve = sums.survival(record, livesIn(l, from, to));
      const half = curve.x[curve.y.findIndex((v) => v <= 0.5)];
      const near = curve.x.map((v, k) => [v / LIFE_YEAR, curve.y[k]]), slim = thin(near, 240);
      return {
        say: dead.length ? `${percent(rank[0][0] / dead.length)} die of ${DEATHS[rank[0][1]]}${rank[1] ? `, ${percent(rank[1][0] / dead.length)} of ${DEATHS[rank[1][1]]}` : ""}. ${half ? `Half are gone by age ${Math.round(half / LIFE_YEAR)}.` : "More than half are still alive."}` : "Nobody died in this stretch of time.",
        small: `${number(dead.length)} deaths. The curve also counts lives that have not ended, for as long as they were seen.`,
        charts: [
          { title: "Causes of death", high: 20 + rank.length * 27, draw: (g, w, h) => chart.bars(g, w, h, theme, { rows: rank.map(([n, k]) => ({ name: DEATHS[k][0].toUpperCase() + DEATHS[k].slice(1), value: n, note: percent(n / dead.length) + " of deaths" })) }) },
          { title: "Share still alive at each age", high: 230, draw: (g, w, h) => chart.lines(g, w, h, theme, { x: slim.map((p) => p[0]), y: [0, 1], yWords: percent, yTicks: [0, 0.25, 0.5, 0.75, 1], xName: "Age in years", series: [{ name: "alive", colour: theme.series[0], y: slim.map((p) => p[1]) }] }) },
        ],
      };
    },
  },
  {
    id: "island", title: "How does the island hold up?",
    answer(record, { from, to, theme }) {
      const d = record.days, rows = within(d, from, to), x = rows.map((k) => d.tick[k]), spans = weather(record, theme).filter((s) => s.from >= from && s.to <= to);
      const get = (name) => rows.map((k) => d[name][k]), animals = (kind) => rows.map((k) => d.animals[k * 4 + kind]), people = get("population"), plants = get("plants");
      const swing = (v) => (Math.max(...v) - Math.min(...v)) / (sums.mean(v) || 1), hunters = rows.map((_, j) => animals(0)[j] + animals(1)[j]), grazers = animals(2);
      const last = people[people.length - 1], first = people[0];
      return {
        say: last === 0 ? "They died out." : `${number(first)} foragers became ${number(last)}. ${swing(people.slice(people.length >> 2)) < 0.3 ? "Their number held steady" : "Their number swung widely"}${plants.length > 3 && sums.correlation(people.slice(1), plants.slice(0, -1)) < -0.3 ? ", and plants thinned out as they grew" : ""}.`,
        small: "Blue shading marks storms, yellow marks droughts.",
        charts: [
          { title: "Foragers", high: 170, draw: (g, w, h) => chart.lines(g, w, h, theme, { x, xWords: day, spans, series: [{ name: "foragers", colour: theme.series[0], y: people }] }) },
          { title: "Animals", high: 170, draw: (g, w, h) => chart.lines(g, w, h, theme, { x, xWords: day, spans, series: [{ name: "hunters", colour: theme.series[1], y: hunters }, { name: "grazers", colour: theme.series[2], y: grazers }] }) },
          { title: "Food growing, in full-grown plants", high: 170, draw: (g, w, h) => chart.lines(g, w, h, theme, { x, xWords: day, spans, series: [{ name: "plants", colour: theme.series[2], y: plants }] }) },
          { title: "What they spend their time on", high: 230, draw: (g, w, h) => chart.layers(g, w, h, theme, { x, xWords: day, layers: doing(d, rows).map((s, k) => ({ ...s, colour: k < 7 ? theme.series[k] : theme.rest })) }) },
        ],
      };
    },
  },
  {
    id: "wants", title: "What does evolution make them want?",
    answer(record, { from, to, theme }) {
      const d = record.days, rows = within(d, from, to), x = rows.map((k) => d.tick[k]), at = (k, n) => d.temper[k * TEMPERS + n], n = rows.length;
      const change = TEMPER.map((name, t) => ({ name, t, value: n ? Math.log2(Math.max(1e-6, at(rows[n - 1], t)) / Math.max(1e-6, at(rows[0], t))) : 0 })).sort((a, b) => Math.abs(b.value) - Math.abs(a.value)), most = change[0];
      const times = (v) => (v > 1 ? `${(2 ** v).toFixed(1)}x` : `${v >= 0 ? "+" : ""}${Math.round((2 ** v - 1) * 100)}%`);
      return {
        say: !n || Math.abs(most.value) < 0.15 ? "Their character has hardly changed in this stretch of time." : `${most.name} changed most: ${most.value > 1 ? `it is now ${times(most.value)} what it was` : times(most.value)}.`,
        small: "Averages over everyone alive. Genes set these at birth; nothing in life changes them. Drift alone also moves averages, more so in small populations.",
        charts: [
          { title: "Change since the start", high: 30 + TEMPERS * 22, draw: (g, w, h) => chart.bars(g, w, h, theme, { rows: change.map((c) => ({ ...c, colour: c.value >= 0 ? theme.series[0] : theme.series[1] })), words: times, xName: "On a scale of doublings" }) },
          { title: "What weighs on them", high: 230, draw: (g, w, h) => chart.lines(g, w, h, theme, { x, xWords: day, series: [0, 1, 3, 6].map((t, k) => ({ name: TEMPER[t], colour: theme.series[k], y: rows.map((r) => at(r, t)) })) }) },
        ],
      };
    },
  },
];

function order(nature) {
  return [1, 0, 2, 3, 7, 4, 6, 5].indexOf(nature);
}

function doing(d, rows) {
  const kinds = [["Walking", 1, 8], ["Eating", 9, 9], ["Resting", 0, 0], ["Drinking", 10, 10], ["Calling", 21, 23], ["Hitting", 14, 14], ["Carrying and giving", 11, 13], ["Making things", 15, 20]];
  return kinds.map(([name, a, b]) => ({
    name, y: rows.map((r) => {
      let s = 0, all = 0;
      for (let k = 0; k < ACTIONS.length; k++) (all += d.actions[r * 24 + k]), (s += k >= a && k <= b ? d.actions[r * 24 + k] : 0);
      return all ? s / all : 0;
    }),
  }));
}

/** Keeps a tree readable: everyone with children, and the latest without. */
function thinTree(record, members) {
  const l = record.lives, parents = members.filter((k) => l.children[k] > 0);
  return (parents.length > 4 ? parents : members).slice(-90);
}

/** Lives as lines through time, each hanging from its mother. */
function tree(g, w, h, theme, record, members, from, to) {
  const l = record.lives, row = new Map(), kids = new Map(), uid = new Set(members.map((k) => l.uid[k])), roots = [];
  for (const k of members) uid.has(l.mother[k]) ? kids.set(l.mother[k], [...(kids.get(l.mother[k]) || []), k]) : roots.push(k);
  let n = 0;
  const place = (k) => {
    row.set(k, n++);
    (kids.get(l.uid[k]) || []).forEach(place);
  };
  roots.forEach(place);
  const start = Math.min(...members.map((k) => l.born[k])), X = (t) => 8 + ((t - start) / (record.about.ended - start || 1)) * (w - 16), Y = (k) => 10 + ((row.get(k) + 0.5) / n) * (h - 34), by = sums.lifeOf(record);
  g.lineWidth = 1;
  g.strokeStyle = theme.rest;
  g.beginPath();
  for (const k of members) {
    const m = by.get(l.mother[k]);
    if (row.has(m)) g.moveTo(X(l.born[k]), Y(m)), g.lineTo(X(l.born[k]), Y(k));
  }
  g.stroke();
  const best = Math.max(1, ...members.map((k) => l.children[k]));
  for (const k of members) {
    g.strokeStyle = css(along(theme.ramp, 0.25 + (0.75 * l.children[k]) / best));
    g.lineWidth = Math.min(4, Math.max(1.5, (h / n) * 0.6));
    g.lineCap = "round";
    g.beginPath();
    g.moveTo(X(l.born[k]), Y(k));
    g.lineTo(Math.max(X(l.born[k]) + 1, X(l.died[k] < 0 ? record.about.ended : l.died[k])), Y(k));
    g.stroke();
  }
  chart.ticks(start, record.about.ended, 4).forEach((t) => chart.write(g, day(t), clamp(X(t), 22, w - 22), h - 4, { colour: theme.soft, align: "center" }));
  return (px, py) => {
    const k = members.find((m) => Math.abs(Y(m) - py) < 5 && px >= X(l.born[m]) - 4 && px <= X(l.died[m] < 0 ? record.about.ended : l.died[m]) + 4);
    if (k !== undefined) return { x: px, y: Y(k), pick: l.uid[k], lines: [`Forager ${l.uid[k]}`, `Generation ${l.generation[k]}, ${l.children[k]} children`, l.died[k] < 0 ? "alive" : `died of ${DEATHS[l.cause[k]]}`] };
  };
}
