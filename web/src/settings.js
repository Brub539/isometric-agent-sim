// The rules of the world that whoever watches can change, all in one place. Nothing here has a button of its own on the
// page: a new feature adds a row to SETTINGS, and that is all it takes.

import { el } from "./dom.js";
import { Balance } from "./balance.js";
import { Limiting } from "./limits.js";
import { Growing } from "./stages.js";

/**
 * A row: `under` a heading, its `name`, what it `says` in one line, and one of
 *   switch: true or false at first            on or off
 *   choice: { "Name": value, … }, first: "Name"    one of a few
 *   panel: (act) => ({ box, look(), again() })     whatever needs more room
 *   opens: "sizes"                              another view of the page
 *   does: "fields"                              something `act` can do
 *   shows: "ailing"                             on or off in the picture only: `act` is told, and not the engine
 * What it does is `call`: the engine is asked for [call, value]. With `lands: true` it is told to the next island when that
 * begins, by that name (see `begin` in engine.js), and changes nothing on this one. With
 * `needs: "harvest"` it only shows once `allow("harvest")` was called: not every world has all of it.
 */
export const SETTINGS = [
  {
    under: "Size of the island",
    name: "Next island",
    says: "A big one has great lakes, wide rivers, mountains and isles, and takes about twice the work.",
    choice: { Small: 128, Big: 256 },
    first: "Small",
    call: "size",
    lands: true,
  },
  { under: "Villages", name: "Pay for work", says: "What a village's steward offers at most.", choice: { None: 0, Half: 0.5, Usual: 1, Double: 2 }, first: "Usual", call: "wages" },
  {
    under: "Villages",
    name: "Planners",
    says: "The people a village trusts choose what it opens next, by what troubles them and who they are.",
    choice: { Off: 0, Guide: 2, Unlock: 1 },
    first: "Unlock",
    call: "planners",
  },
  {
    under: "Villages",
    name: "Pass work on",
    says: "News of work goes from one to the next, whoever stops asks somebody by name to go on, and the village's work goes before small wants.",
    switch: true,
    call: "passes",
    lands: true,
  },
  { under: "Villages", name: "What a village takes on", says: "The most fields, homes and buildings at each size, so that people turn to other work.", panel: (act) => new Growing(act) },
  {
    under: "Families",
    name: "Children when there is enough",
    says: "How full both parents have to be before they have a child. At 55% an island fills up until everyone is hungry.",
    choice: { "55%": 0.55, "65%": 0.65, "75%": 0.75, "85%": 0.85 },
    first: "75%",
    call: "birth_full",
  },
  { under: "Fields", name: "Everyone farms", says: "Everyone tends fields until late summer, then brings the grain home.", switch: false, call: "farm", needs: "harvest" },
  { under: "Fields", name: "Go to the next field", says: "", does: "fields", needs: "harvest" },
  { under: "The dead", name: "Bodies rot", says: "Bodies foul the air until they are buried or bones, and make people and animals ill.", switch: true, call: "rot" },
  {
    under: "The dead",
    name: "Custom",
    says: "Only a grave inside an animal's body is safe. A plain one spoils the ground around it.",
    choice: { "In animals": 3, "Plain graves": 2, "Leave them": 1, "No custom": 0 },
    first: "In animals",
    call: "custom",
  },
  { under: "The dead", name: "Show illness", says: "", switch: false, shows: "ailing" },
  {
    under: "Plows and harvest",
    name: "Plows and harvest",
    says: "Oxen pull plows and sledges, grain ripens once a year and is stored for the winter, and people see their work through or take over from others.",
    switch: true,
    call: "chain",
    lands: true,
  },
  { under: "Animals that work", name: "Every family gets a team", says: "Each family with a home is given an ox that pulls, a plow and a sledge.", switch: false, call: "teams", needs: "teams" },
  { under: "Animals that work", name: "Families see to their animals", says: "In their spare time they drive wild cattle home together, teach them, make the plow, and give spare calves to neighbours who have none.", switch: true, call: "farms", needs: "teams" },
  { under: "Crowding", name: "Limits", says: "How many people can use one thing at once.", panel: (act) => new Limiting(act) },
  { under: "Below ground", name: "Look below ground", says: "Cuts the island open, level by level.", does: "below", needs: "mines" },
  { under: "Below ground", name: "Send miners", says: "Eight people near the middle of the view go and dig.", does: "miners", needs: "mines" },
  { under: "Animals", name: "Only the hungry hunt", says: "Whoever has eaten enough leaves wild animals alone.", switch: true, call: "spares" },
  { under: "Animals", name: "Animals fight back", says: "Herds, mothers, boars and wolf packs turn on whoever hurts one of them, and snakes bite whoever treads too close.", switch: true, call: "stands" },
  { under: "Animals", name: "Balance", says: "How many there are of each kind, and what happens when you tip it.", panel: (act) => new Balance(act) },
  { under: "Buildings", name: "Sizes", says: "How many squares each building takes.", opens: "sizes" },
];

export class Settings {
  /** `act`: more(...calls), ask(...call), build(call), show(view), and whatever a row `does`. */
  constructor(box, act) {
    Object.assign(this, { act, chosen: new Map(), waits: [] });
    const headings = [...new Set(SETTINGS.map(({ under }) => under))];
    this.rows = new Map(SETTINGS.map((row) => [row, this.make(row)]));
    box.replaceChildren(
      ...headings.map((under) => {
        const rows = SETTINGS.filter((row) => row.under === under);
        const fold = el("details", {}, el("summary", {}, under, el("small", {}, rows.map(({ says }) => says).join(" "))), ...rows.map((row) => this.rows.get(row).box));
        const [{ needs }] = rows;
        fold.hidden = !!needs;
        if (needs) this.waits.push([needs, fold]);
        fold.addEventListener("toggle", () => fold.open && rows.forEach((row) => this.rows.get(row).look?.()));
        return fold;
      }),
    );
  }

  make(row) {
    const { act } = this;
    if (row.panel) return row.panel(act);
    if (row.opens) return { box: el("button", { class: "wide", onclick: () => act.show(row.opens) }, `Open ${row.name.toLowerCase()}`) };
    if (row.does) return { box: el("button", { class: "wide", onclick: () => act[row.does]() }, row.name) };
    const choices = row.choice ?? { Off: 0, On: 1 };
    const first = row.first ?? (row.switch ? "On" : "Off");
    const group = el("div", { class: "pick", role: "group", "aria-label": row.name });
    const press = (name) => {
      for (const b of group.children) b.setAttribute("aria-pressed", String(b.textContent === name));
    };
    group.replaceChildren(
      ...Object.entries(choices).map(([name, value]) =>
        el("button", { onclick: () => (press(name), row.shows ? act[row.shows](!!value) : (this.chosen.set(row, value), row.lands || act.build([row.call, value]))) }, name),
      ),
    );
    press(first);
    return { box: el("div", { class: "setting" }, el("span", {}, row.name, row.lands && el("small", {}, "From the next island on")), group) };
  }

  /** This world has what some rows need. */
  allow(what) {
    for (const [needs, fold] of this.waits) if (needs === what) fold.hidden = false;
  }

  /** What the next island has to be told when it begins. */
  get lands() {
    return Object.fromEntries([...this.chosen].filter(([row]) => row.lands).map(([row, value]) => [row.call, value]));
  }

  /** On a new island everything is as it was set on the last. */
  async again() {
    for (const [row, value] of this.chosen) if (!row.lands) await this.act.build([row.call, value]);
    for (const { again } of this.rows.values()) await again?.();
  }
}
