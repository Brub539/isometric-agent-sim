//! One world: its state, and one tick of it.
//!
//! Only `+ - * /`, square roots and comparisons touch the state, and all chance comes from the
//! world's own integer generator. So a seed gives the same history, to the last bit, on every
//! machine.

use crate::agent::crowd::Crowd;
use crate::agent::known::Known;
use crate::agent::regard::Regard;
use crate::agent::views::{Marks, Thing, Views, NOTHING};
use crate::agent::Agents;
use crate::columns::{find, AsColumn, Column};
use crate::rng::Rng;
use crate::settings::*;
use crate::world::below::Below;
use crate::world::climate::climate_of;
use crate::world::cores::usual_facts;
use crate::world::paths::Paths;
use crate::world::holds::Holds;
use crate::world::goods::Lot;
use crate::world::rounds::Round;
use crate::world::ladders::Ladder;
use crate::world::passage::Step;
use crate::world::limits::usual_limits;
use crate::world::resting::Resting;
use crate::world::vaults::Vault;
use crate::world::posts::{Post, NO_POST};
use crate::world::shores::Shores;
use crate::world::signs::Signs;
use crate::world::squares::usual_size;
use crate::world::terrain::{Grid, Land};
use crate::world::holes::Holes;
use crate::world::shoals::Fishery;
use crate::world::winds::Air;
use crate::world::{Animals, Arms, Boats, Bodies, Buckets, Event, Homes, Jobs, Plants, Sites, Teams, Tiles, Villages, Works};

/// A copy goes on just as the world itself would.
#[derive(Clone)]
pub struct World {
    pub set: Settings,
    pub map: Land,
    /// What lies under it.
    pub below: Below,
    pub tiles: Tiles,
    pub plants: Plants,
    pub animals: Animals,
    pub homes: Homes,
    pub arms: Arms,
    pub works: Works,
    pub buckets: Buckets,
    /// Buckets can be set down, handed on and emptied where one wants, and people can answer a fire. Without it they
    /// weave, fill and pour as they did before.
    pub has_buckets: bool,
    /// How many times as often as usual sparks fly from the fires of people: 1, or more where fires are practised.
    pub sparks: f64,
    pub sites: Sites,
    pub bodies: Bodies,
    /// Whether the dead stay and rot, and what follows from that. Without it they are gone at once, as before.
    pub decays: bool,
    /// What a watcher has them all do with their dead: AS_THEY_CHOOSE, or one of the customs beside it.
    pub custom: u8,
    /// Do villages offer work for the dead to be buried safely?
    pub burials_paid: bool,
    /// How often people and animals have fallen ill, by where it came from.
    pub ills: [u32; SOURCES],
    pub beast_ills: [u32; SOURCES],
    /// Squares across and deep that each building takes, by its number in SIZES, and whether the grid is in
    /// force: without it people build as they did before there was one.
    pub sizes: [[u8; 2]; BUILDINGS],
    /// What nature may put on this map, as bits: see constants/wonders.rs.
    pub wonders: u32,
    /// Who eats whom among the animals, and how fast. CIRCLE=0 is a world with wolves and cattle only.
    pub circle: Circle,
    /// Do people leave wild animals alone unless they are hungry? See world/wary.rs. SPARES=0 turns it off, and without the
    /// circle it does nothing.
    pub spares: bool,
    /// Do animals come to the help of their own and turn on whoever hurts them? See world/stands.rs. STANDS=0 turns it off. How
    /// often each kind has struck somebody so.
    pub stands: bool,
    pub charges: [u32; ANIMALS],
    /// How many other grown wolves a wolf has around it at most before no more are born there, and the young go elsewhere. See
    /// world/packs.rs. 0: as many as find food; HOLDS=0 turns it off.
    pub pack_size: usize,
    /// Who goes for whom together, see src/attack, and whether people set about a hunt like that at all: ATTACKS=0 turns it off. How
    /// attacks ended, by `End`, what people did in them, by `Move`, and how many ran from the side of others, for whoever counts.
    pub attacks: Vec<Option<crate::attack::Attack>>,
    pub scripted: bool,
    pub attack_ends: [u32; crate::attack::ENDS],
    pub moves_made: [u32; crate::attack::MOVES],
    pub ran_away: u32,
    /// How many times BASE_SPEED people walk, see `World::brisk`. PACE=1 is a world as it was before.
    pub walks_at: f64,
    /// How much a tile of the way counts against going somewhere, when people choose. WAY=0 is a world where only what they have
    /// learned does.
    pub minds_way: f64,
    /// Does a piece of firewood cut from a tree take no more than one from the shoulder, a quarter of a load? LOGS=0 is a world
    /// where a fire took a whole load each time that somebody fed it from a tree.
    pub saves_wood: bool,
    /// Do stumps put out shoots, and is young wood left standing? STUMPS=0 and SPARED=0 turn these off.
    pub stumps: bool,
    pub spares_young: bool,
    /// How full both parents have to be before they have a child, from 0 to 1. BIRTH sets it for a trial.
    pub birth_full: f64,
    pub teams: Teams,
    /// Each mine that a village works, with its cart and its track to the store, see world/tracks.rs, and whether villages
    /// build any: TRACKS=0 turns it off.
    pub lines: Vec<crate::world::tracks::Line>,
    pub tracks: bool,
    /// What people are about who move a herd together, see world/drives.rs, and whether they do that at all: DRIVES=0 turns it
    /// off, and HUNTS=1 has them hunt like that as well.
    pub plans: Vec<Option<crate::world::drives::Plan>>,
    pub drives: bool,
    pub hunts: bool,
    /// Does each family see to its animals by itself in its spare time? FARMS=0 turns it off.
    pub farms: bool,
    /// How plans ended, by `Why`, and how many cattle that brought into pens, for whoever counts.
    pub drive_ends: [u32; 12],
    /// Why none could be made.
    pub drive_refused: [u32; 12],
    pub drive_got: u32,
    /// Cattle that families gave to others who had none.
    pub given: u32,
    /// Herds that neighbours took on when the last of a family had died.
    pub handed_down: u32,
    /// Do people get animals to work for them? See world/teams.rs. DRAFT=0 turns it off.
    pub drafts: bool,
    /// Is every family with a home given a team? For whoever watches, and for trials.
    pub gives_teams: bool,
    /// How many of each kind have died so far: eaten by each kind, starved, and of old age.
    pub fates: [[u32; ANIMALS + 3]; ANIMALS],
    pub on_grid: bool,
    /// The plan of villages is in force, and what each quarter of it is for: see world/plan.rs.
    pub on_plan: bool,
    pub quarters: Vec<u8>,
    /// Whether winds turn with the seasons and there are boats: without it the wind is one, and nobody builds any.
    pub boating: bool,
    pub air: Air,
    /// Fish in open water, and whether there are any: for trials, FISH=0 leaves them out.
    pub fishery: Fishery,
    pub holes: Holes,
    pub boats: Boats,
    pub next_boat: i32,
    pub shores: Shores,
    /// What grows belongs to those who hold the land.
    pub keeps_growth: bool,
    /// Do fields ripen all at once at the end of summer? Else what is tended can be eaten all year. It is part of the
    /// chain from field to winter, see `set_chain`.
    pub harvests: bool,
    /// Grain is kept for when it is needed: as long as there is anything else people leave it on the stalk, in their arms and under
    /// the roof, see world/harvest.rs. KEEPS=0 for a world where it is eaten like leaves.
    pub keeps_grain: bool,
    /// How many times as much grain as other food goes into one's arms, and how many handfuls of ears are cut at a time. SHEAVES, CUTS.
    pub sheaves: f64,
    /// Ticks after which somebody at work thinks of a partner in reach. ASKS.
    pub asks: i32,
    /// Beds that a family looks after for each of its mouths. BEDS.
    pub beds: f64,
    /// How full, of 1, people are who leave grain for later. NEEDS.
    pub needs: f64,
    /// People who live in the home on each tile, counted now and then.
    pub mouths: Vec<u16>,
    /// How many times as much grain as other food fits under a roof. PACKS.
    pub packs: f64,
    pub cuts: f64,
    /// Who stands at the door of a full store or home of its own gets food from there. DOORS=0: it has to wait outside.
    pub hands_out: bool,
    /// People see a piece of work through that they chose, see world/chores.rs. CHORES=0: they make up their minds about every step.
    pub has_chores: bool,
    /// Work that somebody began and cannot go on with, for others to take over. HEIRS=0: nobody does.
    pub left_work: Vec<crate::world::chores::Left>,
    pub has_heirs: bool,
    /// For trials: how often work was gone on with, how often taken over from somebody who had left it, how often that by somebody under
    /// twenty, how much was left, and how many helped with what the whole village needed.
    pub resumed: [u32; 5],
    /// For trials: what startled people who were at paid work: a blow or a thief, and the alarms of goals/breaks.rs in their order.
    pub startled: [u32; 8],
    /// For trials, what became of food: leaves picked, grain grown, picked, fallen, rotted, food eaten, grain eaten in all,
    /// off the field, out of hands, off a heap. The last three: dung carried to beds, dung from the homes, and
    /// buckets poured on beds.
    pub ledger: [f64; 20],
    /// With a harvest: the share of what a field gains that it gives as leaves all summer, and not as grain.
    pub summer: f64,
    /// Villages pay for work in the fields: by the day for tending them, and by the load for bringing the grain in.
    pub pays_farmers: bool,
    /// Villages send people to bring ripe grain from the fields to the store. CARRIES=0: everybody brings in their own.
    pub sends_carriers: bool,
    /// How work is passed on, see world/calls.rs: news of it goes from one to the next; people ask each other by name; the village's work
    /// goes before small wants; nobody gets up for a trifle; the village feeds those who work for it; and whoever is at work for the village stops
    /// for a real danger or need only. PASSES=0 turns all of it off, and NEWS, HAILS, FIRST, STEADY, FEEDS and ONWARD with 0 or 1 a part.
    pub news: bool,
    pub hails: bool,
    pub village_first: bool,
    pub steady: bool,
    pub feeds_workers: bool,
    pub carries_on: bool,
    /// For trials: how often somebody was asked, that in place of whoever stopped, how often they came, how often
    /// somebody went of itself, and how often somebody idle got up for news.
    pub passed: [u32; 5],
    /// Whoever has an armful of grain brings it under a roof by itself.
    pub brings_in: bool,
    /// How much more grain a field bears than EARS says, and how much faster it fills, see GRAIN_YIELDS.
    pub yields: f64,
    /// Food in the home of others is theirs: to take it is a raid, and no meal that one happens on.
    pub larders: bool,
    /// Whoever watches has told everybody to work in the fields.
    pub told_to_farm: bool,
    /// How many people at once can be in or at each thing, in the order of LIMITS, and whether there is any limit but
    /// the room in homes.
    pub limits: [u8; USES],
    pub has_limits: bool,
    /// What the core buildings of villages cost and do, in the order of FACTS, and whether there are any.
    pub facts: [f64; N_FACTS],
    /// Mining is a trade of its own, and a village sends the same people again. Somebody goes along with them and stands guard.
    /// Copper becomes kettles.
    pub miners: bool,
    pub guards: bool,
    pub kettles: bool,
    /// People bake pots of clay to cook in, and villages have healers. HEALTH=0 turns both off, POTS=0 and HEALERS=0 one of them.
    pub pots: bool,
    pub healers: bool,
    /// Grown people for each healer.
    pub healer_for: usize,
    /// A mine brings ironworks with it, its iron goes to the smithy, and whoever is called stays at that work. IRONWORK=0: as before.
    pub ironwork: bool,
    /// Iron from a mine becomes tools only in a smithy. Ore off the ground still does in any fire. ANYFIRE=1: both do, as before.
    pub smithy_only: bool,
    /// What feeds a field, each with a switch for trials, and FIELDS=0 turns all of it off. People have heaps of dung by their homes, and
    /// whoever looks after a field brings dung to poor ground: DUNG=0 is a world without.
    pub dungs: bool,
    /// And water to dry ground, from a river or lake near by: WATERING=0.
    pub waters_beds: bool,
    /// Villages dig ditches from a river or lake to their fields, see world/ditches.rs, and those that they have: DITCHES=0.
    pub digs_ditches: bool,
    /// A bed is weeded again before the weeds have taken much of it: WEEDING=0.
    pub weeds_soon: bool,
    pub ditches: Vec<crate::world::ditches::Ditch>,
    /// Villages protect a field or two against the winter, see world/covers.rs, and those that they have: COVERS=0.
    pub covers_beds: bool,
    pub covers: Vec<crate::world::covers::Cover>,
    /// Tiles from each tile to fresh water, looked up now and then, see world/muck.rs. Empty where nobody asks.
    pub to_water: Vec<u8>,
    /// Homes that people live in are kept up by them, see `World::kept_up`. LASTING=0 turns it off.
    pub lasting: bool,
    pub has_cores: bool,
    /// Whether how many homes a village may have hangs on its center, and the centers themselves: see world/center.rs.
    pub has_centers: bool,
    pub centers: Vec<crate::world::center::Center>,
    /// Whether villages raise walls around their centers, the walls themselves, and what each tile is in one: see world/ring.rs.
    pub has_rings: bool,
    pub rings: Vec<crate::world::ring::Ring>,
    pub ring_at: Vec<u8>,
    /// For counting only: parts added to a center, trips to the hall to ask for work, how often word was passed on, and trades
    /// taken up in a hall.
    pub asked_for: [u32; 4],
    pub villages: Villages,
    pub jobs: Jobs,
    /// Who has worked how long at each job since its last piece was done, and for what wage.
    pub job_work: Vec<crate::world::jobs::Stint>,
    /// How many tiles the closed ground has that each tile belongs to, or 0. Empty without walls.
    pub yards: Vec<u16>,
    pub agents: Agents,
    /// What happened between people in the last tick.
    pub events: Vec<Event>,
    pub tick: i32,
    pub next_uid: i32,
    pub next_house: i32,
    pub next_village: i32,
    pub next_job: i32,
    /// What the planners of villages offer of the usual pay; at 0 they offer nothing of their own accord.
    pub pays: f64,
    /// Food that a village has to have to spare before its planner thinks of mines.
    pub mines_from: f64,
    /// Do villages pick miners themselves, or only offer the work?
    pub sends_miners: bool,
    /// Ticks left of a storm, and of a drought.
    pub weather: [i32; 2],
    /// How much warmer it is than its long mean, C, and how much wetter, as a share.
    pub climate: [f64; 2],
    /// The mean that this drifts around, which differs from island to island.
    pub lies: [f64; 2],
    /// How hard this winter is: 1, or HARD now and then.
    pub winter: f64,
    /// Hardly any rain falls this year.
    pub dry_year: bool,
    /// How far summer and winter lie apart, 1 as far as on most islands.
    pub swing: f64,
    /// How many times as often as usual the slow things are looked after: 1, or more in a test.
    pub often: i32,
    /// What each pool of fresh water holds, 1 for each of its tiles when full.
    pub waters: Vec<f64>,
    /// Cold that each great lake has taken up, in degrees times ticks: see ice.rs. Empty where none freezes.
    pub frost: Vec<f64>,
    /// How high the great rivers rise this year, from 0 to 1, and the tiles that lie under water, in order.
    pub spate: f64,
    pub flooded: Vec<u32>,
    /// The shallows that fish come up to in autumn, each with how many tiles it lies from the sea.
    pub runs: Vec<(u32, u16)>,
    /// Banks of fog, and for each tile from how far one can see what is on it and how far one sees from it, 0 for as far
    /// as ever: see haze.rs. Empty where there is neither fog nor swamp.
    pub fogs: Vec<crate::world::haze::Fog>,
    /// The volcano, if there is one, and how much of its ash still feeds each tile, from 0 to 1, or empty.
    pub volcano: Option<crate::world::volcano::Volcano>,
    pub ash: Vec<f64>,
    /// How much wood is rooted on each tile, and the steep slopes that it holds: see slides.rs.
    pub roots: Vec<f32>,
    pub slopes: Vec<crate::world::slides::Slope>,
    /// When the earth shakes next, whether that is the little one that follows, and the last time: tick, x, y and how much.
    pub quakes_at: i32,
    pub aftershock: bool,
    pub shakes: [f64; 4],
    pub haze: Vec<[u8; 2]>,
    /// The trails of great herds, from the winter ground to the summer ground: see migrations.rs.
    pub trails: Vec<Vec<u32>>,
    /// How wet it has been of late, which is what springs go by.
    pub springs: f64,
    /// The ground has changed beside water, and how many times rivers have found their way anew.
    pub(crate) stirred: bool,
    pub turns: u32,
    /// How many plants there are of each look.
    pub looks: [i32; LOOKS],
    pub rng: Rng,

    // Helpers that hold no facts of their own.
    pub fires: Vec<u32>,
    /// The tiles where something burns that nobody tends.
    pub blazes: Vec<u32>,
    /// The tiles where loads of wood, stone or ore lie.
    pub heaps: Vec<u32>,
    /// The tiles where it smells of the dead, and those that they have fouled.
    pub(crate) reeking: Vec<u32>,
    /// The ground that people have set aside for their dead. RESTS=0 is a world where they don't.
    pub resting: Vec<Resting>,
    pub rests: bool,
    /// The rooms in caves and old mines where they lay them too. VAULTS=0 is a world where they don't.
    pub vaults: Vec<Vault>,
    pub rests_below: bool,
    pub(crate) fouled: Vec<u32>,
    /// How many people are at something on each tile, and the tiles where anybody is.
    pub aimed: Vec<u16>,
    aimed_at: Vec<u32>,
    /// Which places are taken at the thing on each tile, a bit for each, and after all tiles those around its fire; and
    /// where any are.
    pub spots: Vec<u16>,
    pub(crate) spots_at: Vec<u32>,
    /// The posted jobs that ended, until whoever posts them has read it.
    pub job_ends: Vec<crate::goals::JobEnd>,
    pub(crate) free_plants: Vec<u32>,
    pub(crate) arms_free: Vec<u32>,
    /// What there is to see on each tile, kept up to date by `mark`.
    pub(crate) things: Vec<Thing>,
    pub(crate) marks: Marks,
    pub(crate) views: Views,
    /// While the animals move: where all of them and where the hunters were before that, and the rows of
    /// those born since.
    pub(crate) wild_near: Crowd,
    pub(crate) hunters_near: Crowd,
    pub(crate) cubs: Vec<u32>,
    pub crowd: Crowd,
    /// Who heard whom in this tick, and how loud. Kept only so that it need not be made anew.
    pub(crate) heard_now: Vec<(u32, u32, f64)>,
    /// Where the animals are.
    pub game_near: Crowd,
    pub paths: Paths,
    pub known: Known,
    pub regard: Regard,
    /// People like and fear each other and talk, and skill fits into a life and is passed on. For trials STANDING=0 and
    /// TRADES=0 are worlds without.
    pub standing: bool,
    pub trades: bool,
    /// Whoever has a trade keeps hours, see goals/hours.rs.
    pub habits: crate::goals::hours::Habits,
    /// Which daily chores are work that some do for all, see goals/services.rs.
    pub services: crate::goals::services::Services,
    /// Whether whoever has a craft keeps to it, see goals/steady.rs.
    pub keeping: crate::goals::steady::Steady,
    /// Who talked to whom in this tick.
    pub talks: Vec<(u32, u32)>,
    pub signs: Signs,
    pub holds: Holds,
    /// The post in each block of land.
    pub posts: Vec<Post>,
    /// The pens that families have made or begun, see world/pens.rs.
    pub pens: Vec<crate::world::pens::Pen>,
    /// Ladders that lean somewhere, see world/ladders.rs.
    pub ladders: Vec<Ladder>,
    /// People level the ground for what they build. For trials LEVEL=0 is a world where they don't.
    pub levels: bool,
    /// Goods that have no column of their own, see world/goods.rs.
    pub lots: Vec<Lot>,
    /// Standing work and who sees to it, see world/rounds.rs, and whether there is any.
    pub rounds: Vec<Round>,
    pub keeps_rounds: bool,
    /// A village has maintainers, who put things in their place, mend and finish, see world/upkeep.rs. For trials MAINTAINERS=0 is
    /// a world without.
    pub maintains: bool,
    /// Whoever has a trade goes to it by itself after whatever else it did, until its day's work is done.
    pub workdays: bool,
    /// What lies in a store in autumn is kept for the winter, but for those who need it at once.
    pub saves: bool,
    /// Planners choose what a village opens next, see world/planners.rs. For trials: what is not open can't be begun; larger villages
    /// have a planner for each side; people are called for what is open and kept fed; who somebody is makes a difference to what it
    /// chooses; and the head teaches somebody.
    pub has_planners: bool,
    /// Villages move from stage to stage by what they have done (world/rise.rs), and what each stage asks for.
    pub has_stages: bool,
    pub stage_asks: [[f64; N_ASKS]; N_STAGES],
    pub locks: bool,
    pub splits: bool,
    pub calls_people: bool,
    pub by_person: bool,
    pub heirs: bool,
    /// Every planner runs its side: offers its work, calls people for it, and is judged by what gets done.
    pub sides: bool,
    /// Opening something uses up what a village knows, and it can have only so much: see world/points.rs.
    pub points: bool,
    /// May a village have as many steps as it can pay for? For trials: MOST=0.
    pub any_steps: bool,
    /// How bold, patient and careful every head planner is in what it buys and saves for, for trials: HEADS=0.9,0.1,0.5.
    pub heads_like: Option<[f64; 3]>,
    /// What every village opens first, for trials: FIRST_WAY=3.
    pub first_way: Option<usize>,
    /// Nobody takes the place of a head planner who lives, for trials.
    pub sure_heads: bool,
    /// How much a body at rest burns in a tick, and how much water it loses, next to BASAL_COST, WATER_LOSS and SWEAT.
    pub burns: f64,
    pub dries: f64,
    /// Can people make packs and live off what is in them?
    pub has_packs: bool,
    /// What families do for their children, see world/families.rs, and how many children without parents somebody took in.
    pub care: crate::world::families::Care,
    pub taken_in: u32,
    /// Does heavy work cost more than light work?
    pub toils: bool,
    /// Is somebody who is beaten, and no longer strikes back, let go?
    pub lets_go: bool,
    /// What a village takes on at its stage of growth, see world/stages.rs.
    pub places: crate::world::stages::Places,
}

/// A setting for trials: from the environment, or from what was given when this was built, as in BAKED="HARVEST=0"
/// for a page, which has no environment.
fn setting(name: &str) -> Option<String> {
    let baked = || option_env!("BAKED")?.split(' ').find_map(|s| s.split_once('=').filter(|s| s.0 == name)).map(|s| s.1.to_string());
    std::env::var(name).ok().or_else(baked)
}

/// Is this part of the chain from field to winter on? CHAIN=0 turns off all of it, and one name with 1 or 0 a part of it: HARVEST,
/// CARRIES, KEEPS, DOORS, CHORES, HEIRS and DRAFT.
fn in_chain(part: &str) -> bool {
    setting(part).or_else(|| setting("CHAIN")).is_none_or(|v| v == "1")
}

/// Is this part of what feeds a field on?
fn in_fields(part: &str) -> bool {
    setting(part).or_else(|| setting("FIELDS")).is_none_or(|v| v == "1")
}

/// And is this part of passing on work?
fn in_passes(part: &str) -> bool {
    setting(part).or_else(|| setting("PASSES")).is_none_or(|v| v == "1")
}

impl World {
    /// The chain from field to winter: a harvest in autumn, grain that is kept, food handed out at the door of a full store, work that
    /// is seen through and taken over, and animals that pull plows and sledges. To be told before anybody lives there.
    pub fn set_chain(&mut self, on: bool) {
        (self.harvests, self.sends_carriers, self.keeps_grain, self.hands_out) = (on, on, on, on);
        (self.has_chores, self.has_heirs) = (on, on);
        (self.drafts, self.drives, self.farms) = (on, on, on);
    }

    pub fn new(set: Settings, seed: u64) -> Self {
        // For trials: GRID=0 is a world without the grid, BEFORE=1 one where everything takes a single square.
        let told = |name: &str, what: &str| setting(name).is_some_and(|v| v == what);
        let mut rng = Rng::from_seed(seed);
        let grid = Grid { w: set.w, h: set.h };
        // WONDERS=0 is a map without any, WONDERS=5 one with those two bits: see constants/wonders.rs.
        let told_of = std::env::var("WONDERS").ok().and_then(|v| v.parse::<u32>().ok());
        let great = set.w.min(set.h) >= GREAT;
        let wonders = told_of.unwrap_or(if great { EVERY_WONDER } else { 0 });
        let steep = !told("STEEP", "0");
        let map = if great { Land::generate_great(grid, wonders, steep, &mut rng) } else { Land::generate(grid, steep, &mut rng) };
        let lies = if set.has(CLIMATE) { climate_of(seed) } else { [0.0; 2] };
        // BELOW=0 is a world without anything under the grass.
        let below = if told("BELOW", "0") { Below::default() } else { Below::generate(&map, seed) };
        let mut world = World {
            below,
            tiles: Tiles::new(set.w * set.h),
            plants: Plants::new(0),
            animals: Animals::new(0),
            homes: Homes::new(0),
            arms: Arms::new(0),
            works: Works::new(0),
            buckets: Buckets::new(0),
            has_buckets: !told("BUCKETS", "0"),
            sparks: std::env::var("SPARKS").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0),
            sites: Sites::new(0),
            bodies: Bodies::new(0),
            decays: !told("ROT", "0"),
            custom: IN_BEASTS,
            burials_paid: !told("BURIALS", "0"),
            ills: [0; SOURCES],
            beast_ills: [0; SOURCES],
            sizes: std::array::from_fn(|k| usual_size(k, told("BEFORE", "1"))),
            wonders,
            fates: [[0; ANIMALS + 3]; ANIMALS],
            circle: Circle { on: !told("CIRCLE", "0"), ..USUAL_CIRCLE },
            spares: !told("SPARES", "0"),
            stands: !told("STANDS", "0"),
            walks_at: setting("PACE").and_then(|v| v.parse().ok()).unwrap_or(BRISK),
            minds_way: setting("WAY").and_then(|v| v.parse().ok()).unwrap_or(MINDS_WAY),
            saves_wood: !told("LOGS", "0"),
            stumps: !told("STUMPS", "0"),
            spares_young: !told("SPARED", "0"),
            birth_full: std::env::var("BIRTH").map_or(BIRTH_FULL, |v| v.parse().unwrap()),
            charges: [0; ANIMALS],
            pack_size: std::env::var("HOLDS").map_or(HOLDS_AREA, |v| v.parse().unwrap()),
            attacks: vec![],
            scripted: !told("ATTACKS", "0"),
            attack_ends: [0; crate::attack::ENDS],
            moves_made: [0; crate::attack::MOVES],
            ran_away: 0,
            teams: Teams::new(0),
            plans: vec![],
            drives: in_chain("DRAFT") && !told("DRIVES", "0"),
            hunts: told("HUNTS", "1"),
            farms: in_chain("DRAFT") && !told("FARMS", "0"),
            drive_ends: [0; 12],
            drive_refused: [0; 12],
            drive_got: 0,
            given: 0,
            handed_down: 0,
            drafts: in_chain("DRAFT"),
            gives_teams: told("TEAMS", "1"),
            on_grid: !told("GRID", "0"),
            on_plan: !told("GRID", "0") && !told("PLAN", "0"),
            quarters: vec![WILD; set.w.div_ceil(BLOCK_WIDE as usize) * set.h.div_ceil(BLOCK_DEEP as usize)],
            boating: !told("BOATS", "0"),
            air: Air::new(map.wind, seed),
            fishery: Fishery::new(!told("FISH", "0"), seed),
            holes: Holes::new(0),
            boats: Boats::new(0),
            next_boat: 0,
            shores: Shores::default(),
            keeps_growth: !told("GROWTH", "0"),
            keeps_grain: in_chain("KEEPS"),
            packs: std::env::var("PACKS").map_or(GRAIN_PACKS, |v| v.parse().unwrap()),
            needs: std::env::var("NEEDS").map_or(NEEDS_GRAIN, |v| v.parse().unwrap()),
            mouths: vec![],
            beds: std::env::var("BEDS").map_or(BEDS_FOR_ONE, |v| v.parse().unwrap()),
            asks: std::env::var("ASKS").map_or(ASKS_ITSELF, |v| v.parse().unwrap()),
            sheaves: std::env::var("SHEAVES").map_or(SHEAVES, |v| v.parse().unwrap()),
            cuts: std::env::var("CUTS").map_or(EARS_AT_ONCE, |v| v.parse().unwrap()),
            hands_out: in_chain("DOORS"),
            has_chores: in_chain("CHORES"),
            left_work: vec![],
            has_heirs: in_chain("HEIRS"),
            startled: [0; 8],
            resumed: [0; 5],
            ledger: [0.0; 20],
            harvests: in_chain("HARVEST"),
            summer: setting("SUMMER").and_then(|v| v.parse().ok()).unwrap_or(LEAVES_IN_SUMMER),
            pays_farmers: told("FARMPAY", "1"),
            sends_carriers: in_chain("CARRIES"),
            news: in_passes("NEWS"),
            hails: in_passes("HAILS"),
            village_first: in_passes("FIRST"),
            steady: in_passes("STEADY"),
            feeds_workers: in_passes("FEEDS"),
            carries_on: in_passes("ONWARD"),
            passed: [0; 5],
            brings_in: !told("BRINGS", "0"),
            yields: setting("YIELD").and_then(|v| v.parse().ok()).unwrap_or(GRAIN_YIELDS),
            larders: !told("LARDERS", "0"),
            told_to_farm: false,
            limits: usual_limits(),
            has_limits: !told("PLACES", "0"),
            // PLANNERS=0 is a world where nobody chooses what a village opens.
            has_planners: !told("PLANNERS", "0") && set.has(VILLAGES),
            // RISES=0 is a world where a village may open everything at any size.
            has_stages: !told("RISES", "0"),
            stage_asks: crate::world::rise::usual_asks(),
            locks: !told("LOCKS", "0"),
            splits: !told("SPLIT", "0"),
            calls_people: !told("CALLS", "0"),
            by_person: !told("PERSON", "0"),
            heirs: !told("HEIRS_OF", "0"),
            sides: !told("SIDES", "0"),
            points: !told("POINTS", "0"),
            any_steps: told("MOST", "0"),
            heads_like: setting("HEADS").map(|v| {
                let all: Vec<f64> = v.split(',').filter_map(|n| n.parse().ok()).collect();
                std::array::from_fn(|n| all.get(n).copied().unwrap_or(0.5))
            }),
            sure_heads: false,
            first_way: setting("FIRST_WAY").and_then(|v| v.parse().ok()),
            // GROWN=0 is a world where a village takes on whatever it likes at any size.
            places: crate::world::stages::Places::new(!told("GROWN", "0")),
            facts: usual_facts(),
            dungs: in_fields("DUNG"),
            waters_beds: in_fields("WATERING"),
            digs_ditches: in_fields("DITCHES"),
            weeds_soon: in_fields("WEEDING"),
            ditches: vec![],
            covers_beds: in_fields("COVERS"),
            covers: vec![],
            to_water: vec![],
            lasting: !told("LASTING", "0"),
            lines: vec![],
            tracks: !told("TRACKS", "0"),
            miners: !told("MINERS", "0"),
            ironwork: !told("IRONWORK", "0"),
            smithy_only: !told("IRONWORK", "0") && !told("ANYFIRE", "1"),
            guards: !told("MINERS", "0") && !told("GUARDS", "0"),
            kettles: told("KETTLES", "1"),
            pots: !told("HEALTH", "0") && !told("POTS", "0"),
            healers: !told("HEALTH", "0") && !told("HEALERS", "0"),
            healer_for: setting("HEALER_FOR").and_then(|v| v.parse().ok()).unwrap_or(A_HEALER_FOR),
            has_cores: !told("CORES", "0") && set.has(VILLAGES),
            // CENTER=0 is a world where a village has as many homes as its stage takes on, and word goes around by itself.
            has_centers: !told("CENTER", "0") && !told("CORES", "0") && set.has(VILLAGES),
            centers: vec![],
            // RING=0 is a world where no village raises a wall.
            has_rings: !told("RING", "0") && !told("CENTER", "0") && !told("CORES", "0") && set.has(VILLAGES) && set.has(WALLS),
            rings: vec![],
            ring_at: vec![],
            asked_for: [0; 4],
            villages: Villages::new(0),
            jobs: Jobs::new(0),
            job_work: vec![],
            yards: vec![],
            agents: Agents::new(0),
            events: vec![],
            tick: MORNING,
            next_uid: 0,
            next_house: 0,
            next_village: 0,
            next_job: 0,
            pays: 1.0,
            mines_from: MINES_FROM,
            sends_miners: true,
            weather: [0, 0],
            climate: lies,
            lies,
            winter: 1.0,
            dry_year: false,
            swing: 1.0,
            often: 1,
            waters: vec![],
            frost: vec![],
            trails: vec![],
            runs: vec![],
            fogs: vec![],
            volcano: None,
            ash: vec![],
            roots: vec![],
            slopes: vec![],
            quakes_at: -1,
            aftershock: false,
            shakes: [-1e6, 0.0, 0.0, 0.0],
            haze: vec![],
            spate: FIRST_SPATE,
            flooded: vec![],
            springs: 1.0,
            stirred: false,
            turns: 0,
            looks: [0; LOOKS],
            fires: vec![],
            blazes: vec![],
            heaps: vec![],
            reeking: vec![],
            resting: vec![],
            rests: !told("RESTS", "0"),
            vaults: vec![],
            rests_below: !told("VAULTS", "0"),
            fouled: vec![],
            aimed: vec![0; set.w * set.h],
            aimed_at: vec![],
            spots: vec![0; 2 * set.w * set.h],
            spots_at: vec![],
            job_ends: vec![],
            free_plants: vec![],
            arms_free: vec![],
            things: vec![Thing::default(); set.w * set.h],
            marks: Marks::new(set.w, set.h),
            views: Views::new(grid, &map.level),
            wild_near: Crowd::new(set.w, set.h),
            hunters_near: Crowd::new(set.w, set.h),
            cubs: vec![],
            crowd: Crowd::new(set.w, set.h),
            heard_now: vec![],
            game_near: Crowd::new(set.w, set.h),
            paths: Paths::new(&map),
            known: Known::default(),
            regard: Regard::default(),
            standing: !told("STANDING", "0"),
            trades: !told("TRADES", "0"),
            habits: crate::goals::hours::Habits::told(|name| setting(name)),
            services: crate::goals::services::Services::told(|name| setting(name)),
            keeping: crate::goals::steady::Steady::told(|name| setting(name)),
            talks: vec![],
            signs: Signs::new(set.w, set.h),
            pens: vec![],
            ladders: vec![],
            lots: vec![],
            rounds: vec![],
            keeps_rounds: !told("ROUNDS", "0"),
            maintains: !told("MAINTAINERS", "0"),
            workdays: !told("WORKDAYS", "0"),
            saves: !told("SAVES", "0"),
            burns: setting("BURN").and_then(|v| v.parse().ok()).unwrap_or(TICKS_WERE / DAY as f64),
            dries: setting("DRY").and_then(|v| v.parse().ok()).unwrap_or(TICKS_WERE / DAY as f64),
            has_packs: !told("BACKPACKS", "0"),
            care: {
                let does = |part: &str| setting(part).or_else(|| setting("FAMILIES")).is_none_or(|v| v == "1");
                crate::world::families::Care { feeds: does("FEEDS_OWN"), stores: does("LARDER"), longer: does("LONGER"), table: does("TABLE"), takes_in: does("TAKES_IN") }
            },
            taken_in: 0,
            toils: !told("TOIL", "0"),
            lets_go: !told("MERCY", "0"),
            levels: !told("LEVEL", "0"),
            posts: vec![NO_POST; set.w.div_ceil(BLOCK) * set.h.div_ceil(BLOCK)],
            holds: Holds::new(set.w, set.h),
            set,
            map,
            rng,
        };
        world.begin_trees();
        world.cover_ground();
        world.begin_water();
        world.begin_ice();
        world.find_shores();
        world.begin_fish();
        world.begin_tides();
        world.begin_haze();
        world.begin_slopes();
        world.begin_soil();
        world.begin_plants();
        world.begin_animals();
        world.land_families(set.founders);
        world.introduce_from(0);
        world.begin_volcano();
        world.begin_quakes();
        world.list_doors_first();
        world.look_around();
        // Only now does the water stand in the lakes.
        world.find_shores();
        world.begin_shoals();
        world
    }

    /// One list of the world by name, such as `agents.energy` or `map.level`.
    pub fn column(&self, name: &str) -> Option<Column<'_>> {
        let Some((table, name)) = name.split_once('.') else {
            return Some(match name {
                "tick" => std::slice::from_ref(&self.tick).column(),
                "next_uid" => std::slice::from_ref(&self.next_uid).column(),
                "weather" => self.weather[..].column(),
                "wind" => self.air.now[..].column(),
                "dry_year" => std::slice::from_ref(&self.dry_year).column(),
                "fogs" => self.fogs[..].column(),
                "ash" if !self.ash.is_empty() => self.ash[..].column(),
                "volcano" if self.volcano.is_some() => self.volcano.as_ref().unwrap().told[..].column(),
                "shakes" => self.shakes[..].column(),
                "climate" => self.climate[..].column(),
                "turns" => std::slice::from_ref(&self.turns).column(),
                "waters" => self.waters[..].column(),
                "looks" => self.looks[..].column(),
                "quarters" => self.quarters[..].column(),
                "fires" => self.fires[..].column(),
                "blazes" => self.blazes[..].column(),
                "heaps" => self.heaps[..].column(),
                _ => return None,
            });
        };
        match table {
            "agents" => self.agents.column(name),
            "animals" => self.animals.column(name),
            "homes" => self.homes.column(name),
            "arms" => self.arms.column(name),
            "boats" => self.boats.column(name),
            "shoals" => self.fishery.shoals.column(name),
            "holes" => self.holes.column(name),
            "works" => self.works.column(name),
            "buckets" => self.buckets.column(name),
            "sites" => self.sites.column(name),
            "bodies" => self.bodies.column(name),
            "teams" => self.teams.column(name),
            "villages" => self.villages.column(name),
            "jobs" => self.jobs.column(name),
            "plants" => self.plants.column(name),
            "tiles" => self.tiles.column(name),
            "below" => self.stack(name),
            "map" => {
                find!(name; self.map => mines level dug rungs props kind flowx flowy land isle rain warmth horizon pool deep firm bog flats springs driftx drifty sights steam hot molten)
            }
            _ => None,
        }
    }

    /// The tile that i is on, as far as what it can do there goes: in a building of several squares that is its
    /// heart, wherever i stands in it.
    #[inline(always)]
    pub fn tile(&self, i: usize) -> usize {
        self.heart(self.ground(i))
    }

    /// The square under the feet of i.
    #[inline(always)]
    pub fn ground(&self, i: usize) -> usize {
        self.agents.y[i] as usize * self.set.w + self.agents.x[i] as usize
    }

    /// Where the things of a building lie that stands on tile t, or t itself.
    #[inline(always)]
    pub fn heart(&self, t: usize) -> usize {
        usize::try_from(self.tiles.heart[t]).unwrap_or(t)
    }

    pub fn alive(&self) -> usize {
        self.agents.energy.iter().filter(|&&e| e > 0.0).count()
    }

    /// How much water a tile shows: from a half, for ice or the last of a pool, to 1.
    fn water_shown(&self, t: usize) -> f32 {
        if !self.tiles.wet[t] {
            return if self.tiles.ice[t] { 0.5 } else { 0.0 };
        }
        if self.is_flooded(t) {
            return 1.0;
        }
        let k = self.map.pool[t] as usize;
        (0.5 + 0.5 * self.waters[k] / self.map.pools[k].tiles.len() as f64) as f32
    }

    /// Notes what there is to see on tile t. Call it after every change to one.
    #[inline]
    pub fn mark(&mut self, t: usize) {
        let plant = self.tiles.plant_at[t];
        let leaves = if plant >= 0 { self.food_on(plant as usize) } else { 0.0 };
        let pile = self.tiles.pile_look[t];
        let thing = Thing {
            leaves: leaves as f32,
            heap: if pile >= 0 { self.tiles.pile[t] as f32 } else { 0.0 },
            plant: if plant >= 0 { self.plants.look[plant as usize] } else { NOTHING },
            pile: if pile >= 0 { pile as u8 } else { NOTHING },
            water: self.water_shown(t),
            fire: self.tiles.fire[t] > 0 || self.tiles.blaze[t] > 0.0,
            home: (self.roof(t) / HOUSE) as f32,
        };
        self.marks.set(t % self.set.w, t / self.set.w, thing.any());
        self.things[t] = thing;
    }

    fn sort_crowd(&mut self) {
        // Whoever is below ground is near nobody who is not.
        let a = &self.agents;
        self.crowd.sort(&a.x, &a.y, |i| a.energy[i] > 0.0 && a.below[i] < 0);
    }

    /// Everything about one another that minds are told: who is near, who could be a partner.
    pub fn look_around(&mut self) {
        self.sort_crowd();
        let w = &self.animals;
        self.game_near.sort(&w.x, &w.y, |a| w.food[a] > 0.0);
        self.feel_company();
        self.court();
        self.count_aims();
        self.count_places();
    }

    /// Notes how many are at something on each tile.
    fn count_aims(&mut self) {
        self.aimed_at.drain(..).for_each(|t| self.aimed[t as usize] = 0);
        for i in 0..self.agents.len() {
            let Ok(t) = usize::try_from(self.agents.goal_at[i]) else { continue };
            if self.agents.energy[i] > 0.0 && self.agents.asleep[i] <= 0 {
                self.aimed[t] += 1;
                self.aimed_at.push(t as u32);
            }
        }
    }

    /// Notes again who and what is where, after somebody moved things by hand.
    pub fn look_again(&mut self) {
        self.views = Views::new(self.map.grid, &self.map.level);
        self.paths = Paths::new(&self.map);
        self.look_around();
    }

    /// Slow things are not looked after in every tick but once in `ticks`, for so many at once.
    /// Rates are always given for one tick, so how often this is makes hardly any difference.
    #[inline(always)]
    pub(crate) fn every(&self, ticks: i32) -> i32 {
        ticks / self.often
    }

    /// One tick, in which forager i does actions[i].
    pub fn step(&mut self, actions: &[u8]) {
        self.forget_tick();
        let lit = self.light();
        let n = self.agents.len();
        let start = self.tick as usize % n.max(1);
        for i in (start..n).chain(0..start) {
            if self.agents.energy[i] > 0.0 && self.agents.born[i] == 0 {
                self.act(i, actions[i], lit);
            }
        }
        self.move_boats();
        self.move_shoals();
        self.close_holes();
        self.sort_crowd();
        self.make_way();
        self.listen();
        self.hear_alarms();
        self.get_acquainted();
        self.talk();
        self.hears_in_the_hall();
        self.keep_ties();
        self.leave_signs();
        self.settle_land();
        self.settle_estates();
        self.found_villages();
        self.count_villages();
        self.run_jobs();
        self.spread_news();
        self.run_chores();
        self.see_to_families();
        self.move_on();
        self.run_planners();
        self.run_healers();
        self.staff_services();
        self.set_hours();
        self.set_watch();
        self.note_parts();
        self.begin_rations();
        self.see_to_teams();
        self.see_to_tracks();
        self.look_for_herds();
        self.see_to_drives();
        self.see_to_attacks();
        self.see_to_farms();
        self.move_animals();
        self.see_to_resting();
        self.see_to_vaults();
        self.heed_custom();
        self.rot_bodies();
        self.foul_ground();
        self.forget_pens();
        self.spread_illness();
        self.conceive();
        self.deliver();
        self.change_weather();
        self.blow();
        if self.tick % TIDE_EVERY == 0 && !self.map.bars.is_empty() {
            self.turn_of_the_tide(true);
        }
        self.renew_soil();
        self.find_water();
        self.see_to_ditches();
        self.see_to_covers();
        self.heap_up_muck();
        self.rumble();
        self.quake();
        self.burn_down();
        self.burn_on();
        self.rot_piles();
        self.rot_pits();
        self.age_homes();
        self.look_for_pen_room();
        self.run_cores();
        self.look_over_quarters();
        self.count_what_stands();
        self.wear_arms();
        self.weather_buckets();
        self.age_works();
        self.settle_mines();
        if self.tick % LOOKS_INTO_MINES == 0 {
            self.look_into_mines();
        }
        self.rot_heaps();
        self.rot_lots();
        self.age_ladders();
        self.forget_trades();
        self.tend_plants();
        self.tick += 1;
        self.look_around();
    }

    fn forget_tick(&mut self) {
        self.events.clear();
        self.talks.clear();
        let a = &mut self.agents;
        for column in [&mut a.moved, &mut a.bitter, &mut a.sweet, &mut a.fell] {
            column.fill(0.0);
        }
        for column in [&mut a.born, &mut a.conceived] {
            column.fill(0);
        }
        for column in [&mut a.helped, &mut a.harmed, &mut a.robbed_by] {
            column.fill(-1);
        }
        a.died.fill(LIVING);
        a.ate.fill(-1);
        a.worked.fill(false);
        a.blocked.fill(false);
        a.drawn.fill(false);
        a.pierced.fill(false);
        a.felt.copy_from_slice(&a.hurt);
    }

    fn act(&mut self, i: usize, a: u8, lit: f64) {
        let (t, stands) = (self.tile(i), self.ground(i));
        // A sleeper does nothing, not even in the tick in which it surfaces.
        let a = if self.agents.asleep[i] > 0 { REST } else { a };
        let a = self.makes_for_the_shore(i, stands).unwrap_or(a);
        // A climb counts only while one keeps at it.
        if a != self.agents.last_action[i] {
            self.agents.climbed[i] = 0.0;
        }
        self.agents.last_action[i] = if self.agents.asleep[i] > 0 { SLEEP } else { a };
        let why = self.live(i, t, lit);
        if why != LIVING {
            self.die(i, why);
            return;
        }
        self.agents.wants[i] = (self.agents.wants[i] - 1).max(0);
        self.feel_ground(i, t);
        self.agents.held[i] = (self.agents.held[i] - HELD_ROT).max(0.0);
        self.use_held(i, 0.0);
        let mother = self.mother_near(i).filter(|_| self.agents.age[i] < CARRIED);
        self.agents.carried[i] = mother.is_some();
        self.live_off_pack(i);
        if self.is_below(i) {
            if !self.bear_below(i) {
                return;
            }
            let work = self.use_hands_below(i, a);
            let more = self.toil(i, a, work);
            return self.pay(i, work + more);
        }
        let mut cost = 0.0;
        if let Some(m) = mother {
            (self.agents.x[i], self.agents.y[i]) = (self.agents.x[m], self.agents.y[m]);
            self.agents.boat[i] = self.agents.boat[m];
        } else if (1..=8).contains(&a) && self.agents.boat[i] < 0 {
            cost = self.walk(i, stands, a as usize);
        } else if !self.set.has(SLEEPING) {
            self.agents.tired[i] = (self.agents.tired[i] - RESTING).max(0.0);
        }
        if mother.is_none() && self.agents.boat[i] < 0 {
            self.tread_on_ice(i, stands);
            self.float(i, stands);
            cost += self.stay_afloat(i, stands);
        } else if self.agents.boat[i] >= 0 {
            self.agents.spent[i] = 0.0;
        }
        self.nock(i, a);
        let work = self.use_hands(i, a);
        cost += work + self.toil(i, a, work);
        self.pay(i, cost);
    }

    /// The energy that a tick took, and whether i lives on.
    fn pay(&mut self, i: usize, cost: f64) {
        if self.agents.died[i] != LIVING {
            return;
        }
        self.agents.energy[i] -= cost;
        if self.agents.spent[i] >= 1.0 && self.agents.hurt[i] >= 1.0 {
            self.die(i, DROWNED);
        } else if self.agents.hurt[i] >= 1.0 {
            self.die(i, if self.agents.fell[i] > 0.0 { FELL } else { FOUGHT });
        } else if self.agents.energy[i] <= 0.0 {
            self.die(i, STARVED);
        }
    }

    fn use_hands_below(&mut self, i: usize, a: u8) -> f64 {
        match a {
            CUT => self.cut_rock(i),
            INTO => self.go_below(i),
            SHORE => self.set_props(i),
            RAIL => self.lay_rails(i),
            HANDLE => self.handle_cart(i).unwrap_or(0.0),
            INTER => self.lay_in_room(i),
            _ => 0.0,
        }
    }

    /// What mouth and hands do where i stands now. Returns the energy it took.
    fn use_hands(&mut self, i: usize, a: u8) -> f64 {
        // Whoever bears a body can do nothing else but walk, out of doors or below.
        if self.agents.bears[i] >= 0 && a > 8 && a != INTO {
            self.set_down(i);
        }
        let t = if matches!(a, EAT | TAKE | LAY_BY) { self.hands_at(i) } else { self.tile(i) };
        if !self.may_work_here(i, a, t) {
            return 0.0;
        }
        if let TAKE | HIT | HUNT = a {
            self.put_down(i); // they take both hands
            if a != TAKE {
                self.agents.pail[i] = 0.0;
            }
        }
        match a {
            EAT => self.eat(i, t),
            EAT_HELD => self.eat_held(i),
            DRINK_UP => return self.drink(i, t),
            TAKE if self.fills_yoke(i) => return self.fill_yoke(i),
            GIVE if self.pours_for_others(i) => self.give_water(i),
            TAKE => return self.take_up(i, t),
            GIVE => self.give(i),
            HIT => return self.hit(i),
            BREAK => {
                self.agents.pail[i] = 0.0;
                return match self.strange_home(i) {
                    Some(_) => self.break_door(i),
                    None => self.piece_at_hand(i).map_or(0.0, |k| self.break_wall(i, k)),
                };
            }
            HUNT => return self.slay(i),
            POUR => return self.pour_out(i, t),
            MAKE if self.set.has(TOOLS) => return self.make(i, t),
            KINDLE if self.set.has(FIRE) => return self.kindle(i, t),
            BUILD if self.set.has(HOMES) => return self.build(i, t),
            FARM if self.set.has(FARMING) => return self.farm(i, t),
            WOO => self.woo(i),
            LAY_BY => self.store(i, t),
            SLEEP => self.agents.asleep[i] = SLEEP_CYCLE,
            HEW => return self.win(i, t),
            PUT_DOWN => self.put_down(i),
            LAY => return self.work_near(i),
            DIG => return self.dig(i, t),
            PROP => return self.prop_near(i),
            SET_TREE => return self.set_tree(i, t),
            HAND_ON => self.hand_over(i),
            CUT_HOLE => return self.cut_hole(i),
            BOARD..=CASK | ANGLE..=TWINE => return self.use_boat(i, a),
            LIFT => return self.lift(i),
            WRAP => return self.wrap(i),
            INTER => return self.inter(i),
            SET_BUCKET => return self.swap_with_ground(i),
            PASS_BUCKET => return self.hand_on(i),
            CUT | INTO => return self.use_hands_below(i, a),
            HANDLE => return self.handle_ore(i),
            RAIL => return self.lay_track(i),
            SOUND => return self.sound(i),
            SET_RAIL => return self.set_rail(i),
            ROPES => return self.handle_rope(i),
            MOW => return self.mow(i),
            STACK_HAY => return self.stack_hay(i),
            PACK_UP => return self.pack_up(i),
            _ => {}
        }
        0.0
    }

    /// What i could do right now. A body knows that it cannot walk through a cliff, drink without
    /// water or give with empty hands; whether any of it is wise is not said here.
    pub fn possible(&self, i: usize) -> [bool; N_ACTIONS] {
        std::array::from_fn(|act| self.can(i, act as u8))
    }

    /// The same for one act.
    pub fn can(&self, i: usize, act: u8) -> bool {
        let t = if matches!(act, EAT | TAKE | LAY_BY) { self.hands_at(i) } else { self.tile(i) };
        let holds = self.agents.held_look[i];
        match act {
            1..=8 => {
                let ((x, y), a) = (self.map.grid.place(self.ground(i)), act as usize);
                let there = self.map.grid.tile(x + STEP_X[a], y + STEP_Y[a]);
                there.is_some_and(|n| self.map.step(self.ground(i), n) != Step::Shut)
            }
            EAT => {
                let here = self.edible(i, t);
                self.agents.gut[i] < GUT * self.agents.mass[i] && here.is_some()
            }
            EAT_HELD => self.agents.gut[i] < GUT * self.agents.mass[i] && (holds >= 0 && self.may_eat_held(i) || self.agents.pack_food[i] > 0.0),
            DRINK_UP => {
                let thirsty = self.agents.water[i] < 0.95 * WATER_FULL;
                thirsty && (self.agents.pail[i] > 0.0 || self.agents.skin[i] > 0.0 || self.drinks_from(i, t).is_some() || self.stands_water(i).is_some())
                    || self.milch(i).is_some()
            }
            TAKE if self.fills_yoke(i) => true,
            GIVE if self.pours_for_others(i) => true,
            TAKE => self.takes_food(i, self.within_reach(i, t)) || self.takes_else(i, t),
            GIVE => holds >= 0 && self.takes_from(i).is_some(),
            LAY_BY => {
                holds >= 0 && self.may_store(i, t)
                    || self.may_charge(i, t)
                    || self.may_stack(i, t)
                    || self.may_lay_arms(i, t)
            }
            HIT => self.set.has(FIGHTING) && self.enemy(i).is_some(),
            BREAK => {
                let there = self.strange_home(i).is_some() || self.piece_at_hand(i).is_some();
                self.set.has(RAIDS) && there
            }
            SLEEP => self.can_sleep(i, t),
            HUNT => self.game(i).is_some(),
            POUR => self.can_pour(i),
            MAKE => self.set.has(TOOLS) && self.craft(i, t).is_some(),
            KINDLE => self.set.has(FIRE) && (self.may_light_pit(i, t) || self.hearth(i, t).is_some()),
            BUILD => self.can_build(i, t),
            WOO => self.could_conceive(i),
            FARM => {
                let seeds = (0..MEAT as i8).contains(&holds) && self.agents.held[i] >= SEEDLING;
                let sows = seeds && self.vacant(t) && self.carries_plant(t) && self.may_till(t);
                let garden = self.tiles.plant_at[t] >= 0 && self.keeps_bed(t) || sows;
                self.set.has(FARMING) && !self.among_graves(t) && (garden || self.joins_field(t) || self.raises_trees(i, t))
            }
            HEW => self.can_win(i, t),
            PUT_DOWN => self.agents.load[i] > 0.0 || self.agents.bears[i] >= 0,
            DIG => self.can_dig(i, t),
            SOUND => self.instrument_at(i).is_some(),
            LIFT => self.can_lift(i),
            WRAP => self.can_wrap(i),
            INTER => self.can_inter(i),
            _ => true,
        }
    }

    pub fn die(&mut self, i: usize, why: u8) {
        self.leave_below(i);
        self.leave_craft(i);
        self.drop_held(i);
        self.hand_down_pack(i);
        self.spill_pack(i);
        (self.agents.boat[i], self.agents.cask[i]) = (-1, false);
        self.lay_down(i);
        self.hang_horn(i);
        self.drop_lots(i);
        self.leave_arms(i);
        self.leave_bucket(i);
        self.bequeath(i);
        self.leave_wages(i);
        if self.decays {
            self.leave_body(i, why);
        } else {
            self.feed_soil(self.tile(i), 0.3);
        }
        self.agents.energy[i] = 0.0;
        self.agents.died[i] = why;
    }
}
