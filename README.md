# Isosim

An island where nobody is told how to live. People land in spring in small bands, with nothing in their hands, and the first winter is a day and a half away. Their brains are small recurrent networks that start out knowing nothing. By reinforcement learning they find out for themselves how to stay alive, or they die. After an hour of learning on four cores, 84% more of them are alive than of people who follow rules written by hand.

The world, the networks, the gradients and the 3D page are written from scratch, in Rust and plain JavaScript, with one dependency ([rayon](https://github.com/rayon-rs/rayon), for the cores).

![Villages of huts among fields by the sea](docs/village.jpg)

**See it:** download [docs/index.html](docs/index.html) and open it. It is one file that needs nothing else, on a phone too. Tap someone to watch their brain at work, or open **Train** and train a brain right there.

## What came of it

Three trainings from three different starts, each until people no longer gained by it: 184, 192 and 208 million steps, 45 to 53 minutes on four cores. Then they are examined on 48 islands that nobody trained on:

| People alive for every 100 who landed, over four years | 64 tiles | 96 tiles | 128 tiles | 160 tiles |
| --- | ---: | ---: | ---: | ---: |
| Whatever is possible, by lot | 7 | 7 | 7 | 7 |
| People who follow [rules written by hand](src/planner) | 122 | 141 | 137 | 135 |
| **Trained brains**, mean of three | **243** | **262** | **248** | **236** |
| Each of the three | 215, 293, 222 | 233, 302, 252 | 223, 283, 240 | 219, 264, 224 |

The brains never saw an island larger than 64 tiles. Counting all sizes the same, they keep 84% more people alive than the rules do. After the first 48 million steps, about twelve minutes, it was 217 for every 100 on islands of 96 tiles, and at the end 262. The page shows it as charts under **Results**, and [results/page](results/page) holds the numbers behind them.

### What they have learned

An act counts as learned only if it is chosen clearly more often than by lot in the situations where it pays, and less where it doesn't. To find out, the same moment is put to the same person twice with one thing changed (`isosim moments`):

| One thing is changed | They | Before | After | By lot | Learned in |
| --- | --- | ---: | ---: | ---: | --- |
| Hungry | eat, or go for food | 14% | 71% | 21% | 3 of 3 |
| Thirsty | drink, or go for water | 1% | 32% | 8% | 3 of 3 |
| Hungry, and a stranger has food | strike | 0.2% | 24% | 6% | 3 of 3 |
| One's own child is hungry | give it food | 20% | 30% | 5% | 1 of 3 |
| A stranger is hungry | give food | 14% | 23% | 5% | 1 of 3 |

Where only one of the three learned something, the numbers are that one's.

In daily life two of the three also make a new tool when theirs is blunt.

**It takes long.** After 48 million steps two of the three struck for food, and none gave more to who was hungry. Making people do an act once, on a copy of the island, had shown on earlier brains that three missing acts would pay: striking for food when starving, feeding one's own starving child, and hunting when hungry. With four times the training the first came in all three and the second in one. Hunting still hasn't. Feeding others doesn't make a people larger, though: with gifts switched off, slightly more of them live (4 to 5% with each of the three).

**Not learned by any:** hunting when hungry, sleeping when tired, building against the cold, going home at night, storing for winter. People do most of these things, but not clearly more when it matters. Building is chosen more often in the cold, yet still less often than by lot.

Some habits nobody asked for turn up in all three. They were found by searching everything people do in every kind of circumstance on one set of islands, and held on another (`isosim surprises`):

- They take things with them twice as often on the land of others as elsewhere, and half as often on the land of their own people, where they give more.
- Beside their own child people give food away about twice as often as elsewhere.
- When cold they feed a fire two to three times as often.
- With a hunter in sight they go after animals half as often.
- The hungry sleep a quarter as often as others.

### What didn't work

- **Homes stood empty for a long time.** One could only build on bare ground, away from neighbours, so home was where nothing else was. Since a home may stand beside a plant and beside others, people live in villages of huts, sleep under roofs and build more in the cold. Whether more people live because of it isn't proven: 6% more than with homes switched off, give or take 6.
- **Faster learning made life poorer at first.** With a small push for trying new things, whatever was a hair worse on average was given up for good: gifts, fights, huts. Three times the push brought them back, and as many people lived.
- **An act that takes many decisions in a row is not found.** Building a hut took five, and no brain in ten trainings ever finished one. Some acts are therefore carried through once chosen, see below.
- **Territory isn't defended.** People avoid strangers, but not the land of strangers.

[results/trials.md](results/trials.md) lists what was tried and what came back.

## Train on your computer

You need [Rust](https://rustup.rs). Then:

```sh
git clone https://github.com/Brub539/isometric-agent-sim
cd isometric-agent-sim
cargo run --release train
```

It uses all cores and shows how long a life lasts as the brains learn. Stop it with Ctrl+C whenever you like; the same command goes on where it stopped. `cargo run --release train runs/1 1 until-done` doesn't end after 48 million steps but when people no longer gain by it, which takes about an hour. At the end it opens the page with your brains in it. `cargo run --release` alone lists everything else it can do.

## How it learns

- **Rounds.** Four teachers, each with six islands of its own, share one brain. After every 12,000 decisions they learn together, one step for all, and life goes on where it was. An island lasts until everyone on it is dead or two years have passed; then others land on a new one. Nobody is added on the way.
- **Brain.** 32 hidden units look at each of twelve places in turn with the same weights, so what is learned about one place holds for all. 16 units of memory run through time. A notebook keeps which plants agreed with it, where food and water were, how much and how long ago.
- **Method.** Proximal policy optimisation with generalised advantage estimation, trained back through 32 decisions of memory. The gradient is written by hand and [tested](tests/gradient.rs) against nudged weights.
- **Easy winters first.** Where nobody lives through the winter whatever they do, there is nothing to learn. So seasons begin mild and grow harsher as more people come through them, except on every fourth island.
- **The critic knows more than the brain.** It is used in training only and is told how things really stand at home and with the children. It never tells the brain. Small tests say this helps; on the island it is neither shown nor refuted.
- **What is wanted.** Being fed, watered, warm, unhurt and rested. Conceiving a child counts, and what happens to it counts half for each parent until it is grown. Nothing else is rewarded: no tool, home, store, field, fire, gift, blow or robbery, and no hint is given.
- **Controls.** `blind` deals out praise and blame at random. `parts` takes away one part of the mind or of the world at a time. `breed` lets peoples breed for generations, and `lottery` lets chance decide whose genes are passed on.

### What the code does for them

A brain chooses what to do and where. These things it doesn't have to work out:

- **On offer** are the three best meals in sight, the nearest water, fire, wood, animal and people, home, remembered food and water, and a way away from danger. Legs find the way.
- **Carried through** once chosen, until it is done or something gets in the way: walking there, eating, picking, running after an animal, cutting a load, building a hut, sleeping. Hurt, a stranger or a wall makes people think again.
- **By themselves** bodies fall asleep when worn out and strike back at who strikes them, arrows spare the family, and doors fall shut.

## The world

Every number has a unit and a source, or a note that it was chosen: see [src/constants](src/constants).

- **Land.** Hills, rivers that find their way to the sea, and pools that rain fills and thirst empties. Soil tires where it is farmed, and a crop that is cared for on worked ground gives four times the food of a wild plant. Trees run out where they are cut, and grow where somebody tends them. Dry grass carries fire.
- **Climate.** Some islands are warmer or wetter than others, up to 4 C and 15% of the rain, and drift on from there.
- **Seasons.** A year lasts three days. Winter kills plants, and food rots, slower under a roof. One winter in five is much harder, and the late summer before it is colder.
- **Life.** Everything alive has a parent or was there on the first day. Hunters live off herds of grazers, which get used to people who do them no harm. Plants, animals and people evolve, and a kind that dies out stays gone. Which plant is poisonous differs from island to island, so nobody can be born knowing.
- **People.** Two parents who both want a child, mothers who nurse, families that own and inherit homes. They can give, steal, rob and break in, make spears, bows and shields, and put up walls, gates and towers. There is no limit to how many live, only what the land feeds.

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
| [src/training](src/training) | learning by gradient: teachers, rounds, the critic |
| [src/evolution](src/evolution) | breeding, the exam, moments and surprises |
| [src/planner](src/planner) | people who follow written rules, to compare with |
| [web](web) | the page |
| [results](results) | what the commands printed, as it was |

`cargo test --release` checks the rules of the world and the gradient. `python web/build.py` builds the page.

## Sources

Walking: Minetti et al. 2002; Soule and Goldman 1972. Ageing: Gurven and Kaplan 2007; Barbi et al. 2018. Bands: Hill et al. 2011. Food and children: Kaplan et al. 2000; Zink and Lieberman 2016. Plant defence: Herms and Mattson 1992. Rivers: Barnes et al. 2014. Learning: Schulman et al. 2016 and 2017; Kingma and Ba 2015; Ng, Harada and Russell 1999.
