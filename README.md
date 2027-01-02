# Isosim

An island where nobody is told how to live. People land in spring in small bands, with nothing in their hands, and the first winter is less than four days away. Their brains are small recurrent networks that learn by reinforcement what is worth doing. They choose what to set out for, and with whom; hands and legs see to the rest. Families, villages, fields, herds and winter stores come of what they choose.

On islands they never saw, about twice as many of them are alive over a year as of people who follow rules written by hand.

The world, the networks, the gradients and the 3D page are written from scratch, in Rust and plain JavaScript, with one dependency ([rayon](https://github.com/rayon-rs/rayon), for the cores).

![People, huts and fields on an island](docs/village.jpg)

**See it:** download [docs/index.html](docs/index.html) and open it. It is one file of about 9 MB that needs nothing else. It opens on a village that stands already, beside the same island where nobody ever learned. **Day** shows who is at work, on a break, with the family or asleep, and **Family** whose children are hungry and what each home has to eat. The rest is under **More**. Tap someone to read their life so far, go along with them for the day, or see what weighed most in what they just chose. Zoom in on any building, or tap it, and it opens: one sees who is in there and what they do. When something happens for the first time, a card offers to go there, and on the day before winter the page asks which village will come through best. **Seen** keeps the trades and big moments you have come across. The line under the island tells how each group is doing. **Skills** shows a village's buildings and trades as islands with bridges between them: what it has, what it can begin, and what has to come first. **Learning** shows how people live before and after training, **Build** lets you put up buildings and shape the land, and **World** holds the rules. It has not been tried on a real phone yet.

## What came of it

There are three brains, from three different starts. They learned on earlier builds of the island, for more than a hundred million steps each, and were carried over whenever something new could be sensed or done. Since then they had two more lessons: 72 million calmer steps, in which half of what a village gains counts for each of its people, and a contest between islands over four years, which moved how much they want each of 59 things. So they learned to run their village, see below. What has come since, like working hours, they have never practised. They are examined on 48 islands that nobody trained on, for a year of six days:

| People alive for every 100 who landed, over a year | 64 tiles | 96 tiles | 128 tiles | 160 tiles |
| --- | ---: | ---: | ---: | ---: |
| Whatever is possible, by lot | 48 | 45 | 41 | 41 |
| People who follow [rules written by hand](src/planner) | 87 | 87 | 84 | 83 |
| **Trained brains**, mean of three | **168** | **165** | **163** | **163** |
| Each of the three | 179, 161, 165 | 177, 161, 158 | 171, 165, 152 | 173, 161, 156 |

Counting all sizes the same, that is almost twice as many as with the rules (165 against 85). One version earlier it was 184 against 86. About half of that drop comes from the new people and half from the new world: the people of before, put into this same world, reach 174. Even people who choose by lot are 44, where they were 11 before a body needed half as much food and water. The rules were written for a world without the harvest, the boars and snakes, the illnesses and the rule that only the hungry hunt.

Two things to keep in mind. The rules choose every act by themselves and were written mostly for an earlier, simpler version of the island, so they are a modest rival. And a year is short: it ends before the second winter, in which many people starve, see below.

The page shows this as charts under **Learning**, and [results/page](results/page) holds the numbers behind them.

### Plows, harvest and stores

A family's ox pulls the plow, grain ripens once a year and is brought home on sledges, and what a family has too much of goes into the village's store for the winter. People see such work through, and when somebody dies others take it over. Here is what that changes, counted on the same islands with it and without (`CHAIN=0`):

| | Ten days, without | with | Four years, without | with |
| --- | ---: | ---: | ---: | ---: |
| People alive at the end, for 100 who landed | 491 | 321 (give or take 22) | 159 | 216 (27) |
| Begun work that gets finished | 49% | 58% | 44% | 51% |
| Decisions of a grown person in a day | 37 | 26 | 38 | 28 |
| People with a finished home | 25% | 44% | 15% | 36% |
| Children who grow up for each adult who dies | 2.0 | 1.6 | 1.0 | 1.1 |

So a village with them has a third fewer people after ten days, runs more by itself, and has no fewer people after four years. Some of the four-year numbers were counted one step before that version.

All of them are from before villages had limits and homes lasted. A village then took on only so many fields, homes, pens and buildings at each size, so that farming doesn't crowd out everything else. By now it earns those limits, see below. On 48 islands over ten days people spend 14% of their waking time on fields and grain instead of 17%, and a little more on homes. Crafts and mines have not grown by it. It may cost some lives: 303 people against 321 after ten days (give or take 13), and 199 against 236 after four years on 18 islands (29). `GROWN=0` or **World** on the page switches the limits off.

A finished home that people live in stands up to the weather eight times as long as an empty one, and catches fire from a third of the sparks (`LASTING=0` turns both off). Breaking in is as hard as ever. After four years on 36 islands 75% of people have a finished home instead of 40%, and they spend 4.1% of their waking time on homes instead of 5.0%. About as many live (152 against 125, give or take 18), and the time saved has not made more specialists.

### Planners, miners and guards

The one whom a village trusts most plans for it, with others beside it as the village grows. Out of what troubles the people it knows, what it has been through itself, its character and the places it has heard of, it chooses what the village opens next: a granary, ironworks, a mine, a watchtower, oxen or stone houses. For that it calls those who suit the work best, and the village feeds them. News of work goes from mouth to mouth, and whoever stops asks somebody else to go on. Counted on the same 12 islands of 128 tiles without all that and with it:

| | Third year, without | with | Fourth year, without | with |
| --- | ---: | ---: | ---: | ---: |
| People alive on an island | 286 | 214 | 183 | 164 |
| Grown people who starve, in 100 of their days | 6.2 | 5.5 | 3.4 | 3.9 |
| Masons, in 100 grown people | 0 | 2.6 | 0 | 4.5 |
| Carriers | 3.3 | 11.0 | 5.0 | 11.1 |
| Farmers | 56.6 | 45.1 | 60.1 | 45.2 |
| Grown people with an iron tool | 4.7% | 15.0% | 4.7% | 15.4% |
| Begun village work that gets finished | 55% | 59% | 62% | 65% |
| Food in all stores of an island | 48 | 11 | 54 | 9 |

So people do more kinds of work and carry more iron, but fewer are alive, and the stores are emptier. On 24 other islands it was the same: 231 people instead of 295 in the third year (give or take 23), and 191 instead of 242 in the fourth (24). One island of the 36 died out: a famine in its first winter took most of its people, and hunger and wild animals the rest. Without all that none did, but one was down to 7.

Villages differ more from each other, and two planners in the same place would mostly choose differently. But none of this is learned: the choice is a rule that weighs, and whoever is called goes to work without its brain being asked. `PLANNERS=0`, `PASSES=0` and `MINERS=0` turn the three parts off, and the first two can be changed on the page.

### A center for each village, and somebody who mends

Without a center a village may have 14 homes. A hall lets it have 14 more, and there people ask for work and hear what there is to do. Around the hall, above it and below it a village adds one room at a time, the one that it can use most: a stewards' room, a storeroom, a workshop, a cellar, a loft for those without a home, a tower, a vault. Each is good for more homes, and later its walls can be changed to stone. The last that was built falls first when it burns or rots. Zoom in on a hall to look inside, floor by floor.

Maintainers mend doors, homes and fences, finish what was begun and left, and put away what lies about. It takes little skill, so it is a way in for people without a trade. In a count on 18 islands about 3 in 10 homes had a broken door with them, instead of almost 5 in 10.

Counted on the same 12 islands of 128 tiles, each time with planners, miners and guards:

| | Third year, without | with | Fourth year, without | with |
| --- | ---: | ---: | ---: | ---: |
| People alive on an island | 214 | 195 | 164 | 157 |
| Grown people who starve, in 100 of their days | 5.5 | 4.1 | 3.9 | 2.7 |
| Smithies on an island | 0.1 | 0.3 | 0.3 | 0.7 |
| Village work on offer, for 100 days of grown people | 27 | 39 | 29 | 37 |
| Begun village work that gets finished | 59% | 61% | 65% | 69% |
| Grown people with an iron tool | 15.0% | 13.2% | 15.4% | 10.5% |

On 24 other islands 210 people lived instead of 231 in the third year (give or take 19), and 168 instead of 191 in the fourth (16), so the two may cost a few lives. None of the 36 islands died out. Within ten days four villages in ten finish a hall, and hardly any adds more than a tower. By the second year there is about one room to each hall.

Here too the brains learned nothing new: the village offers the work, and whoever has a hand free takes it. `CENTER=0` and `MAINTAINERS=0` turn the two off.

### From ore to smith

A village that opens a mine where there is iron gets a charcoal pit and a smithy with it. Miners bring the iron there, and whoever is called for such work sees it through, but for danger and real need. Every planner now runs its own side: it offers the work there, calls people for it as long as the village can feed them, and loses its seat when too little gets done. Counted on the same 12 islands, each time with all of the above:

| | Third year, without | with | Fourth year, without | with |
| --- | ---: | ---: | ---: | ---: |
| People alive on an island | 195 | 172 | 157 | 140 |
| Villages with a smithy | 7% | 55% | 21% | 69% |
| Masons, in 100 grown people | 3.6 | 6.6 | 3.8 | 5.4 |
| Smiths | 1.4 | 1.6 | 0.9 | 1.8 |
| Grown people with an iron tool | 13.2% | 9.8% | 10.5% | 10.5% |
| Begun village work that gets finished | 61% | 78% | 69% | 76% |
| Grown people who starve, in 100 of their days | 4.1 | 4.1 | 2.7 | 5.0 |

Fewer people were alive each time. By itself that is within chance (give or take 25 and 37), but every piece since the children's rule has cost some. On 24 other islands 193 people live in the third year and 151 in the fourth, against 295 and 242 before there were planners, and **two of the 24 died out** within the four years, where none had before. `IRONWORK=0` and `SIDES=0` turn the two off.

### Bodies, better farming, and villages that rise

These nine pieces came in at once, before the people who live there now. Most of them help when they are counted alone:

- **Bodies:** people need half as much food and water, and have children only when both parents are 90% full. Alone this left 385 people on an island in the fourth year instead of 197. They also carry **backpacks** with food and water for a day.
- **Pace and woods:** people walk two and a half times as fast about their own business, and trees grow back. Walking takes 62% of their day instead of 71%.
- **Fields:** dung, watering and ditches bring a third to a half more grain from a bed, and a village needs fewer fields.
- **Stages:** a village rises from camp to city by its grown people, the rooms of its hall and the upgrades it has. More fields, homes, walls and pens come only with the upgrades for them ([rise.rs](src/constants/rise.rs), [earned.rs](src/constants/earned.rs)).
- **Pots and healers:** one in four deaths used to be poison or illness. A pot boils out most of the poison, and healers bring herbs to those who would die.
- **Daily jobs:** cooks, water carriers, gravediggers and herders do for all what each did alone, and whoever has a craft keeps to it.
- **Walls:** a village that is robbed builds a wall with gates around its center.
- **Mines:** carts bring the ore out on rails and along a track to the store, and iron from a mine needs a smithy.
- **Animals:** wolf packs keep to areas of their own. People hunt by a plan, and whoever is bitten strikes back and calls for help: animals killed about 20 people on an island in three years instead of 40 to 180.

Of 100 villages, so many have had each of these within ten days (48 islands):

| | Before | Now |
| --- | ---: | ---: |
| Stone house | 13 | 67 |
| Granary | 12 | 44 |
| Hall | 36 | 52 |
| Mine | 16 | 41 |
| Smithy | 10 | 26 |
| Somebody who lives as a mason | 25 | 58 |
| as a herder | 18 | 76 |

On 24 islands of 128 tiles over four years (people on an island, mean):

| | Day 4 | Day 10 | After the second winter | Day 16 | After the third winter | Day 24 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Before | 308 | 261 | 208 | 209 | 165 | 119 |
| Now | 382 | 887 | 554 | 635 | 338 | 272 |

So 323 people live in the fourth year instead of 151 (172 more, give or take 38), and no island died out, where two had before.

**But each winter now brings a famine.** An island fills to about 900 people by the second autumn, and far less grain stands in the fields: 650 in the second summer on two islands where 3,000 stood with the old fields. By the end of that winter more than a third of the people are gone, and on 7 of the 24 islands more than half. The third winter takes almost half again.

As before, none of this is learned: these are rules, and the brains are the same. `BURN=1 DRY=1 TOIL=0 BIRTH=.75`, `BACKPACKS=0`, `PACE=1`, `LOGS=0 STUMPS=0 SPARED=0`, `FIELDS=0`, `EARNED=0`, `RISES=0`, `HEALTH=0`, `SERVICES=0`, `KEEPING=0`, `RING=0`, `TRACKS=0`, `ANYFIRE=1`, `HOLDS=0` and `ATTACKS=0` each take a piece out again.

### People who learned to run their village, and days with hours

Somebody who learns from its own luck alone cannot find out what is good for its village, since tending a field or feeding others makes hardly any difference to itself. So the same islands were lived many times over four years, each time with slightly different wishes, and the brains moved toward what left the most days lived well for everybody. No deed was named or rewarded. Counted on 24 other islands of 96 tiles over four years, in the version before the rest of this section:

| | People before | People now |
| --- | ---: | ---: |
| Alive on an island after four years | 215 | 413 (198 more, give or take 34) |
| Killings, in 100 days of life | 1.6 | 0.4 |
| Children who grow up for each adult who dies, years 3 and 4 | 0.77 | 0.87 |
| Starve, in 100 days of life | 5.6 | 7.3 |
| Begun village work that gets finished | 80% | 73% |

They tend fields about twice as much and feed each other more. But they multiply even faster before the second winter, so more of them starve. The people of before are still in [the page](docs/index.html), under **Learning**, as the point at 136 million steps.

With them came seven rules, each counted by itself before they were joined:

- **Minding the way:** every tile of the way makes people want to go there a little less. They walk for 51% of their waking time instead of 66%, and half as many starve. Most of the time won goes into resting and company, and by the third year a third fewer trees are left.
- **Seeing village work through:** whoever works for the village stops for nothing but danger and real need, and it is switched on now.
- **Families:** parents bring a hungry child food before they work for the village, keep enough at home for every mouth, and work longer for each child. Orphans are taken in. Children steal about two thirds less. Grown people steal half as much again.
- **Working hours:** each trade has its hours, with one break for a meal, and everybody who has a home is there by dark. Killings at night fell from 165 to 46 on 12 islands in four years, and a third fewer children starved. A sixth fewer are born.
- **Points:** what a village learns is spent on its next step, and deeper steps cost more. A hall and its rooms bring places for up to seven of 21 steps. So villages come out different: two of them have far less in common than before. Only 28 in 100 have a mine now, where 93 had one.
- **Fields:** a village may keep 10 at the start and up to 40 with all steps of better farming.
- **Protected fields:** the last of those steps. Stone walls, straw mats and dung keep six beds green in winter. On islands where larger villages were given it, 55% fewer starved in the second winter, but over four years as many did. Few villages get that far: 4 of 20 after four years.

**Over four years far more live than one version before.** On 12 islands of 128 tiles, the first half of a count that is still going on, 1,219 people are alive on average in the third year and 993 in the fourth, where the same islands had 417 and 269. That makes 724 more in the fourth year, give or take 80. None died out, and the emptiest had 190 people at its lowest. This counts the new people and all new rules together, so it doesn't say which of them did it.

These are rules that weigh, not something learned. `WAY=0`, `ONWARD=0`, `FAMILIES=0`, `HOURS=0`, `POINTS=0` and `COVERS=0` turn them off, and most can be switched under **World** on the page.

### What they have learned

Something counts as learned only if it is chosen clearly more often than by lot in the situations where it pays, and less where it doesn't. To find out, the same moment is put to the same person twice with one thing changed (`isosim moments`):

| One thing is changed | They | Before | After | By lot | Learned in |
| --- | --- | ---: | ---: | ---: | --- |
| Hungry | eat, or go for food | 43% | 68% | 11% | 3 of 3 |
| Thirsty | drink, or go for water | 0.4% | 49% | 5% | 3 of 3 |
| Tired | lie down to sleep | 16% | 28% | 6% | 3 of 3 |
| Tired, and home is elsewhere | go home to sleep | 6% | 25% | 6% | 3 of 3 |
| One's own child is hungry | give it food | 5% | 22% | 7% | 3 of 3 |
| A stranger is hungry | give them food | 4% | 13% | 7% | 1 of 3 |

Where only one of the three learned something, the numbers are that one's. Feeding one's child got clearer with the last two lessons: before them it was 14%, and two of three. In daily life all three also make a new tool when theirs is blunt.

**Not learned by any:** hunting when hungry, building before a cold night, storing for winter, resting when badly hurt. People do most of them, but not clearly more when it matters. Hunting looks learned in `isosim moments`, where nobody hunts on a full stomach, but that is the rule and not the brain. Much of the work in a village gets done all the same, because whoever began a field or a home is brought back to it: see what the code does for them.

### What doesn't work yet

Much that people can do brings them nothing so far, and they hardly choose it. Most of this was counted on builds that lacked the last few changes.

- **Winters bring famine.** The second winter no longer shrinks most islands, but the third takes 41 of 100 people (1,490 on day 16, 881 on day 18) and the fourth 31, on the same 12 islands. People multiply faster than their stores. What is being tried next is that couples go by the food that is stored for winter.
- **Learning from one's own luck doesn't make villagers.** Longer training taught people to feed themselves, and not to build more homes or stores. Only the two lessons in which the whole village counts moved them to tend fields and feed each other, and even those leave more village work unfinished.
- **Few people are specialists.** In the fourth year 5 of 100 grown people were masons, 11 carried and 2 were smiths, counted two versions before this. Seven villages in ten had a smithy then, but no more people an iron tool for it. Skills on the page shows what each trade lacks.
- **Boats lie idle.** People can build and sail them and fish from them, but they hardly ever set out by themselves.
- **Nobody mines or burns charcoal by their own choice.** Villages send miners, but only 28 in 100 villages have a mine since they have to choose what they spend on, and there is less iron.
- **Many doors stay broken.** After four years 44% of finished homes had a broken door before there were maintainers. With them it is about 3 in 10 in the second week, and it hasn't been counted over years.
- **Fires still take homes.** About one burning home in sixteen gets water, and from one person each. Ten people who are told to save about half of a hut.
- **Wild animals still die out on some islands.** People hunt only when they are hungry (`SPARES=0` lifts that). After three years all four kinds are left on 43 of 48 islands, and on 36 without this rule and without animals that fight back. Without people they last everywhere.

[results/trials.md](results/trials.md) lists what was tried and what came back. Its first part is about an earlier version of the world.

## Train on your computer

You need [Rust](https://rustup.rs). Then:

```sh
git clone https://github.com/Brub539/isometric-agent-sim
cd isometric-agent-sim
cargo run --release train
```

It uses all cores and shows how long a life lasts as the brains learn. Stop it with Ctrl+C whenever you like; the same command goes on where it stopped. `cargo run --release train runs/1 1 until-done` doesn't end after 48 million steps but when people no longer gain by it. At the end it opens the page with your brains in it. `cargo run --release` alone lists everything else it can do.

## How it learns

- **Rounds.** Four teachers, each with six islands of its own, share one brain. After every 12,000 decisions they learn together, one step for all, and life goes on where it was. An island lasts until everyone on it is dead or a year and a half has passed; then others land on a new one. Three quarters of them begin with a landing in spring, the others in a village in a lean winter. A third of the time goes to short islands on which everyone begins in the middle of some work, since what comes late in a long piece of work would hardly ever be seen. Nobody is added on the way.
- **Brain.** 22,500 numbers. 64 hidden units look at each of up to 27 places and people in turn, and at the ground and the work near by, with the same weights, so what is learned about one holds for all. 16 units of memory run through time. A notebook keeps which plants agreed with it, where food and water were, and who did it good or harm.
- **Method.** Proximal policy optimisation with generalised advantage estimation, trained back through 32 decisions of memory. The gradient is written by hand and [tested](tests/gradient.rs) against nudged weights.
- **Easy winters first.** Where nobody lives through the winter whatever they do, there is nothing to learn. So seasons begin mild and grow harsher as more people come through them, except on every fourth island.
- **The critic knows more than the brain.** It is used in training only and is told how things really stand at home and with the children. It never tells the brain.
- **What is wanted.** Being fed, watered, warm, unhurt and rested. Conceiving a child counts, and what happens to it counts half for each parent until it is grown. Nothing else is rewarded: no tool, home, store, field, village, land, fire, gift, blow or robbery, and no hint is given.
- **Lessons for the village.** The last two lessons of the people on the page are not part of `train` yet, so your own training gives you people like those at 136 million steps, who learn from what happens to themselves and their children.
- **Controls.** `blind` deals out praise and blame at random. `parts` takes away one part of the mind or of the world at a time. `breed` lets peoples breed for generations, and `lottery` lets chance decide whose genes are passed on.

### What the code does for them

A brain is asked some 26 times a day, as last counted before people walked faster. It chooses one of 58 goals and the place or person that it is about, or to go on with what it is at. These things it doesn't have to work out:

- **On offer** is what a body can see or remember and could do now: the best meals in sight, the nearest water, fire, wood, stone and animal, home, family, a hungry child, work that somebody pays for. Whether it is wise is not said. A wild animal is on offer only to somebody who is hungry, and a hunt that is under way may be finished. A home of others is on offer to rob only where one can tell that there is food in it.
- **Carried out** by ordinary acts, one a tick, by the rules that hold for all: whoever wants to build a hut fetches the wood, carries it there and sets it, and somebody else can go on where it stopped. The way is found for them.
- **Seen through.** Whoever looks after a field or builds a home goes back to it after a drink, a meal, a night or a fright without choosing again. What somebody leaves undone who dies or falls ill is taken up by those they live with. Real hunger, danger and a crying child come first: then they are asked.
- **Asked again** when it is done, can't be gone on with, or something happens: a need gets worse, a blow, a child that cries, a hunter, strangers at home.
- **Together.** When somebody sets out to drive a herd, the code says who walks where: behind it, at its sides, and at the pen.
- **By custom** a village comes about where eight grown people of three families or more live around an empty hut. That becomes their store. Whoever the others trust most offers work for what is missing and chooses what the village opens next, a plan keeps lanes free and homes with homes, and whoever did a piece of village work well is asked first the next time. Nobody has to bring anything, and whoever thinks little of the planner doesn't come when called.
- **Within limits** that grow with what it has built and opened, a village begins no more fields, homes, pens, walls or buildings. Fields beyond them go wild. Nobody is told what to do instead.
- **As a trade.** Whoever a village asks to be a cook, water carrier, gravedigger, herder or healer goes to it every day by itself, once its own needs are seen to. Hungry people at work eat and drink from what they carry. Most trades have working hours, and after dark people go home.
- **Children first.** Between two pieces of work a parent sees to a hungry child and then to the food at home.
- **The way counts.** What lies further off is wanted a little less, by the same amount for every tile.
- **By themselves** families see to their animals in their spare time, people who tire in deep water make for the nearest shore, bodies fall asleep on the spot when they are worn out, and doors fall shut.

## The world

Every number has a unit and a source, or a note that it was chosen: see [src/constants](src/constants).

- **Land.** Hills in flat steps with cliffs between them, rivers that find their way to the sea, and pools that rain fills and thirst empties. People can dig, lay earth, set pillars and ladders and turn a river. Paths form where many walk. Soil tires where it is farmed, and a crop that is cared for on worked ground gives several times the food of a wild plant. Trees live, seed, die, run out where they are cut, and grow where somebody plants them. Dry grass carries fire.
- **Great land.** A map of 256 by 256 tiles has several islands, lakes, mountain ranges with a few passes, currents in the sea, and rivers that fall over cliffs and end in a delta. Herds cross it twice a year, low land floods in spring, the sea bares flats twice a day, and there are fog, swamps, a desert and dry years. Nobody is told about any of it.
- **Below ground.** Caves open in cliffs, with lakes, ore and coal in them. People can dig tunnels, prop them up, lay rails and push carts on them.
- **Climate.** Some islands are warmer or wetter than others, up to 4 C and 15% of the rain, and drift on from there.
- **Seasons.** A year lasts six days. In winter plants rest and wither, and food rots, slower under a roof. One winter in five is much harder. Nights are dark: people see half as far.
- **Life.** Everything alive has a parent or was there on the first day. Wolves eat boars, boars eat snakes, and snakes kill wolf cubs, so they hold each other back. Whoever strikes one may have its herd, its pack or its mother after them, a boar in a corner charges, and a snake bites whoever treads on it (`STANDS=0` turns that off). Wild cattle get used to people who do them no harm, and can be driven home, penned, bred and taught to pull. Plants, animals and people evolve, and a kind that dies out stays gone. Which plant is poisonous differs from island to island, so nobody can be born knowing.
- **People.** Two parents who both want a child and are both 90% full, mothers who nurse, families that own and inherit homes. Some are bold, patient or careful, and what they do often they do better. They can give, steal, rob and break in, make tools, barrels, spears, bows and shields, build boats and fish, and put up walls, gates, towers, granaries and smithies. They come to like, trust or fear each other, and bodies that nobody buries make others ill.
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

`cargo test` checks the rules of the world and the gradient in a few minutes. `python web/build.py` builds the page. `node web/check/looks.mjs` then lives an island for some days and counts what would spoil the picture on a phone: bodies that reach into each other, people hidden in a crowd, too many bubbles, too many triangles.

## Sources

Walking: Minetti et al. 2002; Soule and Goldman 1972. Ageing: Gurven and Kaplan 2007; Barbi et al. 2018. Bands: Hill et al. 2011. Getting to know each other: Hall 2018. Food and children: Kaplan et al. 2000; Zink and Lieberman 2016. Plant defence: Herms and Mattson 1992. Residents against intruders: Kokko 2006. Rivers: Barnes et al. 2014. Learning: Schulman et al. 2016 and 2017; Kingma and Ba 2015; Ng, Harada and Russell 1999.
