// What people and families are called. The engine only numbers them; a name says the same and is easier to
// keep in mind.

const FIRST = "Ada Oren Mira Tavi Lio Senna Bram Isa Koa Neve Ruk Yara Dov Ennis Faro Gisa Hale Ione Jory Kesi Lune Maro Nilo Osha Pell Quin Rhea Sorin Tula Umi Vero Wren Zeb Alba Bodi Cass Dara Elio Fenn Gale Hana Ilo Jun Kai Lark Meno Nora Olin Pia Rafe Sol Tess Uri Vela Wim Xan Ylva Zia".split(" ");
const START = "Ar Bel Cor Dun El Far Gor Hal Im Jar Kel Lom Mar Nor Os Pel Ror Sel Tar Ul Var Wen Yor Zel".split(" ");
const END = "a en is o ma ne ra vi lo ka".split(" ");

/** The name of a person, by uid. */
export const person = (uid) => FIRST[(uid * 37 + 11) % FIRST.length];
/** The name of a village, by its number. */
export const village = (n) => START[(n * 5 + 3) % START.length] + "ford holm wick stead by dale ton".split(" ")[(n * 3) % 7];
/** The name of a family, by its number. Two among a few hundred may share one, as families do. */
export const family = (house) => START[(house * 7) % START.length] + END[Math.floor(house / START.length + house * 3) % END.length];
