"""Every number the world runs on, and the switches for its parts.

The Rust engine keeps the same numbers in ``engine/src/settings.rs``; ``tests/test_parity.py`` fails
if the two ever disagree.
"""
from dataclasses import dataclass, replace

# --- terrain -----------------------------------------------------------------
WATER, SAND, GRASS, STONE, SNOW = 0, 1, 2, 3, 4
TERRAIN_NAMES = ("Water", "Sand", "Grass", "Stone", "Snow")
LEVELS = 9                                  # land terraces above the sea
MIN_SIZE = 12
MAX_STEP = 1                                # one level at a time; two or more is a cliff

# --- sunlight ----------------------------------------------------------------
DAY = 400                                   # ticks from dawn to dawn
DAYLIGHT = 0.6                              # share of the day with the sun up
SUN_SLOPE = 3.0                             # at noon a shadow is a third as long as its hill is high

# --- food --------------------------------------------------------------------
BERRY, ROOT = 0, 1                          # berries grow on grass, roots on every other soil
GROWTH = (0.0, 0.45, 1.0, 0.35, 0.12)       # how readily something sprouts on each terrain
SEED_SPREAD = 0.6                           # share of sprouts that come up near an existing plant
SPREAD_REACH = 2                            # tiles
FOOD_ENERGY = 30.0

# --- bodies ------------------------------------------------------------------
MAX_AGE = 1500                              # ticks
MATURE = 200
BASAL_COST = 0.14                           # energy per tick for being alive
CHILL_COST = 0.12                           # added in full darkness, less in company
BASE_SPEED = 0.25                           # tiles per tick
SPEED = (0.40, 0.80, 1.20, 0.70, 0.50)      # by terrain
EFFORT = (1.60, 0.60, 0.30, 0.80, 1.00)
MOVE_COST = 0.15                            # energy per tick of walking, times EFFORT
CLIMB_COST = 0.80                           # energy per level climbed
CURRENT = 0.10                              # tiles per tick that a river pushes a swimmer

# --- genes -------------------------------------------------------------------
HACNS1, BIPEDALISM, DIET, BOND = 0, 1, 2, 3
GENE_NAMES = ("hacns1", "bipedalism", "dietary_flexibility", "social_bonding")
N_GENES = 4
LIMB_UPKEEP = 0.05                          # what a high hacns1 adds to the resting rate

# --- senses ------------------------------------------------------------------
SIGHT = 10                                  # tiles by day; half of that in the dark
WINDOW = 4                                  # the close-up is nine tiles across
NEAREST = 4                                 # visible foods reported exactly

# --- social life ---------------------------------------------------------------
HUDDLE_REACH = 2.5
HUDDLE_WARMTH = 0.7                         # share of the chill that good company can take away
VOICE_REACH = 12.0
GIVE_REACH = 3.0
GIVE_SHARE = 0.3                            # of a meal, times the giver's bonding
STRANGER = 0.5                              # affinity outside the family, within the species

# --- reproduction ----------------------------------------------------------------
MATE_REACH = 2.5
BIRTH_COST = 20.0                           # each parent pays this
BIRTH_YIELD = 0.9                           # what is left of it when it reaches the child
BIRTH_FULL = 0.6                            # a parent must be at least this full
BIRTH_REST = 120                            # ticks before the same parent can have another
MUTATION_RATE = 0.3                         # per gene
MUTATION_SIZE = 0.08
TOURNAMENT = 3

SELECTIONS = ("tournament", "roulette", "rank")
CROSSOVERS = ("uniform", "single_point", "two_point")
MUTATIONS = ("gaussian", "uniform", "bit_flip")

# --- actions: rest, then the eight compass steps -----------------------------------
D = 0.7071067811865476
DX = (0.0, 1.0, D, 0.0, -D, -1.0, -D, 0.0, D)
DY = (0.0, 0.0, D, 1.0, D, 0.0, -D, -1.0, -D)
N_ACTIONS = 9
STEP_TO_ACTION = (6, 5, 4, 7, 0, 3, 8, 1, 2)    # (sign x + 1) * 3 + (sign y + 1) -> action

LIVING, STARVED, OLD_AGE = 0, 1, 2

# --- what a forager perceives, in this order -------------------------------------------
SIDE = 2 * WINDOW + 1
CELLS = SIDE * SIDE
SEEN_HEIGHT = 0
SEEN_SLOW = CELLS
SEEN_NEAREST = 2 * CELLS                    # four times: dx, dy, height, worth to this body
SEEN_TOLD = SEEN_NEAREST + 4 * NEAREST      # dx, dy, 1: food a friend can see
SEEN_GROUP = SEEN_TOLD + 3                  # dx, dy, strength, warmth
SEEN_MATE = SEEN_GROUP + 4                  # dx, dy, 1, ready
SEEN_SKY = SEEN_MATE + 4                    # light, time of day, reach of sight
SEEN_GENES = SEEN_SKY + 3
SEEN_BODY = SEEN_GENES + N_GENES            # ten numbers, then the last action
DENSE = SEEN_BODY + 10 + N_ACTIONS          # 215 ordinary numbers up to here
SEEN_BERRIES = DENSE                        # then four close-ups of zeros and ones,
SEEN_ROOTS = SEEN_BERRIES + CELLS           # which the engine stores as bits
SEEN_FRIENDS = SEEN_ROOTS + CELLS
SEEN_RIVALS = SEEN_FRIENDS + CELLS
OBS_SIZE = SEEN_RIVALS + CELLS              # 539


@dataclass(frozen=True)
class Settings:
    """One kind of world. The switches exist so that every part can be tested by its absence."""
    width: int = 32
    height: int = 32
    slots: int = 32             # most foragers alive at once
    food: int = 48              # most plants at once
    regrow: float = 0.25        # sprouts per tick, averaged over a day
    births: bool = True         # True: children are born to parents. False: the dead are replaced.
    sun: bool = True            # False: an endless mild day
    genes: bool = True          # False: everyone has the same average body
    social: bool = True         # False: nobody warns, warms or feeds anyone
    selection: str = "tournament"
    crossover: str = "uniform"
    mutation: str = "gaussian"

    def __post_init__(self):
        if self.width < MIN_SIZE or self.height < MIN_SIZE:
            raise ValueError(f"a world needs at least {MIN_SIZE}x{MIN_SIZE} tiles, got {self.width}x{self.height}")
        if self.slots < 1:
            raise ValueError("a world needs room for at least one forager")
        if not 0 <= self.food <= 32767:
            raise ValueError("food must be between 0 and 32767")
        if not 0 <= self.regrow < float("inf"):
            raise ValueError("regrow must be a finite number, zero or more")
        for value, known in ((self.selection, SELECTIONS), (self.crossover, CROSSOVERS), (self.mutation, MUTATIONS)):
            if value not in known:
                raise ValueError(f"{value!r} is not one of {', '.join(known)}")

    def but(self, **changes):
        return replace(self, **changes)

    def codes(self):
        """The switches as plain numbers, for the engine and for Numba."""
        return (int(self.births), int(self.sun), int(self.genes), int(self.social), SELECTIONS.index(self.selection),
                CROSSOVERS.index(self.crossover), MUTATIONS.index(self.mutation))
