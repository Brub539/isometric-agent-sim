"""Every number the world runs on, with its unit and where it comes from.

Scale. One tile is 100 m across and one level 20 m high. One tick is 3.6 minutes, 400 to a day. One
unit of energy is 100 kJ. The reference body weighs 60 kg.

Marks: [real] taken from a source at this scale, [scaled] a real relation whose size or speed was
changed so that it can be watched, [chosen] a game-design number with no source. Sources are listed
in the README.

Two clocks run faster than the day, both [scaled]: a year of seasons lasts three days, and a year of
a body's life lasts 60 ticks. Without that nobody would see a winter, let alone a grandchild.

The Rust engine keeps the same numbers in ``engine/src/constants.rs``; ``tests/test_parity.py`` fails if
the two ever disagree.
"""
from dataclasses import dataclass, field, replace

# --- ground ------------------------------------------------------------------------
SEA, FRESH, SAND, GRASS, FOREST, MARSH, ROCK, SNOW = range(8)
TERRAIN_NAMES = ("Sea", "Fresh water", "Sand", "Grass", "Forest", "Marsh", "Rock", "Snow")
LEVELS = 10                                 # land terraces above the sea
MIN_SIZE = 16
MAX_STEP = 1                                # one level at a time; two or more is a cliff
SHAPES = ("island", "archipelago", "ring", "ridge")
# Energy to cross each ground relative to a treadmill [real]: light brush 1.2, heavy brush 1.5, bog
# 1.8, loose sand 2.1, 15 cm of soft snow 2.5 (Soule & Goldman 1972, as listed for the Pandolf
# equation). Rock counts as a dirt road, 1.1. Swimming is [chosen].
EFFORT = (4.0, 4.0, 2.1, 1.2, 1.5, 1.8, 1.1, 2.5)
SPEED = (0.35, 0.35, 0.80, 1.05, 0.85, 0.65, 0.90, 0.60)    # [chosen], slower where it costs more

# --- climate -------------------------------------------------------------------------
SEA_TEMPERATURE = 24.0                      # C, yearly mean at the shore [chosen: subtropical]
LAPSE = 1.3                                 # C per level. The real 6.5 C per km would be 0.13 [scaled x10]
YEAR = 1200                                 # ticks [scaled]
SEASON_SWING = 8.0                          # C either side of the mean [chosen: continental]
DAY_SWING = 12.0                            # C between night and noon [real: typical for dry land]
STORM_COOLING = 5.0
STORM_ODDS = 1.0 / 1400                     # per tick [chosen], like the lines below
DROUGHT_ODDS = 1.0 / 7000
LIGHTNING_ODDS = 1.0 / 30                   # per tick of storm
SOIL_EVERY = 40                             # ticks between updates of the soil
FIRE_EVERY = 3
FIRE_LASTS = 5                              # updates
DRY_BELOW = 0.80                            # rain, relative to the yearly mean, at which fickle waters run dry

# --- sunlight --------------------------------------------------------------------------
DAY = 400                                   # ticks from dawn to dawn
DAYLIGHT = 0.6                              # share of the day with the sun up
SUN_SLOPE = 3.0                             # at noon a shadow is a third as long as its hill is high

# --- plants ----------------------------------------------------------------------------
GROWTH = (0.0, 0.0, 0.35, 1.0, 0.85, 0.60, 0.20, 0.08)     # how readily each ground is colonised
PLANT_ENERGY = 40.0                         # units in a full-grown plant, 4 MJ [chosen]
SPROUT = 0.35                               # biomass of a seedling, of 1
ROOTS = 0.12                                # biomass nobody can get at, from which it grows again
WITHERED = 0.04                             # leftovers smaller than this are nothing
PLANT_EVERY = 10                            # ticks between updates of one plant
PLANT_RATE = 0.03                          # logistic growth per tick with everything it needs
PLANT_LIFE = 4000                           # ticks, on average
HARVEST_NUTRIENT = 0.10                     # soil nutrient bound in one unit of new biomass
SEED_SPREAD = 0.85                           # share of sprouts that come up near a living plant, as its kind
SPREAD_REACH = 3                            # tiles
CROWDING = 3.0                              # no kind can be more than one plant in three [real idea: Janzen-Connell]

# --- the hidden facts -----------------------------------------------------------------------
# Eight natures of plant. An island deals them out to eight looks, so nobody can be born knowing
# which look feeds and which one kills. Columns: energy, poison, bitterness, cure, water.
LOOKS = 8
STAPLE, SWEET, ROOT, JUICY, FILLER, POISON, SLY, HEALER, MEAT = range(9)
NATURE_NAMES = ("staple", "sweet", "root", "juicy", "filler", "poison", "sly poison", "healer", "meat")
NATURES = (
    (1.00, 0.0, 0.0, 0.0, 0.0),
    (1.30, 0.0, 0.0, 0.0, 0.0),
    (0.80, 0.0, 0.0, 0.0, 0.0),
    (0.50, 0.0, 0.0, 0.0, 40.0),
    (0.12, 0.0, 0.0, 0.0, 0.0),
    (0.60, 3.0, 1.0, 0.0, 0.0),             # tastes as bad as it is
    (0.90, 1.8, 0.0, 0.0, 0.0),             # tastes fine; the harm comes later
    (0.15, 0.0, 0.7, 1.0, 0.0),             # bitter, and worth it when ill
    (1.60, 0.0, 0.0, 0.0, 0.0),
)
IN_SEASON, OUT_OF_SEASON = 1.5, 0.6         # growth of a plant in and out of its own quarter of the year
FACTS_HOLD = 8000                           # ticks, on average, until one hidden fact changes [chosen: over two lives]

# --- eating --------------------------------------------------------------------------------
# Holling's type II: intake = a * b / (1 + a * h * b) for biomass b. It saturates because handling
# food takes time. The form is [real], the constants [chosen].
SEARCH_RATE = 0.4                           # a, biomass a tick
HANDLING = 10.0                             # h, ticks for one unit of biomass
DETOX = 0.6                                 # share of a poison that the most flexible diet can stomach [chosen]
GUT = 0.9                                   # biomass a reference body can hold undigested
DIGEST = 0.03                               # biomass a tick that reaches the blood
HANDS = 0.6                                 # biomass that can be carried
ROT = 0.0015                                # of a pile, a tick

# --- bodies ----------------------------------------------------------------------------------
LIFE_YEAR = 60                              # ticks of body time [scaled]
MAX_AGE = 5100                              # ticks, 85 years: the end of the Beta curve and of life
ADULT = 840                                 # 14 years
FERTILE_END = 2700                          # 45 years, for females [real: menopause a little later]
BASAL_COST = 0.158                          # units a tick: Kleiber, 3.4 W x 60 kg^0.75 = 73 W [real]
WALK_COST = 0.15                            # units a tile: 2.5 J per kg and metre on the level [real: Minetti 2002]
# Cost of walking up and down one level, a 20% slope, relative to the flat: the polynomial of
# Minetti et al. (2002) at +0.2 and -0.2 [real].
UPHILL, DOWNHILL = 3.151, 0.435
BASE_SPEED = 0.25                           # tiles a tick: 0.12 m/s, a forager's day range of about 7 km [real]
CURRENT = 0.04                              # tiles a tick that a river pushes a swimmer [chosen]
# Gompertz ageing, hunter-gatherer average [real: Gurven & Kaplan 2007]: 0.000147 a year at the
# start, growing 8.6% a year, which doubles it every 8.1 years.
GOMPERTZ_START = 1.47e-4 / LIFE_YEAR
GOMPERTZ_GROWTH = 1.0014343610465155        # exp(0.086 / LIFE_YEAR)
TIRING, RESTING = 1.0 / 400, 1.0 / 150      # tiredness gained walking and lost resting, per tick [chosen]
HEALING = 1.0 / 500                         # of a fatal wound, per tick [chosen]
POISON_OUT = 0.01                           # cleared a tick
POISON_HARM = 0.004                         # of a fatal wound, per tick and unit of poison
POISON_COST = 0.20                          # units a tick and unit of poison

# --- heat and water ------------------------------------------------------------------------------
BODY_TEMPERATURE = 37.0                     # C [real]
COLD_CORE = 33.0                            # C, below which a body takes harm [real: moderate hypothermia near 32]
# Scholander and Irving's model [real]: below a critical air temperature, heat production rises in
# proportion to the gap. A naked human's lies near 27 C; a good coat moves it down.
BARE_CRITICAL, COAT_GAIN = 27.0, 18.0
COMFORT = 8.0                               # C above the critical temperature before sweating starts
SHIVER = 2.0                                # most extra heat, in multiples of the basal rate
WET_CHILL = 6.0                             # C, how much colder it feels in water
WATER_FULL = 100.0                          # 9 litres, 15% of the body: losing it all is fatal [real]
ARRIVE_THIRSTY = 40.0                       # what a grown newcomer has left, so that thirst matters early in every life [chosen]
WATER_LOSS = 0.083                          # a tick: 3 litres a day [real]
SWEAT = 0.02                                # a tick for each degree too hot
DRINK = 8.0                                 # a tick, in or beside fresh water
PARCHED = 0.01                              # of a fatal wound, per tick with no water left
HUDDLE_REACH = 2.5
HUDDLE_WARMTH = 0.4                         # share of the extra heat that company saves [real: 15-53% in animals]

# --- genes -----------------------------------------------------------------------------------------
HACNS1, BIPEDALISM, DIET, BOND, SIZE, COAT, RESISTANCE = range(7)
FACE = 7                                    # the first of four that only show in the face
GENE_NAMES = ("hacns1", "bipedalism", "dietary_flexibility", "social_bonding", "body_size", "coat", "resistance",
              "face1", "face2", "face3", "face4")
BODY_GENES = 7
N_GENES = 11
LIMB_UPKEEP = 0.12                          # what a high hacns1 adds to the basal rate
IMMUNE_UPKEEP = 0.10                        # and a high resistance

# --- senses -----------------------------------------------------------------------------------------
SIGHT = 10                                  # tiles by day, 1 km; half of that in the dark
HEARING = 14.0                              # tiles, for animals
VOICE = 25.0                                # and for calls: 2.5 km [real: whistled speech carries further still]
TRACKS_LAST = 250                           # ticks

# --- social life --------------------------------------------------------------------------------------
REACH = 1.5                                 # tiles, for giving and hitting
MOTHER_REACH = 3.0
CARRIED = 90                                # ticks an infant rides on its mother: 18 months
NURSING = 180                               # ticks a child can live on its mother: 3 years [real]
MILK = 0.10                                 # units a tick
N_CALLS = 3                                 # sounds without a given meaning

# --- reproduction ---------------------------------------------------------------------------------------
MATE_REACH = 2.5
SPECIES_GAP = 0.30                          # mean difference in body genes beyond which two cannot have children
BIRTH_FULL = 0.55                           # a parent must be at least this full
PREGNANCY = 45                              # ticks, 9 months [real]
MOTHER_COST = 10.0                          # paid over the pregnancy
FATHER_COST = 2.0
BIRTH_REST = 210                            # ticks before the same mother can conceive again: 3.5 years [real]
FATHER_REST = 30
MUTATION_RATE = 0.3                         # per gene
MUTATION_SIZE = 0.08
TOURNAMENT = 3
SELECTIONS = ("tournament", "roulette", "rank", "chance")    # chance is no selection at all: the control for drift
CROSSOVERS = ("uniform", "single_point", "two_point")
MUTATIONS = ("gaussian", "uniform", "bit_flip")

# --- disease: susceptible, infected, immune, susceptible again --------------------------------------------
CONTACT_REACH = 1.5
INFECTION = 0.03                            # per tick of contact, for no resistance
SPILLOVER = 1.0 / 200000                    # per forager and tick, from the wild
SICK_FOR = 250
IMMUNE_FOR = 2000
FEVER = 0.25                                # added to the basal rate [real: about 0.1 to 0.13 per C]
SICK_HARM = 0.002                           # of a fatal wound per tick, for no resistance

# --- animals ------------------------------------------------------------------------------------------------
STALKER, CHASER, GRAZER, BOAR = range(4)
ANIMAL_NAMES = ("Stalker", "Chaser", "Grazer", "Boar")
HERD = (STALKER, GRAZER, CHASER, GRAZER, BOAR, GRAZER)     # which kind each animal slot belongs to, repeating
RUN = (0.42, 0.34, 0.30, 0.30)              # tiles a tick
NOTICE = (4.0, 8.0, 3.5, 0.0)               # tiles at which it notices prey, or a threat for the grazer
STAMINA = (14, 45, 25, 40)                  # ticks it can keep running
RECOVER = (120, 90, 20, 40)                 # ticks before it can run again
BITE = (0.45, 0.30, 0.0, 0.25)              # of a wound that kills a reference body
TOUGH = (1.6, 1.2, 0.8, 1.5)                # wounds it can take
MEAT_ON = (0.0, 0.0, 1.0, 1.8)              # biomass left when it is killed
ANIMAL_COST = 0.08                          # units a tick, for the two that hunt
ANIMAL_FULL = 160.0
ANIMAL_BIRTH = 120.0                        # splits its energy with a young one above this
KILL_MEAL = 70.0
KILL_SLEEP = 260                            # ticks a hunter sleeps after a meal
GRAZING = 0.15                              # units a tick for the two that graze
ROAM = 0.12                                 # tiles a tick when nothing is happening
CRY_ODDS = 1.0 / 25
COVER_SIGHT = 2.5                           # tiles from which a stalker in cover can be seen
MOBBING = 3                                 # hunters leave groups this large alone
STRIKE = 0.30                               # wound a reference body can deal an animal
BLOW = 0.08                                 # and another forager, who also drops what it holds
STRUCK_BACK = 0.75                          # share of a blow that comes back: fights hurt both
STRIKE_COST = 0.3                           # units
RETURN_ODDS = 1.0 / 2500                    # per tick, one swims over when a kind has died out

# --- cause and effect, tools and building ------------------------------------------------------------------------
# Each look of plant answers to one treatment, or to none: cracking, soaking or cooking. Which one is a
# hidden fact. Done right, food gives more and loses its poison, a little with every tick of work.
WORK = 0.12                                 # quality gained a tick
SPOIL = 0.04                                # biomass lost a tick by the wrong treatment
BETTER = 0.9                                # what perfect treatment adds to the energy in food [real: cooking adds 0.3 to 0.9]
SAFER = 0.9                                 # and takes from its poison
CATCH, CATCH_RARELY = 0.12, 0.005           # odds a tick of lighting a fire, on the island's right ground and elsewhere
FUEL = 80                                   # ticks one more tick of tending adds
FUEL_FULL = 500
FIRE_REACH = 2.5                            # tiles
FIRE_WARMTH = 10.0                          # C
BURN = 0.06                                 # of a fatal wound per tick in a wildfire
SEEDLING = 0.12                             # biomass used up by planting
BUILDING = 0.02                             # of a shelter, a tick
CRUMBLE = 0.0002                            # lost a tick
SHELTER_WARMTH = 0.6                        # share of the cold, and of the heat, that a finished one keeps out
WORK_COST = 0.08                            # units a tick, for any of these

# --- actions -------------------------------------------------------------------------------------------------
# Rest, eight compass steps, then what hands and mouth can do. EAT takes what is underfoot, or
# failing that what is held.
REST = 0
EAT, DRINK_UP, TAKE, DROP, GIVE, HIT, CRACK, SOAK, COOK, LIGHT, PLANT, BUILD, CALL = range(9, 22)
N_ACTIONS = CALL + N_CALLS                  # 24
ACTION_NAMES = ("Rest", *["Walk"] * 8, "Eat", "Drink", "Take", "Drop", "Give", "Hit", "Crack", "Soak", "Cook", "Light",
                "Plant", "Build", "Call A", "Call B", "Call C")
D = 0.7071067811865476
DX = (0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D)
DY = (0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D)
STEP_X = (0, 1, 1, 0, -1, -1, -1, 0, 1)
STEP_Y = (0, 0, 1, 1, 1, 0, -1, -1, -1)
STEP_TO_ACTION = (6, 5, 4, 7, 0, 3, 8, 1, 2)    # (sign x + 1) * 3 + (sign y + 1) -> action

LIVING, STARVED, OLD, THIRST, EXPOSURE, KILLED, ILLNESS, BURNED, POISONED, FOUGHT = range(10)
DEATH_NAMES = ("alive", "starved", "old age", "thirst", "cold", "animal", "illness", "fire", "poison", "a fight")

# --- what a mind is told -------------------------------------------------------------------------------------------
# Nine places, each described the same way: here, then the eight directions. A lesson about one place
# therefore holds for all of them. Nearness runs from 1 (touching) to 0 (out of sight).
(P_PLANT, P_MEAT, P_FORAGER, P_FACE, P_TRUST, P_MATE, P_FAMILY, P_ANIMAL, P_CRY, P_VOICE, P_TRACK, P_WATER, P_FIRE,
 P_SLOPE, P_BLOCKED, P_SLOW, P_OPEN, P_COVER, P_FOOD_WAS, P_WATER_WAS, P_HARM_WAS, P_HEARTH, P_SHELTER,
 P_UNDERFOOT, P_LIKED, P_FEARED) = (0, 8, 9, 10, 11, 12, 13, 14, 18, 22, 25, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41,
                                    42, 43)
PLACES = 9
PLACE = 44                                  # numbers per place
(S_ENERGY, S_GUT, S_WATER, S_COLD, S_HOT, S_HURT, S_TIRED, S_SICK, S_POISON, S_AGE, S_LIGHT, S_WARM_YEAR, S_STORM,
 S_AIR, S_BLOCKED, S_EFFORT, S_MOVED, S_BITTER, S_SWEET, S_HOLDS, S_PREGNANT, S_READY, S_FEMALE, S_INFANT, S_SWIMS,
 S_PAIN, S_HELPED, S_STRUCK, S_COMPANY, S_BODY, S_WORKED, S_DID) = (*range(30), 36, 37)
SELF = 48                                   # S_BODY: 7 genes if they are told; S_DID: 10 for the last action; then 1
DID = (0, *[1] * 8, 2, 3, 4, 4, 5, 6, 7, 7, 7, 8, 8, 8, 9, 9, 9)   # which of the ten an action counts as
SENSES = PLACES * PLACE + SELF              # 444

# --- the switches ---------------------------------------------------------------------------------------------------
# The last eight are what there is to learn. Switching off ``shuffled_plants``, ``shuffled_places`` or
# ``shuffled_animals`` keeps the world just as hard but makes its facts the same on every island, so that
# instinct can hold them. Without ``hidden_body`` each mind is told its own genes.
PARTS = ("births", "sexes", "ageing", "genes", "social", "sun", "temperature", "thirst", "seasons", "weather", "soil",
         "slopes", "disease", "animals", "shuffled_plants", "shuffled_places", "shuffled_animals", "faces", "hidden_body",
         "calls", "treatments", "building")
(BIRTHS, SEXES, AGEING, GENES, SOCIAL, SUN, TEMPERATURE, THIRSTY, SEASONS, WEATHER, SOIL, SLOPES, DISEASE, ANIMALS,
 SHUFFLED_PLANTS, SHUFFLED_PLACES, SHUFFLED_ANIMALS, FACES, HIDDEN_BODY, CALLS, TREATMENTS, BUILDINGS) = (1 << k for k in range(22))


@dataclass(frozen=True)
class Settings:
    """One kind of world. ``without`` names parts to switch off, so each can be tested by its absence.

    Switching off ``births`` gives the fixed population used for fair comparisons: the dead are
    replaced at once by a grown child of two living members of their team.
    """
    width: int = 32
    height: int = 32
    shape: str = "island"
    slots: int = 48             # most foragers alive at once
    food: int = 300             # most plants at once
    regrow: float = 2.0         # sprouts per tick and thousand tiles of land, averaged over a day
    animals: int = 12           # most animals at once
    without: tuple = field(default=())
    selection: str = "tournament"
    crossover: str = "uniform"
    mutation: str = "gaussian"

    def __post_init__(self):
        if self.width < MIN_SIZE or self.height < MIN_SIZE:
            raise ValueError(f"a world needs at least {MIN_SIZE}x{MIN_SIZE} tiles, got {self.width}x{self.height}")
        if not 1 <= self.slots <= 32767 or not 0 <= self.food <= 32767 or not 0 <= self.animals <= 1000:
            raise ValueError("a world needs 1 to 32767 slots, at most 32767 plants and at most 1000 animals")
        if not 0 <= self.regrow < float("inf"):
            raise ValueError("regrow must be a finite number, zero or more")
        for value, known in ((self.shape, SHAPES), (self.selection, SELECTIONS), (self.crossover, CROSSOVERS),
                             (self.mutation, MUTATIONS), *((part, PARTS) for part in self.without)):
            if value not in known:
                raise ValueError(f"{value!r} is not one of {', '.join(known)}")

    def but(self, **changes):
        return replace(self, **changes)

    @property
    def parts(self):
        """The parts that are on, as bits."""
        return sum(1 << k for k, name in enumerate(PARTS) if name not in self.without)

    def codes(self):
        return (self.parts, SELECTIONS.index(self.selection), CROSSOVERS.index(self.crossover),
                MUTATIONS.index(self.mutation))
