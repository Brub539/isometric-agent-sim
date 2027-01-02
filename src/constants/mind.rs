//! What a mind may do, what it is told, and the switches.

/// Rest, eight compass steps, then what mouth and hands can do right here.
pub const REST: u8 = 0;
/// Eats what lies or grows underfoot.
pub const EAT: u8 = 9;
/// From water that is here, from an animal that stands still for it, or from its bucket.
pub const DRINK_UP: u8 = 10;
/// Gathers food into the hands. Where there is none to take: weapons that lie here, water into its
/// bucket, dung, or a shoot of a tree.
pub const TAKE: u8 = 11;
/// Hands food to whoever it last walked up to, or else to the nearest.
pub const GIVE: u8 = 12;
/// Strikes whoever it last walked up to, or else the nearest. Whoever has a bow shoots at strangers
/// who are out of arm's reach.
pub const HIT: u8 = 13;
/// Works with what is in the hands or else on the ground: see `World::craft`.
pub const MAKE: u8 = 14;
/// Lights a fire, or feeds it.
pub const KINDLE: u8 = 15;
/// Plants a seed out of the hand or a shoot, or tends the plant or the young tree that is here.
pub const FARM: u8 = 16;
/// Builds a home here, or mends the one that stands here, or bars its door.
pub const BUILD: u8 = 17;
/// Shows that it wants a child.
pub const WOO: u8 = 18;
/// Puts by at home: food, or with free hands wood.
pub const LAY_BY: u8 = 19;
/// Strikes the nearest animal within reach.
pub const HUNT: u8 = 20;
/// Strikes the door of others, or a wall; takes a piece of one's own apart.
pub const BREAK: u8 = 21;
/// Lies down to sleep.
pub const SLEEP: u8 = 22;
/// Wins a load to build with: wood where it grows, or else stone.
pub const HEW: u8 = 23;
/// Pours out the bucket: over what burns within reach, or else at its feet.
pub const POUR: u8 = 24;
/// Eats out of the hand.
pub const EAT_HELD: u8 = 25;
/// Digs a load of earth out of the tile it stands on.
pub const DIG: u8 = 26;
/// Puts down the load that one carries, as a heap that anybody can take from.
pub const PUT_DOWN: u8 = 27;
pub const N_ACTIONS: usize = 28;
/// What is done to a tile near by: to put down what one carries, or to set it into the ground as a pillar.
/// These come after all acts that need no such choice.
pub const LAY: u8 = N_ACTIONS as u8;
pub const PROP: u8 = LAY + 1;
/// Sets cuttings of green wood into the ground, where they take root.
pub const SET_TREE: u8 = PROP + 1;
/// Steps into the boat that it wants to use, and out of the one it is in.
pub const BOARD: u8 = SET_TREE + 1;
pub const STEP_OUT: u8 = BOARD + 1;
/// Pulls at an oar.
pub const ROW: u8 = STEP_OUT + 1;
/// Works on a boat with the wood on its shoulder.
pub const SHIPWRIGHT: u8 = ROW + 1;
/// Puts what it carries into a boat, and takes something out.
pub const STOW: u8 = SHIPWRIGHT + 1;
pub const UNSTOW: u8 = STOW + 1;
/// Throws water out of the boat.
pub const BAIL: u8 = UNSTOW + 1;
/// Takes a barrel up into its arms, at home, or sets it down.
pub const CASK: u8 = BAIL + 1;
/// Holds a rod out of a boat; cuts up large fish and rubs salt into the cuts; digs for bait beside the boat; makes a rod.
pub const ANGLE: u8 = 47;
pub const GUT_FISH: u8 = ANGLE + 1;
pub const DIG_BAIT: u8 = GUT_FISH + 1;
pub const TWINE: u8 = DIG_BAIT + 1;
/// Cuts a hole in the ice.
pub const CUT_HOLE: u8 = TWINE + 1;
/// Hands on what it is carrying for the goal CARRY: picks it up where it lies, or puts it down where it is to go.
pub const HAND_ON: u8 = 46;
/// Takes up a body to carry it, opens an animal's body and lays somebody into it, and digs a grave and closes it.
pub const LIFT: u8 = CASK + 1;
pub const WRAP: u8 = LIFT + 1;
pub const INTER: u8 = WRAP + 1;
/// Sets its bucket down, or takes up one that stands within reach, in place of its own if it has one.
pub const SET_BUCKET: u8 = 42;
/// Hands its bucket to whoever is at the same fire, and takes theirs.
pub const PASS_BUCKET: u8 = 43;
/// Below ground: breaks rock at the block one faces, goes into it, sets props where one stands, lays rails there; and
/// out of doors, lifts ore that lies at an entrance or puts it by.
pub const CUT: u8 = CUT_HOLE + 1;
pub const INTO: u8 = CUT + 1;
pub const SHORE: u8 = INTO + 1;
pub const RAIL: u8 = SHORE + 1;
pub const HANDLE: u8 = RAIL + 1;
/// Blows the horn or beats the drum that is at hand.
pub const SOUND: u8 = 44;
/// Sets a piece of the fence of a pen; puts an animal on a rope, or lets it go.
pub const SET_RAIL: u8 = HANDLE + 1;
pub const ROPES: u8 = SET_RAIL + 1;
/// Cuts grass or rakes up straw, and puts it down where the animals are.
pub const MOW: u8 = ROPES + 1;
pub const STACK_HAY: u8 = MOW + 1;
/// Puts food that is here into its pack, and water into the skin.
pub const PACK_UP: u8 = STACK_HAY + 1;

/// A tile and the eight around it.
pub const AROUND: usize = 9;
/// Places that a mind is told of beside the one underfoot, and that its goals can be about.
pub const WAYS: usize = 26;

/// Half of a tile's diagonal: every direction is equally fast.
pub const D: f64 = std::f64::consts::FRAC_1_SQRT_2;
pub const DX: [f64; 9] = [0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D];
pub const DY: [f64; 9] = [0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D];
pub const STEP_X: [i32; 9] = [0, 1, 1, 0, -1, -1, -1, 0, 1];
pub const STEP_Y: [i32; 9] = [0, 0, 1, 1, 1, 0, -1, -1, -1];

/// Causes of death.
pub const LIVING: u8 = 0;
pub const STARVED: u8 = 1;
pub const OLD: u8 = 2;
pub const THIRST: u8 = 3;
pub const EXPOSURE: u8 = 4;
pub const KILLED: u8 = 5;
pub const ILLNESS: u8 = 6;
pub const POISONED: u8 = 7;
pub const FOUGHT: u8 = 8;
pub const BURNT: u8 = 9;
pub const DROWNED: u8 = 10;
// 11 is taken: disease comes with another part of the world.
pub const FELL: u8 = 12;
/// Under fallen rock, in foul air, in water that broke in, or of a fall.
pub const IN_THE_MINE: u8 = 13;
/// Under falling stones, or earth that slid.
pub const CRUSHED: u8 = 14;

/// Tiles by day, 800 m; half of that in the dark.
pub const SIGHT: i32 = 8;

/// What a mind is told: the tile underfoot and the places it could go to, each described the same
/// way, so that a lesson about one holds for all. What is there counts for less the more the way
/// there costs.
/// The last is what one is at already.
pub const PLACES: usize = 2 + WAYS;
pub const PLACE: usize = 145;
/// Eight looks of plant, and meat.
pub const P_PLANT: usize = 0;
/// From the notebook: is what grows here liked?
pub const P_LIKED: usize = 9;
/// People: that there is one, whether it gave to me or struck me, and what it is to me.
pub const P_FORAGER: usize = 10;
pub const P_TRUST: usize = 11;
pub const P_MATE: usize = 12;
pub const P_MOTHER: usize = 13;
pub const P_CHILD: usize = 14;
pub const P_KIN: usize = 15;
pub const P_HUNGRY: usize = 16;
pub const P_LADEN: usize = 17;
pub const P_SICK: usize = 18;
/// A hunter or a grazer.
pub const P_ANIMAL: usize = 19;
pub const P_WATER: usize = 21;
pub const P_FIRE: usize = 22;
/// Stones for tools, and wood or reeds to build with.
pub const P_STONE: usize = 23;
pub const P_WOOD: usize = 24;
/// A home and how strong it is, food stored in it, and whether it is one's own.
pub const P_HOME: usize = 25;
pub const P_STORE: usize = 26;
pub const P_MINE: usize = 27;
/// The ground.
pub const P_SLOW: usize = 28;
pub const P_COVER: usize = 29;
pub const P_UNDERFOOT: usize = 30;
/// How cheap the way there is, and whether it leads nowhere in particular: on into the unknown, or
/// away from danger.
pub const P_NEAR: usize = 31;
pub const P_ONWARD: usize = 32;
/// Whether the place is only remembered, how long ago it was seen, and what was there.
pub const P_RECALLED: usize = 33;
pub const P_AGO: usize = 34;
pub const P_FOOD_WAS: usize = 35;
pub const P_WATER_WAS: usize = 36;
pub const P_HARM_WAS: usize = 37;
/// How many grown members of the household are in a home, and whether its door is being struck.
pub const P_GUARDS: usize = 38;
pub const P_RAIDED: usize = 39;
/// Someone there is asleep.
pub const P_ASLEEP: usize = 40;

/// Weapons of whoever is there, whether a shield there is turned towards me, the odds that my arrow
/// would hit there, and whether weapons lie on the ground.
pub const P_SPEAR: usize = 41;
pub const P_BOW: usize = 42;
pub const P_SHIELD: usize = 43;
pub const P_COVERED: usize = 44;
pub const P_SHOT: usize = 45;
pub const P_ARMS: usize = 46;

/// What people raised there: how high it is, how much of it is stone, and how sound its door is.
pub const P_RISE: usize = 47;
pub const P_MASONRY: usize = 48;
pub const P_GATE: usize = 49;
/// How many of its four sides are closed to strangers, and whether two that face each other are.
pub const P_SIDES: usize = 50;
pub const P_BETWEEN: usize = 51;
/// How little ground a stranger could reach from there without a climb: 0 for the open.
pub const P_YARD: usize = 52;
/// How much warmer walls keep it, and whether the wind blows from there to here, or the other way.
pub const P_LEE: usize = 53;
pub const P_WIND: usize = 54;
/// How well one knows whoever is there. Signs on the ground there of people one knows, oneself among
/// them, and of strangers; and strangers seen there before.
pub const P_KNOWN: usize = 65;
pub const P_OURS: usize = 66;
pub const P_THEIRS: usize = 67;
pub const P_THEIRS_WAS: usize = 68;
/// Somebody there was struck just now; and somebody there just struck another, the more so the better
/// I know whoever was hit.
pub const P_WRONGED: usize = 70;
pub const P_WRONGS: usize = 71;
/// How loud a hungry child of mine cries there.
pub const P_CRIES: usize = 72;

/// Whether iron can be broken out of the rock there, how bare the ground is trodden, and how many barrels
/// stand there.
pub const P_ORE: usize = 73;
pub const P_WORN: usize = 74;
pub const P_BARRELS: usize = 75;

/// Whether this is what one is at, how far that has come, and how many others are at something there.
pub const P_AT_IT: usize = 82;
pub const P_DONE: usize = 83;
pub const P_OTHERS: usize = 84;
/// Whoever is there wants a child; and what sort of thing that one is at: see SORTS.
pub const P_WOOS: usize = 85;
pub const P_IS_AT: usize = 86;
/// Heaps of wood, stone and ore that lie there.
pub const P_HEAP_WOOD: usize = 92;
pub const P_HEAP_STONE: usize = 93;
pub const P_HEAP_ORE: usize = 94;
/// How much wood that home still takes until its next step stands.
pub const P_LACKS: usize = 95;
/// Whose it is: the family's, the village's, or that of others. How much food is due to one there, and how
/// much is free for all of the village.
pub const P_FAMILYS: usize = 96;
pub const P_VILLAGES: usize = 97;
pub const P_OTHERS_OWN: usize = 98;
pub const P_DUE: usize = 99;
pub const P_SPARE: usize = 100;
/// Of work that is offered there: the pay, how long such a piece usually takes, and whether it is paid by the time.
pub const P_PAY: usize = 101;
pub const P_TAKES: usize = 102;
pub const P_BY_TIME: usize = 103;
/// How much of the land there is that of one's own family and those it lives with, and how much that of others; and how plain a
/// post there is that says so, of its own or of others.
pub const P_OWN_LAND: usize = 104;
pub const P_THEIR_LAND: usize = 105;
pub const P_OWN_POST: usize = 106;
pub const P_THEIR_POST: usize = 107;
/// A boat there: how large it is. Whether the way there leads over water, how far the wind helps on it, below 0 against
/// one, and how full of goods the boat there is.
pub const P_BOAT: usize = 110;
pub const P_ACROSS: usize = 111;
pub const P_TAIL: usize = 112;
pub const P_CARGO: usize = 113;
/// What the fish are worth that a boat there could go to.
pub const P_FISH: usize = 114;
/// The dead: how large a body lies there, and how large an animal's; how strongly the air smells of them, and how far
/// the ground is fouled.
pub const P_BODY: usize = 130;
pub const P_CARCASS: usize = 131;
pub const P_REEK: usize = 132;
pub const P_FOUL: usize = 133;
/// How much grain stands there or lies there, and how ripe that is: 1 for ripe or cut.
pub const P_GRAIN: usize = 108;
pub const P_RIPE: usize = 109;
/// A way below ground, or half of one where ore only stains the grass; how long it takes to the ore behind it, and how
/// likely the roofs on the way are to come down; and what the ore is good for.
pub const P_ENTRANCE: usize = 115;
pub const P_DEEP: usize = 116;
pub const P_RISK: usize = 117;
pub const P_FUEL: usize = 118;
pub const P_METAL: usize = 119;
pub const P_KEEPS: usize = 120;
pub const P_TREASURE: usize = 121;
/// Of whoever is there: how one likes them and is in awe of them, how they like and fear oneself, what others think of
/// them, how much better they are at their best trade, and whether they are one's master or one's helper.
pub const P_LIKED_ONE: usize = 122;
pub const P_AWE: usize = 123;
pub const P_LIKES_ME: usize = 124;
pub const P_FEARS_ME: usize = 125;
pub const P_NAMED: usize = 126;
pub const P_BETTER: usize = 127;
pub const P_MASTER: usize = 128;
pub const P_HELPER: usize = 129;
/// One of the core buildings stands there, or could: a granary, a charcoal pit, a smithy, a watchtower. How much of it stands;
/// loads of charcoal and iron blades that lie there; a horn; and a drum.
pub const P_CORES: usize = 134;
pub const P_STANDS: usize = 138;
pub const P_COAL: usize = 139;
pub const P_BLADES: usize = 140;
pub const P_HORN: usize = 141;
pub const P_DRUM: usize = 142;

/// The animal there is a boar, or a snake.
pub const P_BOAR: usize = 143;
pub const P_SNAKE: usize = 144;

/// The grazer there: how used to people it is, whether it is young, whether it has milk, and how many
/// stand with it. And the grass and the dung on that ground.
pub const P_CALM: usize = 55;
pub const P_YOUNG: usize = 56;
pub const P_IN_MILK: usize = 57;
pub const P_HERD: usize = 58;
pub const P_GRASS: usize = 59;
pub const P_DUNG: usize = 60;
/// How badly wounded the grazer there is, 1 for about to fall.
pub const P_BLEEDS: usize = 69;
/// How much wood stands there, how hard the ground burns, how well it has been worked, and how rich
/// its soil looks.
pub const P_TREES: usize = 61;
pub const P_BLAZE: usize = 62;
pub const P_TILLED: usize = 63;
pub const P_SOIL: usize = 64;

/// How much higher than here the ground is there, how much of it is firm enough to build on, the pillars in
/// it, how much water runs by, how wet the soil is, and how many of the sides are one's own home or
/// something that one's family raised.
pub const P_HEIGHT: usize = 76;
pub const P_FIRM: usize = 77;
pub const P_PROPS: usize = 78;
pub const P_RUNS: usize = 79;
pub const P_DAMP: usize = 80;
pub const P_JOINS: usize = 81;

/// And what it feels of itself.
pub const SELF: usize = 115;
pub const S_ENERGY: usize = 0;
pub const S_GUT: usize = 1;
pub const S_WATER: usize = 2;
pub const S_COLD: usize = 3;
pub const S_HOT: usize = 4;
pub const S_AIR: usize = 5;
pub const S_HURT: usize = 6;
pub const S_PAIN: usize = 7;
pub const S_TIRED: usize = 8;
pub const S_SICK: usize = 9;
pub const S_POISON: usize = 10;
pub const S_BITTER: usize = 11;
pub const S_SWEET: usize = 12;
pub const S_AGE: usize = 13;
pub const S_INFANT: usize = 14;
pub const S_FEMALE: usize = 15;
pub const S_READY: usize = 16;
pub const S_PREGNANT: usize = 17;
pub const S_COMPANY: usize = 18;
pub const S_LIGHT: usize = 19;
/// How warm these days are, whatever the hour and the place.
pub const S_SEASON: usize = 20;
pub const S_STORM: usize = 21;
pub const S_BLOCKED: usize = 22;
pub const S_MOVED: usize = 23;
pub const S_SWIMS: usize = 24;
pub const S_HOLDS: usize = 25;
pub const S_TOOL: usize = 26;
pub const S_HELPED: usize = 27;
pub const S_STRUCK: usize = 28;
pub const S_ATE: usize = 29;
pub const S_WORKED: usize = 30;
/// Always 1.
pub const S_ONE: usize = 31;
/// Whom a gift or a blow would go to: how hungry, one's own child, of the family, and how it treated me.
pub const S_FEEDS: usize = 32;
pub const S_FEEDS_CHILD: usize = 33;
pub const S_FEEDS_KIN: usize = 34;
pub const S_FEEDS_TRUST: usize = 35;
/// Whom a blow would land on: how much it holds, of the family, and how it treated me.
pub const S_FACES: usize = 36;
pub const S_FACES_KIN: usize = 37;
pub const S_FACES_TRUST: usize = 38;
/// What is in the store of the strangers whose door is within reach, and how many are in there.
pub const S_RAIDS: usize = 39;
pub const S_GUARDS: usize = 40;
/// How much that door withstands, or one's own when at home, and how much wood is by the wall there.
pub const S_DOOR: usize = 41;
pub const S_WOOD: usize = 42;
/// Whoever a blow would land on is asleep, and how wet one's own skin is.
pub const S_FACES_ASLEEP: usize = 43;
pub const S_SOAKED: usize = 44;
/// How much of a load of wood and of stone it carries.
pub const S_TIMBER: usize = 53;
pub const S_ROCK: usize = 54;
/// The grazer that a blow would land on: that there is one, how used to people it is, whether it is
/// young, whether it has milk, how fat it is, and how many stand with it.
pub const S_PREY: usize = 55;
pub const S_PREY_CALM: usize = 56;
pub const S_PREY_YOUNG: usize = 57;
pub const S_PREY_MILK: usize = 58;
pub const S_PREY_FAT: usize = 59;
pub const S_PREY_HERD: usize = 60;
/// How much dung it carries, how sound its pail is and how much water is in it, whether it carries a
/// shoot, and how much fire there is within reach.
pub const S_DUNG: usize = 61;
pub const S_PAIL: usize = 62;
pub const S_CARRIES: usize = 63;
pub const S_SHOOT: usize = 64;
pub const S_BLAZE: usize = 65;

/// How sound the spear, the bow and the shield are that it carries, and how full the quiver is.
pub const S_SPEAR: usize = 45;
pub const S_BOW: usize = 46;
pub const S_SHIELD: usize = 47;
pub const S_ARROWS: usize = 48;
/// An arrow struck me just now; how many strangers could hit me with an arrow now, and how many
/// with a blow; and whether any of those stands where my shield does not cover me.
pub const S_SHOT: usize = 49;
pub const S_BOWS: usize = 50;
pub const S_FOES: usize = 51;
pub const S_BARE: usize = 52;

/// How well one knows whomever a blow would land on, and how many grown people are in view
/// that one knows, and that one doesn't.
pub const S_FACES_KNOWN: usize = 66;
pub const S_FRIENDS: usize = 67;
pub const S_STRANGERS: usize = 68;
/// Whether the days grow warmer or colder.
pub const S_TURNS: usize = 69;
/// How badly wounded the grazer is that a blow would land on, 1 for about to fall.
pub const S_PREY_BLEEDS: usize = 70;
/// How loud its own hungry children cry within earshot.
pub const S_CRIES: usize = 71;
/// Whether the sun climbs, 1 at dawn, or sinks, -1 at dusk.
pub const S_SUN: usize = 72;

/// How much of a load of ore it carries, how far that is smelted or its stone cut, whether the edge of
/// its tool is iron, and how many points for arrows it has.
pub const S_ORE: usize = 73;
pub const S_CUT: usize = 74;
pub const S_IRON: usize = 75;
pub const S_POINTS: usize = 76;
/// How much of a load of earth.
pub const S_EARTH: usize = 77;

/// Why it thinks again, one for each reason, how long it has been at what it is at, and what it is like:
/// bold, patient, careful.
pub const S_WHY: usize = 78;
pub const S_SINCE: usize = 85;
pub const S_BOLD: usize = 86;
pub const S_PATIENT: usize = 87;
pub const S_CAREFUL: usize = 88;
/// How practised it is in each trade.
pub const S_TRADES: usize = 89;
/// The hour, from 0 at dawn to 1 at the next, and how much of a day is left until it is dark, or by night until
/// it is light.
pub const S_HOUR: usize = 94;
pub const S_UNTIL_DARK: usize = 95;
pub const S_UNTIL_LIGHT: usize = 96;
/// It is in a boat; how hard the wind blows; and how full of water its boat is.
pub const S_ABOARD: usize = 97;
pub const S_WIND: usize = 98;
pub const S_HULL: usize = 99;
/// How good a pickaxe it has, how much of a load of ore from below it carries, and whether it is below ground.
pub const S_PICK: usize = 100;
pub const S_LODE: usize = 101;
pub const S_BELOW: usize = 102;
/// How people like and how they fear one, and whether one is somebody's helper.
pub const S_NAMED: usize = 103;
pub const S_DREADED: usize = 104;
pub const S_LEARNS: usize = 105;
/// How strongly it smells of the dead here, how far fouled ground has got into it, and whether it carries a body.
pub const S_REEK: usize = 106;
pub const S_STEEPED: usize = 107;
pub const S_BEARS: usize = 108;
/// How much of a load of charcoal it carries, whether it has a horn, how loud an alarm still rings in its ears, and
/// whether somebody of its own village sounded that.
pub const S_COAL: usize = 109;
pub const S_HORN: usize = 110;
pub const S_ALARM: usize = 111;
pub const S_OUR_ALARM: usize = 112;
/// How many animals its family has around its home, and how much of the fence of its pen stands.
pub const S_HERD: usize = 113;
pub const S_PEN: usize = 114;

/// The switches. Each part of the world can be tested by its absence.
pub const AGEING: u32 = 1 << 0;
pub const NIGHT: u32 = 1 << 1;
pub const TEMPERATURE: u32 = 1 << 2;
pub const THIRSTY: u32 = 1 << 3;
pub const WEATHER: u32 = 1 << 4;
pub const SOIL: u32 = 1 << 5;
pub const COMPANY: u32 = 1 << 6;
pub const HUNTERS: u32 = 1 << 7;
pub const DISEASE: u32 = 1 << 8;
/// What a look means and which waters last differ from island to island.
pub const HIDDEN_FACTS: u32 = 1 << 9;
/// Plants and animals evolve.
pub const ARMS_RACE: u32 = 1 << 10;
/// Rare looks of plant and rare markers of foragers have it easier.
pub const RARITY: u32 = 1 << 11;
/// The climate wanders.
pub const CLIMATE: u32 = 1 << 12;
/// The things hands can do, each with all that follows from it.
pub const TOOLS: u32 = 1 << 13;
pub const FIRE: u32 = 1 << 14;
pub const FARMING: u32 = 1 << 15;
pub const GIFTS: u32 = 1 << 16;
pub const FIGHTING: u32 = 1 << 17;
pub const HOMES: u32 = 1 << 18;
/// Doors can be broken.
pub const RAIDS: u32 = 1 << 19;
/// Only sleep takes tiredness away.
pub const SLEEPING: u32 = 1 << 20;
/// Rain wets the skin, and wind blows away its warmth.
pub const EXPOSED: u32 = 1 << 21;
/// Walls, doors and towers.
pub const WALLS: u32 = 1 << 22;
/// Spears, bows and shields.
pub const WEAPONS: u32 = 1 << 23;
/// Grazers eat gardens and what lies in the open, get used to people, give milk and dung, and live
/// by the grass of the season.
pub const HERDS: u32 = 1 << 24;
/// Wood runs out where it is cut and trees can be planted, ground that is worked stays worked for a
/// while, fire spreads, and water can be carried.
pub const STOCKS: u32 = 1 << 25;
/// People know those they live beside, and see the signs that others leave on the ground.
pub const GROUPS: u32 = 1 << 26;
/// Food can be buried, and only who knows the place finds it again.
pub const PITS: u32 = 1 << 27;
/// People dig, build up ground, set pillars and turn rivers.
pub const EARTHWORKS: u32 = 1 << 28;
/// People differ: what they have practised, and how careful, bold and patient they are.
pub const NATURE: u32 = 1 << 29;
/// People who live around an empty hut make it their store, bring what is to be kept and offer work for pay.
pub const VILLAGES: u32 = 1 << 30;
/// Land is worth something to the family that holds it, and posts say whose it is.
pub const LAND: u32 = 1 << 31;
/// All of them.
pub const EVERY_PART: u32 = u32::MAX >> (32 - PARTS.len());
pub const PARTS: [&str; 32] = [
    "ageing",
    "night",
    "temperature",
    "thirst",
    "weather",
    "soil",
    "company",
    "hunters",
    "disease",
    "hidden_facts",
    "arms_race",
    "rarity",
    "climate",
    "tools",
    "fire",
    "farming",
    "gifts",
    "fighting",
    "homes",
    "raids",
    "sleep",
    "exposure",
    "walls",
    "weapons",
    "herds",
    "stocks",
    "groups",
    "pits",
    "earthworks",
    "nature",
    "villages",
    "land",
];
