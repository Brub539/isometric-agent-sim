// The words behind the pictures: how the world and the brains work, and what is real about them.

export const ABOUT = (el) => {
  const p = (...t) => el("p", {}, ...t), more = (title, ...inside) => el("details", {}, el("summary", {}, title), ...inside);
  const table = (head, rows) => el("table", {}, el("thead", {}, el("tr", {}, head.map((h) => el("th", {}, h)))), el("tbody", {}, rows.map((r) => el("tr", {}, r.map((c) => el("td", {}, c))))));
  return [
    el("h2", {}, "Two ways to know something"),
    p("A forager can be born knowing something, because its ancestors died of not knowing it. Or it can find out for itself. This island is built so that both matter."),
    p("What holds everywhere, such as water ending thirst, can end up in the genes. What differs from island to island, such as which plant is poison, can't. Every life has to learn it by tasting, by being hurt, or by watching someone who knows."),
    more("The brain", p("A brain sees nine places, the one underfoot and eight around it, each described by the same 44 numbers, and 48 numbers about its own body. One set of connections reads all nine, so a lesson about a plant here holds for that plant anywhere. Up to 32 hidden units lead to 24 possible acts, and a second small network judges how good life is."),
      p("Genes do not list most connections. They give each neuron an identity, and a few small tables turn two identities into the strength of the connection between them. Inborn drives, such as thirst making water attractive, have genes of their own.")),
    more("How it learns", p("What helps them in life, by the tests so far, is memory: a working memory of the last moments, and one lesson being enough for a meal that made it sick or an animal that bit. It also remembers where food, water and harm were, and who helped or hit it. What is learned dies with the learner; only genes are inherited."),
      p("Two more ways to learn are built in and running, but not shown to help. After every tick the brain compares what happened with what it expected and shifts the connections behind its last acts a little. Reward is relief of the body's own needs; genes could change how much each need weighs, but in these brains they have hardly moved. And children copy their mothers, which so far costs them a little.")),
    more("Where the first brains came from", p("In three stages. First, one set of genes was trained by gradient, the way machine learning usually works, but through the rules by which a brain grows: the gradient changes genes, never connections. That finds the instincts that help on every island."),
      p("Then a population evolved from it, with brains that learn as they live. Whoever died was replaced by a child of two parents chosen for long and well-fed lives. Last, islands with real births, as here: nobody is chosen, two adults have to meet and pay for a child, and the child has to grow up."),
      p("All the first brains come from one such training run, and are close copies of each other. So the results say what these brains do, not yet what this way of training does.")),
    more("What is real, and what is not", p("One tile is 100 metres and one tick 3.6 minutes. Two clocks run fast, so that a visit can show a lifetime: a year of seasons lasts three days, and a year of a body's life lasts 60 ticks."),
      table(["Rule", "Taken from"], [
        ["Resting energy grows with body mass to the power 3/4", "Kleiber 1932"], ["Walking costs, up and down slopes", "Minetti and others 2002"], ["The risk of death doubles about every 8 years", "Gurven and Kaplan 2007"],
        ["Below a critical temperature, heat costs energy", "Scholander and others 1950"], ["Eating saturates, because handling food takes time", "Holling 1959"], ["Rare plants do better, since crowded ones suffer", "Janzen 1970, Connell 1971"],
      ]), p("Plants, animals, their hidden natures and most small constants are invented for the game. The settings file marks each number as real, scaled or chosen.")),
    more("What the pictures can't tell you", p("The Questions tab shows one run. One run can be luck, and things that go together need not cause each other. The Experiments tab answers with repeated runs, each with one part switched off.")),
    more("Engine", p("The world and the brains are written in Rust. The same code trains on many islands at once on a computer and runs here, compiled for the browser. The world's rules are checked, bit for bit, against a plain Python version.")),
  ];
};
