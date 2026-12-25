# Isosim

An island where nobody is told how to live. People land in spring in small bands, with nothing in their hands, and the first winter is a day and a half away. Their brains are small recurrent networks that start out knowing nothing. By reinforcement learning they find out how to keep a fire, sharpen a stone, tend a garden and build a home, or they die.

The world, the networks, the gradients and the 3D page are written from scratch, in Rust and plain JavaScript, with one dependency ([rayon](https://github.com/rayon-rs/rayon), for the cores).

![Homes, fires and stores by a bay at dusk](docs/village.jpg)

**See it:** download [docs/index.html](docs/index.html) and open it. It is one file that needs nothing else. Tap someone to watch their brain at work, tap a home to look inside, or press **Train** to train a brain right there.

## What came of it

Three trainings of 48 million steps from three different starts, each examined on the same 48 islands that nothing was ever tuned on. People are never told what to do. What is rewarded is being well, having children, and children who stay well.

| | Untrained | Trained | Random praise |
| --- | --- | --- | --- |
| Ticks lived | 296, 333, 278 | **1,754, 1,592, 1,535** | 356 |
| Islands with people after four years, of 48 | 0, 0, 0 | **48, 46, 46** | 0 |
| Share of a people that a winter takes | 97% | 37% | 99% |
| Deaths dealt by people | 55%, 50%, 47% | 7%, 30%, 18% | 26% |

- **It learns in the same order each time.** Tools and fire first, then living through winter, then homes and stores, and last of all robbery.
- **Violence goes and comes back.** Killing falls from half of all deaths to between 1 and 6%. Then robbery returns in all three, and killing with it, though nothing rewards either. It pays the robber and costs the people: with it an island holds 7 to 23% fewer.
- **Gifts carry people.** With them an island holds 8, 20 and 18% more (standard error 5 to 6). Nothing rewards them either.
- **Homes need a hint.** Without the hints, three more runs still find tools, fire, farming and gifts, and people live longer (2,019 to 2,425 ticks). But 3 to 6% of cold time is spent under a roof, an island holds 29 to 38 people instead of 42 to 48, and people deal 2 to 5% of deaths instead of 7 to 30%, although two of the three rob each other about once a life. Two of those peoples were given finished houses and lived no longer for it, so a house does not pay the one who builds it.
- **What matters most** is fire, tools and farming: without each, an island holds about half as many. Memory, taste, company and homes follow.
- **The world stays hard.** Even trained peoples lose a third or more of their members in an average winter.

@LASTS@

Everything above comes from the commands in this repository, and [results](results) holds what they printed.


## Train on your computer

You need [Rust](https://rustup.rs). Then:

```sh
git clone https://github.com/Brub539/isometric-agent-sim
cd isometric-agent-sim
cargo run --release train
```

It uses all cores and shows how long a life lasts as the brains learn. Stop it with Ctrl+C whenever you like; the same command goes on where it stopped. At the end it opens the page with your brains in it. `cargo run --release` alone lists everything else it can do.

## How it learns

- **Batches.** Sixteen islands are lived from the first landing until everyone is dead or two years have passed. Nobody is added on the way. Then the network learns from all of it, and the next batch lands on new islands.
- **Brain.** 32 hidden units look at each of twelve places in turn with the same weights, so what is learned about one place holds for all. 16 units of memory run through time. A notebook keeps which plants agreed with it, where food and water were, how much and how long ago.
- **Method.** Proximal policy optimisation with generalised advantage estimation, trained back through 32 decisions of memory. The gradient is written by hand and [tested](tests/gradient.rs) against nudged weights.
- **Reward.** How well a body is: fed, warm, watered, unhurt. Conceiving a child counts, and what happens to it counts half for each of its parents. Tools, homes and stores are hinted at: getting one is worth a little, and losing it costs the same again (after potential-based shaping, Ng et al. 1999). `train OUT SEED plain` does without the hints. Giving, robbing, farming and keeping fires are never rewarded.
- **Controls.** `blind` deals out praise and blame at random. `parts` takes away one part of the mind or of the world at a time. `breed` lets peoples breed for generations, and `lottery` lets chance decide whose genes are passed on.

## The world

Every number has a unit and a source, or a note that it was chosen: see [src/constants](src/constants).

- **Land.** Hills, rivers that find their way to the sea, and pools that rain fills and thirst empties. Soil tires where it is farmed.
- **Seasons.** A year lasts three days. Winter kills plants, and food rots, slower under a roof.
- **Life.** Everything alive has a parent or was there on the first day. Hunters live off herds of grazers. Plants, animals and people evolve, and a kind that dies out stays gone. Which plant is poisonous differs from island to island, so nobody can be born knowing.
- **People.** Two parents who both want a child, mothers who nurse, families that own and inherit homes. They can give, steal, rob and break in. There is no limit to how many live, only what the land feeds.

### One clock

Everything lives through the same ticks, in the order that `World::step` lays down: people, animals, illness, births, weather, soil, fire, food, homes, tools, walls, plants. [tests/clock.rs](tests/clock.rs) guards it:

- Every rate is given for one tick. Soil, plants and tracks are looked after once in several ticks, for all of those at once, and twice as often comes to the same.
- A year lived one tick at a time ends exactly like one lived in larger steps. The page and the training run the same code.
- Nothing in the world reads another clock. The page's time moves only the picture between two ticks.
- Three lengths belong together: a day of 400 ticks, a year of seasons of three days, and a year of a body's life of 60 ticks. Whoever changes one has to go through all rates.

## Where things are

| | |
| --- | --- |
| [src/world](src/world) | land, water, weather, plants, animals, homes |
| [src/agent](src/agent) | bodies, senses, hands, families |
| [src/brain](src/brain) | the network, its genes, the notebook |
| [src/training](src/training) | learning by gradient |
| [src/evolution](src/evolution) | breeding, and the exam |
| [src/planner](src/planner) | people who follow written rules, to compare with |
| [web](web) | the page |
| [results](results) | what the commands printed, as it was |

`cargo test --release` checks the rules of the world and the gradient. `python web/build.py` builds the page.

## Sources

Walking: Minetti et al. 2002; Soule and Goldman 1972. Ageing: Gurven and Kaplan 2007; Barbi et al. 2018. Bands: Hill et al. 2011. Food and children: Kaplan et al. 2000; Zink and Lieberman 2016. Plant defence: Herms and Mattson 1992. Rivers: Barnes et al. 2014. Learning: Schulman et al. 2016 and 2017; Kingma and Ba 2015; Ng, Harada and Russell 1999.
