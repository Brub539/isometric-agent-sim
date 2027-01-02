// What shows from when on, so that nobody meets everything at once. Whoever plays gets one new thing at a time, whoever only
// watches has everything from the start. A part of the page without a row here shows to those who watch only.

/** By name: from which place of the path on, and which parts of the page it is. The places are those of home.js, from 1. */
export const APPEARS = {
  praise: [1],
  blame: [1],
  clock: [1, "#time"],
  person: [1],
  goal: [1],
  moments: [1],
  seen: [1],
  pace: [1, "#pace"],
  lives: [2, "#life", "#ways", "#from"],
  family: [2, "#bar", '#bar [value=""]', '#bar [value="family"]'],
  trades: [3, "#who .sign"],
  day: [3, '#bar [value="day"]'],
  skills: [3, '#bar [value="more"]', '#all [value="skills"]'],
  map: [4, "#map"],
  news: [5, "#news", '#all [value="story"]'],
  guess: [5],
  minds: [6, "#mind"],
};
/** What waits for its moment besides. */
const WAITS = new Set(["praise", "blame", "clock", "pace"]);
/** What only those have who watch. */
const WATCHING = ['#all [value="learning"]', '#all [value="build"]', '#all [value="world"]', '#all [value="seen"]', "#house .acts", "#ask", "#opening", "#legend"];

export class Appears {
  /** `place`: how far somebody has come who plays, or Infinity for those who watch. */
  constructor(place = Infinity) {
    this.met = new Set();
    this.at(place);
  }

  /** Something named in the table is there by now: its place has been reached, and where it waits for its moment, that has come. */
  has(name) {
    const from = APPEARS[name]?.[0];
    return this.place > from || (this.place === from && (!WAITS.has(name) || this.met.has(name)));
  }

  /** The moment of something has come, in the place where it belongs. */
  meet(name) {
    if (this.met.has(name)) return;
    this.met.add(name);
    this.show();
  }

  at(place = Infinity) {
    this.place = place;
    this.show();
  }

  /** Hides what is for later. Everything else goes by its own rules. */
  show() {
    const late = Object.entries(APPEARS).flatMap(([name, [, ...parts]]) => (this.has(name) ? [] : parts));
    if (this.place !== Infinity) late.push(...WATCHING);
    document.getElementById("late").textContent = late.length ? `:is(${late.join(", ")}) { display: none !important; }` : "";
  }
}
