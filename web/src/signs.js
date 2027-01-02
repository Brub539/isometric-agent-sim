// One sign for each thing, the same wherever it shows: the colour is the village, the banner is the clan, and the round
// sign with a tool or a hat is the trade. On the island the same three are the colour of a body, its build, and what it
// wears and holds (people.js).

/** On a square of 24: what is filled, and what is drawn with a line of 2. In the order of nothing: by name. */
export const TRADE_SIGNS = {
  farmer: ["M1.5 15.5C4 13.8 6.6 13.2 7.2 12.4 7.6 8.2 9.2 6 12 6s4.4 2.2 4.8 6.400c.6.8 3.2 1.4 5.7 3.1-3 2.3-6.3 3.3-10.5 3.300S4.5 17.8 1.5 15.500z"],
  builder: ["M9 3.500C13 2.5 17 4 19.5 7.500L14.5 11.5 9.5 6.500z", "M12.5 8.500L4.5 20.5"],
  mason: ["M2.5 5h8.500v4H2.500zM13 5h8.500v4H13zM5.5 10.500h13v4h-13zM2.5 16h8.500v4H2.500zM13 16h8.500v4H13z"],
  smith: ["M2 7h15.500c0 3.8-2.3 5-4.5 5.500v2.500l3.5 3.500h-10L10 15v-2.500C5.5 12 2.5 10.5 2 7zM18.8 7H22c-.4 2-1.5 3.2-3.5 3.600z"],
  hunter: ["M20.5 3.500l-1 5-4-4z", "M6 3.500C14 5 19 10 20.5 18M6 3.500L20.5 18M4 20L18 6"],
  carrier: ["M8.5 7C5 10 3.5 13.5 3.5 16.500c0 3 2.5 4.5 8.5 4.500s8.5-1.5 8.5-4.500c0-3-1.5-6.5-5-9.500zM8 3h8l-1.5 3h-5z"],
  steward: ["M5 3.500h11.500v13H19c0 2.5-1 4-3 4H6.500c-1.5 0-2.5-1-2.5-3h1z"],
  miner: ["", "M3 10.500C7.5 4.5 16.5 4.5 21 10.500M12 6.500V21"],
  guard: ["M12 2.500l8 2.800v6.200c0 5-3.3 8.3-8 10-4.7-1.7-8-5-8-10V5.300z"],
  maintainer: ["M5 4h12v6H5z", "M11 10v11M17 7h3"],
  healer: ["M9 3.500h6V9h5.500v6H15v5.500H9V15H3.500V9H9z"],
  cook: ["M7 20.500v-6.800C4 13.5 2.5 11.6 2.5 9.5 2.5 7 4.5 5.2 7 5.4 8 3.7 9.8 2.8 12 2.800s4 .9 5 2.600c2.5-.2 4.5 1.6 4.5 4.1 0 2.1-1.5 4-4.5 4.200v6.800z"],
  "water carrier": ["M12 2.500c3.8 5 6.5 8.5 6.5 12a6.5 6.5 0 0 1-13 0c0-3.5 2.7-7 6.5-12z"],
  gravedigger: ["M7.5 12.500h9V17c0 3-2 4.5-4.5 5-2.5-.5-4.5-2-4.5-5z", "M12 13V3M8.5 3h7"],
  herder: ["", "M9 21V8.500C9 1.5 18 1.5 18 8.500c0 2.5-2 3.5-4 3"],
};

/** The banner of each clan: its outline, and what stands on it. */
export const CLAN_SIGNS = [
  { name: "Settlers", banner: "M3 1.500h18V22.500H3z", mark: "M12 6l7 5.500h-2V18h-3.500v-4h-3v4H7v-6.500H5z" },
  { name: "Necromancers", banner: "M3 1.500h18V22.500l-4.5-3.5-4.5 3.5-4.5-3.500L3 22.500z", mark: "M12 5c3.8 0 6 2.4 6 5.5 0 2-.9 3.2-2.2 4v2.500H8.200v-2.500C6.9 13.7 6 12.5 6 10.5 6 7.4 8.2 5 12 5zM9.6 9.200a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.200zM14.4 9.200a1.6 1.6 0 1 0 0 3.2 1.6 1.6 0 0 0 0-3.200z" },
  { name: "Mountain people", banner: "M3 1.500h18V14L12 22.5 3 14z", mark: "M4.8 14.500L10 6l3 4.6 1.6-2.3 4.6 6.200z" },
];

const svg = (inside, size) => `<svg viewBox="0 0 24 24" width="${size}" height="${size}" aria-hidden="true">${inside}</svg>`;

/** The sign of a trade as a picture for a page, in the colour of the text beside it. */
export const tradeSign = (trade, size = 20) => {
  const [fill, line] = TRADE_SIGNS[trade] ?? ["M12 8.500a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7z"];
  return svg(`${fill && `<path d="${fill}" fill="currentColor"/>`}${line ? `<path d="${line}" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"/>` : ""}`, size);
};

/** The banner of a clan, in the colour of a village. */
export const clanSign = (clan, colour, size = 22) => {
  const one = CLAN_SIGNS[clan];
  return one ? svg(`<path d="${one.banner}" fill="${colour}"/><path d="${one.mark}" fill="#fff" fill-rule="evenodd"/>`, size) : "";
};
