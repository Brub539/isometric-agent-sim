// Why somebody chose what they are at. The engine asks the same brain again about the same moment with one thing
// changed (src/brain/reasons.rs); here the answers are put into words. Nothing is made up: what can't be told from
// the brain is said to be so.

import { el } from "./dom.js";
import { GOALS, goal } from "./names.js";

/** For each reason, in the order of FACTORS in the engine: its name there, and what it is called where there is more of
 * it than people usually have, less of it, or where it only differs in kind. */
const WORDS = [
  ["hunger", "has eaten well", "hungry", "how full they are"],
  ["thirst", "has drunk enough", "thirsty", "how thirsty they are"],
  ["cold", "warm here", "cold", "how warm they are"],
  ["wounds", "wounded", "has no wounds", "their wounds"],
  ["tiredness", "tired", "rested", "how tired they are"],
  ["illness", "ill or poisoned", "well", "how well they are"],
  ["food in hand", "holds food", "has empty hands", "the taste of it"],
  ["load", "carries a load", "carries no load", "what they carry"],
  ["tool", "has a sharp tool", "has no good tool", "their tool"],
  ["own weapons", "armed", "has no weapon", "their weapons"],
  ["bucket", "carries water", "carries no water", "their bucket"],
  ["company", "has friends around", "alone", "who is around"],
  ["strangers", "strangers are near", "no strangers are near", "the strangers around"],
  ["child", "a child of theirs cries", "no child of theirs cries", "their children nearby"],
  ["someone in need", "somebody near is hungry", "nobody near is hungry", "who needs food"],
  ["someone within reach", "somebody near holds food", "nobody near holds food", "who is within reach"],
  ["hour", "it is bright day", "it is getting dark", "the hour of the day"],
  ["season", "these are warm days", "these are cold days", "the season"],
  ["storm", "a storm is blowing", "there is no storm", "the weather"],
  ["age", "older than most", "young", "their age or sex"],
  ["partner", "could have a child", "can't have a child now", "their partner"],
  ["animals", "animals are there", "no animals are there", "the animals within reach"],
  ["nature", "bold by nature", "timid by nature", "their nature"],
  ["practice", "has practice", "has little practice", "their practice"],
  ["what came up", "", "", "what came up"],
  ["begun", "has already begun", "has not begun", "what they did before"],
  ["fire", "a fire burns there", "no fire burns there", "the fires around"],
  ["home", "a home stands there", "no home stands there", "the homes around"],
  ["food there", "food is there", "no food is there", "the food around"],
  ["water there", "water is there", "no water is there", "the water around"],
  ["people there", "people are there", "nobody is there", "who is where"],
  ["wood and stone", "wood or stone is there", "no wood or stone there", "the wood and stone"],
  ["ground", "firm ground", "soft ground", "the ground"],
  ["whose land", "somebody's land", "nobody's land", "whose land it is"],
  ["how near", "it is near", "it is far", "how far it is"],
  ["village", "the village has something there", "the village has nothing there", "whose things are there"],
  ["the dead", "a body lies there", "no dead are there", "the dead there"],
  ["pay", "it is paid", "it isn't paid", "the work on offer"],
  ["boat", "a boat is there", "no boat is there", "the boats around"],
  ["wind", "the wind helps", "the wind is against them", "the wind"],
  ["fish", "fish are there", "no fish are there", "the fish"],
  ["mine", "ore is there", "no ore is there", "what lies below"],
  ["liking", "likes them", "doesn't like them", "who likes whom"],
  ["fear", "is afraid of them", "isn't afraid of them", "who fears whom"],
  ["a trade to learn", "can learn from them", "can't learn from them", "who learns from whom"],
  ["alarm", "heard an alarm", "no alarm", "the horn or drum"],
  ["village buildings", "a village building is there", "no village building there", "the village buildings"],
  ["memory", "", "", "something they remember"],
];
/** What made them look up, in the order of the engine: see DONE and those after it. */
const CAME_UP = ["just finished something", "couldn't go on", "was startled", "a need grew", "light or weather changed", "somebody called", "did the same for long"];
const HEAD = 5; // numbers before those of the reasons
const EACH = 3;
const SAME = 0.04; // closer than that to what is usual, there is neither more nor less of it
const COUNTS = 0.25; // of a power of e, by which a reason has to change the odds to be named
const MOST = 3; // reasons for it, and one against

/** The answer of the engine, taken apart: what was chosen, how likely that was, and what weighed most. */
export function weighed(numbers) {
  if (!numbers?.length) return null;
  const [chosen, chance, other, others] = numbers;
  const all = WORDS.map(([name, more, less, kind], k) => {
    const [without, there, usual] = numbers.slice(HEAD + EACH * k, HEAD + EACH * (k + 1));
    const text = name === "what came up" && CAME_UP[there] ? CAME_UP[there] : there > usual + SAME && more ? more : there < usual - SAME && less ? less : kind;
    return { name, text, without, weight: Math.log(Math.max(chance, 1e-3) / Math.max(without, 1e-3)) };
  });
  const strong = all.filter(({ weight }) => Math.abs(weight) > COUNTS).toSorted((a, b) => Math.abs(b.weight) - Math.abs(a.weight));
  return { goal: chosen, chance, other, others, pro: strong.filter(({ weight }) => weight > 0).slice(0, MOST), con: strong.filter(({ weight }) => weight < 0).slice(0, 1) };
}

const percent = (share) => (share >= 0.995 ? "100%" : share < 0.005 ? "0%" : share < 0.095 ? `${(100 * share).toFixed(share < 0.02 ? 1 : 0)}%` : `${Math.round(100 * share)}%`);
const capital = (text) => text[0].toUpperCase() + text.slice(1);

/** What there is to read for somebody at `at`, a goal by its number. */
export function because(told, { at, ordered, carried }) {
  if (carried) return [el("p", {}, "Their mother carries them.")];
  if (ordered) return [el("p", {}, "You asked for it.")];
  if (!told) return [el("p", {}, "Nothing chosen yet.")];
  const joined = told.goal === goal("Go along");
  if (told.goal !== at && !joined) return [el("p", {}, "Not their choice. We can't tell why.")];
  const { chance, other, others, pro, con } = told;
  const line = ({ text, without }, kind) => el("li", { class: kind }, el("span", {}, capital(text)), el("small", {}, percent(without)), el("i", {}, el("i", { style: `width: ${100 * without}%` })));
  const lines = [...pro.map((r) => line(r, "for")), ...con.map((r) => line(r, "against"))];
  return [
    el("p", {}, `${percent(chance)} likely${others >= 0.03 ? `. Next: ${GOALS[other][0].toLowerCase()}, ${percent(others)}` : ""}`),
    lines.length ? el("ul", { style: `--was: ${100 * chance}%` }, el("li", { class: "head" }, el("span", {}, "Because"), el("small", {}, "without it")), ...lines) : el("p", {}, "No single reason."),
  ];
}
