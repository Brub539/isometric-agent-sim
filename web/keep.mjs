// keep.mjs WASM OUT [SEED DAYS]: lives an island until its village stands, and keeps it with all that its people know,
// for the page to open on. Beside it goes what became of the same island where nobody had learned anything.
// The engine has to be the very one that the page is packed with.

import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { Beside } from "./src/beside.js";
import { Door } from "./src/engine.js";
import { DAY } from "./src/names.js";
import { Hours } from "./src/hours.js";
import { Lives } from "./src/lives.js";
import { bundled, printOf, squeeze } from "./src/squeeze.js";
import { WANTS } from "./src/world.js";

const [wasmFile, out, seed = "1", days = "3.15"] = process.argv.slice(2);
const ISLAND = { size: 128, people: 182, seed: +seed }; // as in main.js
const LOOKS = 4; // ticks between two looks at what people are at
const LEAST = 1024; // bytes: smaller pieces that were given back are not worth wiping

const web = dirname(fileURLToPath(import.meta.url));
const wasm = readFileSync(wasmFile);
const school = readFileSync(join(web, "data/school.bin"));
const numbers = new Float32Array(school.buffer.slice(school.byteOffset, school.byteOffset + school.length));
const until = Math.round(+days * DAY);

const door = await Door.load(wasm);
const genes = door.calls.genes_each();
const brain = numbers.slice(1 + numbers[0] + (numbers[0] - 1) * genes, 1 + numbers[0] + numbers[0] * genes);
const alive = () => door.find("agents.energy").filter((e) => e > 0).length;
door.begin({ ...ISLAND, untrained: 0 }, brain);
const landed = alive();
const [hours, lives] = [new Hours(), new Lives()];
const EVENT = 4; // numbers
const look = () => {
  const now = { tick: door.find("tick")[0], aim: door.find("agents.goal") };
  for (const name of ["energy", "age", "asleep", "trade", "uid", "mother", "father", "mate", "village", "died"]) now[name] = door.find(`agents.${name}`);
  const told = door.ask("events") ?? [];
  lives.hear(now, Array.from({ length: told.length / EVENT }, (_, k) => told.slice(EVENT * k, EVENT * (k + 1))));
  return now;
};
look();
for (let tick = 0; tick < until; tick += LOOKS) {
  door.tick(Math.min(LOOKS, until - tick));
  const now = look();
  if (tick >= until - DAY) hours.hear(now);
}
const after = alive();

// Wipes what the engine has no use for: first what it can work out again, then all that it has given back.
door.ask("events");
door.calls.tidy();
const { memory, take, give_back } = door.calls;
const borrowed = [];
for (let size = 1 << 20; size >= LEAST; size >>= 1) {
  const pages = memory.buffer.byteLength;
  while (memory.buffer.byteLength === pages) {
    const at = take(size);
    new Uint8Array(memory.buffer, at, size).fill(0);
    borrowed.push([at, size]);
  }
}
for (const [at, size] of borrowed) give_back(at, size);
const { words, ...rows } = squeeze(new Uint32Array(memory.buffer));

// The same people on the same island, but nobody ever learned: only what it looks like is kept.
const other = await Beside.open(wasm, WANTS, (why) => console.error(why));
await other.begin({ ...ISLAND, untrained: 2 }, brain);
await other.change({ live: { ticks: until, longest: Infinity, whole: true } });
const { tick, lists, answers } = other.seen;
const left = lists["agents.energy"].filter((e) => e > 0).length;
const named = (kind, all) => Object.fromEntries(Object.entries(all).flatMap(([name, list]) => (list ? [[`${kind}:${name}`, list]] : [])));

const about = { engine: printOf(wasm), seed: +seed, tick, landed, after, left, words };
writeFileSync(out, bundled(about, { ...rows, hours: hours.counts, lives: lives.numbers, ...named("list", lists), ...named("call", answers) }));
console.log(JSON.stringify(about));
process.exit(0);
