# Isosim

An island where nobody is told how to live. People land in spring in small bands, with nothing in their hands, and the first winter is less than four days away. Their brains are small recurrent networks that start out knowing nothing. By reinforcement learning they find out for themselves what is worth doing, or they die. They choose what to set out for, and with whom; hands and legs see to the rest. Families, villages, fields and borders come of what they choose.

After thirteen minutes of learning on four cores, 82% more of them are alive than of people who follow rules written by hand.

The world, the networks, the gradients and the 3D page are written from scratch, in Rust and plain JavaScript, with one dependency ([rayon](https://github.com/rayon-rs/rayon), for the cores).

![People, huts and fields on an island of this version](docs/village.jpg)

**See it:** download [docs/index.html](docs/index.html) and open it. It is one file that needs nothing else. Tap someone to see what they set out to do and watch their brain at work, tap a home to see whose it is, or open **Train** and train a brain right there. It has not been tried on a real phone yet.

## What came of it

Three trainings from three different starts, each until people no longer gained by it: 224, 224 and 200 million steps, 13 to 14 minutes on four cores. Then they are examined on 48 islands that nobody trained on, for a year of six days:

| People alive for every 100 who landed, over a year | 64 tiles | 96 tiles | 128 tiles | 160 tiles |
| --- | ---: | ---: | ---: | ---: |
| Whatever is possible, by lot | 9 | 9 | 9 | 8 |
| People who follow [rules written by hand](src/planner) | 97 | 103 | 90 | 82 |
| **Trained brains**, mean of three | **173** | **183** | **162** | **157** |
| Each of the three | 170, 178, 172 | 179, 185, 184 | 160, 162, 165 | 151, 158, 160 |

The brains never saw an island larger than 64 tiles. Counting all sizes the same, they keep 82% more people alive than the rules do. On islands of 96 tiles it was 162 for every 100 after the first 48 million steps, and 183 at the end.

Two things to keep in mind. The rules choose every act by themselves and were written mostly for an earlier, simpler version of the island, so they are a modest rival. And a year is short: whether a people lasts for many years was not measured for this version.

The page shows all this as charts under **Results**, and [results/page](results/page) holds the numbers behind them.

### What they have learned

Something counts as learned only if it is chosen clearly more often than by lot in the situations where it pays, and less where it doesn't. To find out, the same moment is put to the same person twice with one thing changed (`isosim moments`):

| One thing is changed | They | Before | After | By lot | Learned in |
| --- | --- | ---: | ---: | ---: | --- |
| Hungry | eat, or go for food | 28% | 69% | 12% | 3 of 3 |
| Thirsty | drink, or go for water | 1% | 50% | 5% | 3 of 3 |
| Tired | lie down to sleep | 8% | 18% | 7% | 3 of 3 |
| Tired, and home is elsewhere | go home to sleep | 5% | 15% | 6% | 3 of 3 |
| One's own child is hungry | give it food | 11% | 19% | 9% | 1 of 3 |

Where only one of the three learned something, the numbers are that one's. In daily life all three also make a new tool when theirs is blunt, and two break into homes more often when they are hungry and there is food inside.

**Not learned by any:** hunting when hungry, going to a fire when freezing, building before a cold night, storing for winter, resting when badly hurt, giving food to strangers who are hungry. Each of these was asked in the same way. People do most of them, but not clearly more when it matters.

Some habits nobody asked for turn up in all three. They were found by searching everything people do in every kind of circumstance on one set of islands, and held on another (`isosim surprises`):

- On the land of others they pick things up two to three times as often as elsewhere, and take walls apart at least twice as often.
- Beside their own child people give food away about twice as often.
- With friends or strangers in view they light a fire about half as often or less.
- Small children pick things up about three times as often as others do, and keep company twice as often.
- Whoever is thirsty does less of nearly everything else: a third as much farming, building and sleeping.

### What doesn't work yet

This version has much that people can do and that brings them nothing so far. What they do all day was counted over 7,600 days of grown people with the three brains above. They spend half of their waking time on food.

- **Settling doesn't pay for them.** Held land makes work on it faster and blows on it firmer. Nine trainings of an earlier build, with that and without, show no difference that is larger than the one between two trainings of the same kind.
- **Nobody has a trade.** Practice makes people better at a craft, yet two people spend 47% of their day differently, and one person differs by 45% from one day to the next.
- **Nobody works for pay.** Villages can offer work, but their stores are mostly empty, so there is nothing to pay with. In those 7,600 days nobody stood guard or brought wood, stone or ore for a village.
- **Homes are begun and left.** Of the times that somebody sets out to build one, 11 to 13% end with the work done. Most stop for hunger, thirst or fright.
- **Nobody defends what is theirs.** On an earlier build thieves were seen seven times in ten and hardly ever struck.
- **Harvest is switched off.** Fields that ripen all at once are written and tested, but ten trainings didn't learn to live by them (`HARVEST=1` turns it on).

[results/trials.md](results/trials.md) lists what was tried and what came back. Its first part is about an earlier version of the world.

## Train on your computer

You need [Rust](https://rustup.rs). Then:

```sh
git clone https://github.com/Brub539/isometric-agent-sim
cd isometric-agent-sim
cargo run --release train
```

It uses all cores and shows how long a life lasts as the brains learn. Stop it with Ctrl+C whenever you like; the same command goes on where it stopped. `cargo run --release train runs/1 1 until-done` doesn't end after 48 million steps but when people no longer gain by it, which takes about a quarter of an hour on four cores. At the end it opens the page with your brains in it. `cargo run --release` alone lists everything else it can do.

## How it learns

- **Rounds.** Four teachers, each with six islands of its own, share one brain. After every 12,000 decisions they learn together, one step for all, and life goes on where it was. An island lasts until everyone on it is dead or a year and a half has passed; then others land on a new one. Three quarters of them begin with a landing in spring, the others in a village in a lean winter. A third of the time goes to short islands on which everyone begins in the middle of some work, since what comes late in a long piece of work would hardly ever be seen. Nobody is added on the way.
- **Brain.** 17,700 numbers. 64 hidden units look at each of up to 18 places and people in turn, and at the ground and the work near by, with the same weights, so what is learned about one holds for all. 16 units of memory run through time. A notebook keeps which plants agreed with it, where food and water were, and who did it good or harm.
- **Method.** Proximal policy optimisation with generalised advantage estimation, trained back through 32 decisions of memory. The gradient is written by hand and [tested](tests/gradient.rs) against nudged weights.
- **Easy winters first.** Where nobody lives through the winter whatever they do, there is nothing to learn. So seasons begin mild and grow harsher as more people come through them, except on every fourth island.
- **The critic knows more than the brain.** It is used in training only and is told how things really stand at home and with the children. It never tells the brain.
- **What is wanted.** Being fed, watered, warm, unhurt and rested. Conceiving a child counts, and what happens to it counts half for each parent until it is grown. Nothing else is rewarded: no tool, home, store, field, village, land, fire, gift, blow or robbery, and no hint is given.
- **Controls.** `blind` deals out praise and blame at random. `parts` takes away one part of the mind or of the world at a time. `breed` lets peoples breed for generations, and `lottery` lets chance decide whose genes are passed on.

### What the code does for them

A brain is asked some forty times a day. It chooses one of 36 goals and the place or person that it is about, or to go on with what it is at. These things it doesn't have to work out:

- **On offer** is what a body can see or remember and could do now: the best meals in sight, the nearest water, fire, wood, stone and animal, home, family, a hungry child, work that somebody pays for. Whether it is wise is not said. A home of others is on offer to rob only where one can tell that there is food in it.
- **Carried out** by ordinary acts, one a tick, by the rules that hold for all: whoever wants to build a hut fetches the wood, carries it there and sets it, and somebody else can go on where it stopped. The way is found for them.
- **Asked again** when it is done, can't be gone on with, or something happens: a need gets worse, a blow, a child that cries, a hunter, strangers at home.
- **By custom** a village comes about where eight grown people of three families or more live around an empty hut. That becomes their store, and whoever the others know best offers work for what is missing. Nobody has to bring anything or take any work.
- **By themselves** bodies fall asleep on the spot when they are worn out, and doors fall shut.

## The world

Every number has a unit and a source, or a note that it was chosen: see [src/constants](src/constants).

- **Land.** Hills in flat steps with cliffs between them, rivers that find their way to the sea, and pools that rain fills and thirst empties. People can dig, lay earth, set pillars and ladders and turn a river. Paths form where many walk. Soil tires where it is farmed, and a crop that is cared for on worked ground gives four times the food of a wild plant. Trees live, seed, die, run out where they are cut, and grow where somebody plants them. Dry grass carries fire.
- **Climate.** Some islands are warmer or wetter than others, up to 4 C and 15% of the rain, and drift on from there.
- **Seasons.** A year lasts six days. In winter plants rest and wither, and food rots, slower under a roof. One winter in five is much harder. Nights are dark: people see half as far.
- **Life.** Everything alive has a parent or was there on the first day. Hunters live off herds of grazers, which get used to people who do them no harm. Plants, animals and people evolve, and a kind that dies out stays gone. Which plant is poisonous differs from island to island, so nobody can be born knowing.
- **People.** Two parents who both want a child, mothers who nurse, families that own and inherit homes. Some are bold, patient or careful, and what they do often they do better. They can give, steal, rob and break in, make tools, barrels, spears, bows and shields, and put up walls, gates and towers.
- **Whose it is.** Families hold the land that they live and work on, and those of a village hold it together. Posts say so. What grows on land that is plainly somebody's is theirs: others can take it, but whoever sees it thinks less of them.
- **Room.** Buildings stand on a grid: a hut takes one square, a house two by two, a field three by two. So many fit in or work at each thing, five in a hut and two at a plant, and nobody walks through anybody. There is no limit to how many live, only what the land feeds.

### One clock

Everything lives through the same ticks, in the order that `World::step` lays down. [tests/clock.rs](tests/clock.rs) guards it:

- Every rate is given for one tick. Soil, plants and tracks are looked after once in several ticks, for all of those at once, and twice as often comes to the same.
- A year lived one tick at a time ends exactly like one lived in larger steps. The page and the training run the same code.
- Nothing in the world reads another clock. The page's time moves only the picture between two ticks.
- Three lengths belong together: a day of 800 ticks, a year of seasons of six days, and a year of a body's life of 120 ticks. Whoever changes one has to go through all rates.

## Where things are

| | |
| --- | --- |
| [src/world](src/world) | land, water, weather, plants, animals, homes, villages, land that is held |
| [src/agent](src/agent) | bodies, senses, hands, families |
| [src/goals](src/goals) | what is on offer, how a goal is carried out, what makes people look up |
| [src/brain](src/brain) | the network, its genes, the notebook |
| [src/training](src/training) | learning by gradient: teachers, rounds, the critic |
| [src/evolution](src/evolution) | breeding, the exam, moments and surprises |
| [src/planner](src/planner) | people who follow written rules, to compare with |
| [web](web) | the page |
| [results](results) | what the commands printed, as it was |

`cargo test` checks the rules of the world and the gradient in about two minutes. `python web/build.py` builds the page.

## Sources

Walking: Minetti et al. 2002; Soule and Goldman 1972. Ageing: Gurven and Kaplan 2007; Barbi et al. 2018. Bands: Hill et al. 2011. Getting to know each other: Hall 2018. Food and children: Kaplan et al. 2000; Zink and Lieberman 2016. Plant defence: Herms and Mattson 1992. Residents against intruders: Kokko 2006. Rivers: Barnes et al. 2014. Learning: Schulman et al. 2016 and 2017; Kingma and Ba 2015; Ng, Harada and Russell 1999.
