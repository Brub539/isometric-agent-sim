//! The door to the browser: one island at a time, for web/src/engine.js, and a school, for
//! web/src/school.js. Plain functions over one
//! memory, no glue code. Whatever is large stays here, and the page reads it in place.

use std::cell::RefCell;

use crate::rng::Rng;
use crate::brain::genome::{of, Mutation, GENES};
use crate::brain::network::odds;
use crate::brain::reasons::Usual;
use crate::brain::WHOLE;
use crate::columns::{AsColumn, Column};
use crate::constants::{ADVANCES, BUILDINGS, DAY, OF_FIELDS, SIZES as TAKES, TICKS_WERE};
use crate::agent::arrival::BAND;
use crate::evolution::chronicle::{walled, Chronicle};
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::goals::services::Services;
use crate::goals::hours::Habits;
use crate::goals::steady::Steady;
use crate::settings::*;
use crate::simulation::World;
use crate::world::families::Care;
use crate::training::island::{ROOM_FOR_ONE, SIZES};
use crate::training::ppo::*;
use crate::training::school::*;
use crate::world::board::BOARD;
use crate::world::stages::{limits_with, usual_limits, Earned};

const ALL: u32 = EVERY_PART;
/// Ticks after which the page wants to know anew who belongs together, as BELONGS in web/src/groups.js.
const LOOKS: i32 = 20;

#[derive(Default)]
struct Page {
    island: Option<Population>,
    teacher: Option<Teacher>,
    /// The round of all teachers together, and how many people are left on islands that ended.
    all: Round,
    kept: f64,
    story: Vec<f64>,
    /// What is still to be done to the island, if it is one that a teacher has had.
    tale: Option<Tale>,
    /// Where the last answer lies: address, length, bytes per number, and whether signed (1) or a
    /// fraction (2).
    answer: [usize; 4],
    numbers: Vec<f32>,
    /// Four numbers for every event since they were last read: kind, who, to whom, on which tile.
    events: Vec<i32>,
    chronicle: Chronicle,
    /// What weighed in somebody's last choice: who, when it was, and the answer.
    weighed: (i32, i32, Vec<f32>),
    /// Do the next islands have the chain from field to winter? None for what is usual.
    chain: Option<bool>,
    /// And do their people pass on work? None for what is usual.
    passes: Option<bool>,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
}

fn on<R>(f: impl FnOnce(&mut Page) -> R) -> R {
    PAGE.with_borrow_mut(f)
}

fn tell(answer: &mut [usize; 4], column: Column) -> bool {
    let (kind, at, n, size) = column.raw();
    let sort = match kind.as_bytes()[0] {
        b'i' => 1,
        b'f' => 2,
        _ => 0,
    };
    *answer = [at as usize, n, size, sort];
    true
}

#[no_mangle]
pub extern "C" fn take(bytes: usize) -> *mut u8 {
    Box::leak(vec![0u8; bytes].into_boxed_slice()).as_mut_ptr()
}

/// # Safety
/// `at` must come from `take` with the same number of bytes.
#[no_mangle]
pub unsafe extern "C" fn give_back(at: *mut u8, bytes: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, bytes)));
}

#[no_mangle]
pub extern "C" fn answer() -> *const usize {
    on(|p| p.answer.as_ptr())
}

/// A new island. Its people all have one brain, each with some changes of its own, and pass them on. `untrained`:
/// 0 for nobody, 1 for every other band and 2 for all has brains that never learned anything.
///
/// # Safety
/// `brain` must point at GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn begin(size: usize, people: usize, seed: f64, brain: *const f32, untrained: usize) {
    let brain = std::slice::from_raw_parts(brain, GENES);
    let set = Settings { w: size, h: size, founders: people, parts: ALL };
    let mutation = Mutation { odds: 0.01, size: 0.3 };
    let customs = Customs { mind: WHOLE, mutation, ..Customs::default() };
    let stock = stock::varied(brain, 48, mutation, seed as u64);
    on(|p| {
        let mut island = Population::new(set, seed as u64, stock, customs);
        let knows_nothing = |w: &World, i: usize| match untrained {
            0 => false,
            1 => w.agents.house[i] as usize / BAND % 2 == 0,
            _ => true,
        };
        island.unlearn(knows_nothing);
        if let Some(on) = p.chain {
            island.world.set_chain(on);
        }
        if let Some(on) = p.passes {
            island.world.set_passes(on);
        }
        p.chronicle = Chronicle::begin(&island.world, |i| if knows_nothing(&island.world, i) { 0.0 } else { 1.0 });
        p.island = Some(island);
        (p.tale, p.weighed) = (None, (-1, -1, vec![]));
    })
}

/// Has the next islands live with the chain from field to winter, or without it.
#[no_mangle]
pub extern "C" fn chain(yes: usize) {
    on(|p| p.chain = Some(yes > 0))
}

/// Has the people of the next islands pass on work, or not: see world/calls.rs.
#[no_mangle]
pub extern "C" fn passes(yes: usize) {
    on(|p| p.passes = Some(yes > 0))
}

/// An island to compare brains on: everybody has the very same one, and nothing is changed at birth.
///
/// # Safety
/// `brain` must point at GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn examine(seed: f64, brain: *const f32) {
    let brain = of(std::slice::from_raw_parts(brain, GENES));
    let [w, h] = [SIZES[0]; 2];
    let set = Settings { w, h, founders: w * h / ROOM_FOR_ONE, parts: ALL };
    let customs = Customs { mind: WHOLE, frozen: true, ..Customs::default() };
    let stock = vec![stock::one(&brain)];
    on(|p| {
        p.island = Some(Population::new(set, seed as u64, stock, customs));
        p.tale = None;
    })
}

/// Opens a school: one of several teachers of the same brain, with so many islands. `from` holds
/// nothing for an untrained brain, GENES numbers for a brain, or STATE numbers to go on where a
/// school stopped. `winters`: how far summer and winter lie apart at first, 1 for as far as in the
/// end. `again`: the share of islands that begin some time before everyone died on another one. `look`: decisions
/// that one step of learning looks at, and `rate`: how large that step is.
///
/// # Safety
/// `from` must point at `n` numbers.
#[no_mangle]
pub unsafe extern "C" fn open_school(
    seed: f64,
    islands: usize,
    from: *const f32,
    n: usize,
    winters: f64,
    again: f64,
    look: usize,
    rate: f32,
) {
    let from = std::slice::from_raw_parts(from, n);
    let recipe = Recipe { mild: winters, look, rate, ..RECIPE };
    let mut trainer = Trainer::untrained(seed as u64, recipe, ALL, WHOLE);
    match n {
        GENES => trainer.go_on_from(from),
        STATE => trainer.resume(from),
        _ => {}
    }
    trainer.swing = trainer.swing.max(winters);
    on(|p| p.teacher = Some(Teacher::new(trainer, islands, again)))
}

/// Lets one island live on for so many ticks. Answers how much was decided in this round so far.
#[no_mangle]
pub extern "C" fn live(ticks: usize) -> usize {
    on(|p| p.teacher.as_mut().map_or(0, |t| t.live(ticks)))
}

/// Ends the round. Answers with what came of it for this teacher, as `Round::told`.
#[no_mangle]
pub extern "C" fn weigh() -> bool {
    on(|p| {
        let Some(t) = &mut p.teacher else { return false };
        p.numbers = t.weigh().told().map(|v| v as f32).to_vec();
        p.numbers.push(t.kept as f32);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// What came of the round for all teachers together, and how much of it one step of learning looks
/// at. Answers how many steps it takes to look at everything once.
///
/// # Safety
/// `all` must point at as many numbers as `weigh` answers with.
#[no_mangle]
pub unsafe extern "C" fn together(all: *const f32) -> usize {
    let all = std::slice::from_raw_parts(all, Round::TOLD + 1);
    on(|p| {
        let told = std::array::from_fn(|k| all[k] as f64);
        (p.all, p.kept) = (Round::from_told(told), all[Round::TOLD] as f64);
        let look = p.teacher.as_ref().map_or(1, |t| t.trainer.recipe.look);
        (p.all.decided as usize / look).max(1)
    })
}

/// Everything will be looked at once more, in a new order.
#[no_mangle]
pub extern "C" fn shuffle() {
    on(|p| p.teacher.as_mut().map(Teacher::shuffle));
}

/// Answers with what this teacher finds in the k-th of `of` parts of what was decided.
#[no_mangle]
pub extern "C" fn find(k: usize, of: usize) -> bool {
    on(|p| {
        let Some(t) = &p.teacher else { return false };
        p.numbers = t.find(k, of, &p.all);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Takes the step that all teachers found together.
///
/// # Safety
/// `found` must point at FOUND numbers.
#[no_mangle]
pub unsafe extern "C" fn step(found: *mut f32) {
    let found = std::slice::from_raw_parts_mut(found, FOUND);
    on(|p| p.teacher.as_mut().map(|t| t.take(found)));
}

/// Life goes on, with what was learned.
#[no_mangle]
pub extern "C" fn go_on() {
    on(|p| p.teacher.as_mut().map(|t| t.go_on(&p.all, p.kept)));
}

/// All that the school has learned. It begins with the brain.
#[no_mangle]
pub extern "C" fn learned() -> bool {
    on(|p| {
        let Some(t) = &p.teacher else { return false };
        p.numbers = t.trainer.state();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// What the people of this teacher would do in moments that differ in one thing, with two brains:
/// five numbers for each moment, see `Teacher::answers`.
///
/// # Safety
/// `brains` must point at twice GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn answers(brains: *const f32) -> bool {
    let brains = std::slice::from_raw_parts(brains, 2 * GENES);
    let both = [0, 1].map(|k| of(&brains[k * GENES..][..GENES]));
    on(|p| {
        let Some(t) = &p.teacher else { return false };
        p.numbers = t.answers(&both).as_flattened().iter().map(|&v| v as f32).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// An island at a glance, for a small picture: tiles along its side, the tick, how many are alive and
/// how far summer and winter lie apart. Then three numbers for each of the living: where it is, and how
/// full it is.
fn at_a_glance(w: &World, out: &mut Vec<f32>) {
    out.extend([w.set.w as f32, w.tick as f32, w.alive() as f32, w.swing as f32]);
    let a = &w.agents;
    for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0) {
        out.extend([a.x[i] as f32, a.y[i] as f32, (a.energy[i] / a.cap[i]) as f32]);
    }
}

/// All islands of this teacher: for each its number, how many landed, whether it began again from a
/// saved moment, how many were left on the one before it or -1, and then as `at_a_glance`.
#[no_mangle]
pub extern "C" fn glance() -> bool {
    on(|p| {
        let Some(t) = &p.teacher else { return false };
        p.numbers.clear();
        for g in t.grounds() {
            p.numbers.extend([
                g.number as f32,
                g.landed() as f32,
                g.again as u8 as f32,
                g.before as f32,
            ]);
            at_a_glance(g.world(), &mut p.numbers);
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The same for the one island of the page.
#[no_mangle]
pub extern "C" fn look_in() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers.clear();
        p.events.clear();
        at_a_glance(&island.world, &mut p.numbers);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// What kind of ground each tile has: on the island with this number, or with -1 on the one of the page.
#[no_mangle]
pub extern "C" fn ground(number: i32) -> bool {
    on(|p| {
        let of_teacher = |t: &Teacher| {
            let g = t.grounds().iter().find(|g| g.number as i32 == number)?;
            Some(g.world().map.kind.iter().map(|&k| k as f32).collect())
        };
        let kinds: Option<Vec<f32>> = match number {
            -1 => p.island.as_ref().map(|i| i.world.map.kind.iter().map(|&k| k as f32).collect()),
            _ => p.teacher.as_ref().and_then(of_teacher),
        };
        let Some(kinds) = kinds else { return false };
        p.numbers = kinds;
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The story of the k-th island until now, for `open_story` on another engine.
#[no_mangle]
pub extern "C" fn story(k: usize) -> bool {
    on(|p| {
        let Some(t) = &p.teacher else { return false };
        let Some(g) = t.grounds().get(k) else { return false };
        p.story = g.story.write(g.world().tick);
        tell(&mut p.answer, p.story[..].column())
    })
}

/// The brains that the last story needs, in the order of their rounds.
#[no_mangle]
pub extern "C" fn brains() -> bool {
    on(|p| {
        let (Some(t), Some((story, _))) = (&p.teacher, Story::read(&p.story)) else { return false };
        p.numbers = story.rounds().iter().flat_map(|r| t.brains[r].iter().copied()).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Begins an island that a teacher has had, to live it again up to the same moment and on from there.
/// Returns the tick of that moment.
///
/// # Safety
/// `story` must point at the `n` numbers that `story` answered with, and `brains` at the `m` of
/// `brains`.
#[no_mangle]
pub unsafe extern "C" fn open_story(
    story: *const f64,
    n: usize,
    brains: *const f32,
    m: usize,
) -> i32 {
    let story = std::slice::from_raw_parts(story, n);
    let brains = std::slice::from_raw_parts(brains, m);
    let Some((story, until)) = Story::read(story) else { return -1 };
    let brains = story.rounds().into_iter().zip(brains.chunks_exact(GENES).map(of)).collect();
    on(|p| {
        let mut tale = Tale::new(story, brains);
        let island = tale.begin(WHOLE);
        p.chronicle = Chronicle::begin(&island.world, |_| 1.0);
        (p.island, p.tale) = (Some(island), Some(tale));
        until
    })
}

/// Runs the island; returns how many are alive.
#[no_mangle]
pub extern "C" fn tick(times: usize) -> usize {
    on(|p| {
        let Some(island) = &mut p.island else { return 0 };
        for _ in 0..times {
            if island.world.told_to_farm {
                island.world.send_to_fields();
            }
            island.tick();
            if let Some(tale) = &mut p.tale {
                tale.go_on(island);
            }
            p.chronicle.note(&island.world);
            for e in &island.world.events {
                p.events.extend([e.kind as i32, e.who, e.whom, e.tile as i32]);
            }
        }
        island.world.alive()
    })
}

/// One list of the world by name; false if there is none.
///
/// # Safety
/// `name` must point at `n` bytes.
#[no_mangle]
pub unsafe extern "C" fn column(name: *const u8, n: usize) -> bool {
    let name = std::str::from_utf8(std::slice::from_raw_parts(name, n)).unwrap_or("");
    on(|p| {
        let column = p.island.as_ref().and_then(|i| i.world.column(name));
        column.is_some_and(|c| tell(&mut p.answer, c))
    })
}

/// Somebody shapes tile t from outside, by the rules that hold for people: puts two loads of stone on a wall
/// (0), digs two loads of earth away (1) or heaps two up (2), sets the pillars of a floor (3), clears
/// away all of that (4), puts up a home (5), or asks something of a village
/// (6, 7, and from 10 on: see `World::ask`). False if the island does not allow it.
#[no_mangle]
pub extern "C" fn shape(what: usize, t: usize) -> bool {
    on(|p| match &mut p.island {
        Some(i) if matches!(what, 6 | 7) || what >= 10 => i.world.ask(what, t),
        Some(i) => i.world.shape_by_hand(what, t),
        _ => false,
    })
}

/// How many of the 4 by 4 patches of tile t are firm.
#[no_mangle]
pub extern "C" fn firm(t: usize) -> u32 {
    on(|p| p.island.as_ref().map_or(0, |i| i.world.firm(t)))
}

/// The table of sizes: for each building the squares across and deep before there was a choice or 0 0, those chosen and those in
/// force, the patches that must be firm, whether it has a door, and the squares it keeps from any roof.
#[no_mangle]
pub extern "C" fn sizes() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers.clear();
        for (size, now) in TAKES.iter().zip(&island.world.sizes) {
            let both = [size.before.unwrap_or([0, 0]), size.chosen, *now];
            p.numbers.extend(both.as_flattened().iter().map(|&n| n as f32));
            p.numbers.extend([size.firm as f32, size.door as u8 as f32, size.apart as f32]);
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// From now on this building takes so many squares. What stands already keeps its size.
#[no_mangle]
pub extern "C" fn resize(what: usize, across: u8, deep: u8) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.set_size(what, [across, deep])))
}

/// The table of limits: for each thing the most people at once as proposed, and what is in force now, 0 for no limit.
/// Then the same for what is planned: how many inside, and at work.
#[no_mangle]
pub extern "C" fn limits() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        let shown = |k: usize| if w.has_limits && w.limits[k] < u8::MAX { w.limits[k] as f32 } else { 0.0 };
        p.numbers = LIMITS.iter().enumerate().flat_map(|(k, limit)| [limit.most as f32, shown(k)]).collect();
        p.numbers.extend(PLANNED_LIMITS.iter().flat_map(|&(_, inside, at_work)| [inside as f32, at_work as f32]));
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// From now on at most so many people can be there at once, or any number with 0. Whoever is there already stays.
#[no_mangle]
pub extern "C" fn limit(what: usize, most: u8) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.set_limit(what, most)))
}

/// What lies in each core building: the row of the home, and its wood, charcoal, iron blades and points.
#[no_mangle]
pub extern "C" fn wares() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        let line = |h: usize| [h as f64, w.kept_in(h, Good::Wood), w.kept_in(h, Good::Coal), w.kept_in(h, Good::Blade), w.kept_in(h, Good::Point)];
        p.numbers = (0..w.homes.len()).filter(|&h| w.homes.what[h] > 0).flat_map(line).map(|v| v as f32).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The center of each village that has begun one: the tile of its hall, the first tile of its ground, the way of its door, how many
/// homes its village has and may have, the uids of the three who run it or -1, and how many parts it has. Then each of them: which
/// of PARTS_OF_CENTER, its bay along x and along y, its floor, and how much of it stands, from 0 to 1.
#[no_mangle]
pub extern "C" fn centers() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        p.numbers.clear();
        for c in w.centers.iter().filter(|c| !c.parts.is_empty()) {
            let v = w.villages.number.iter().position(|&n| n >= 0 && n == c.of);
            let corner = w.map.grid.tile(c.corner.0, c.corner.1).unwrap_or(0);
            let homes = v.map_or([0, 0], |v| [*w.places.homes_of.get(v).unwrap_or(&0), w.homes_allowed(v)]);
            let runs = v.map_or([-1; 3], |v| [w.villages.planner[v], w.villages.deputies[v][0], w.villages.deputies[v][1]]);
            p.numbers.extend([c.tile as f32, corner as f32, c.way as f32, homes[0] as f32, homes[1] as f32]);
            p.numbers.extend(runs.map(|uid| uid as f32));
            let core = c.holds_core().and_then(|p| c.parts.iter().position(|q| q == p));
            p.numbers.push(core.map_or(-1.0, |k| k as f32));
            p.numbers.push(c.parts.len() as f32);
            for part in &c.parts {
                let stands = if part.done { 1.0 } else { w.begun_share(c) };
                p.numbers.extend([part.kind as f32, part.at[0] as f32, part.at[1] as f32, part.at[2] as f32, stands as f32, part.made as f32]);
            }
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Do families look after their children as in world/families.rs, from now on?
#[no_mangle]
pub extern "C" fn families(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.care = if yes > 0 { Care::ALL } else { Care::NONE };
        true
    })
}

/// Every home with a family, and who lives there: the tile of the home, the number of the family, for how many days its food lasts
/// them, for how many they would like it to last, and how many live there. Then each of them: its row, its years, how full it is from
/// 0 to 1, the uid of who looks after it or -1 for the grown, the tile of the home of others from which it last took food or -1 and
/// how many ticks ago, and the uid of who last gave it food or -1 and how many ticks ago.
#[no_mangle]
pub extern "C" fn households() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let (w, a) = (&island.world, &island.world.agents);
        let mut lives: std::collections::BTreeMap<i32, Vec<usize>> = Default::default();
        for i in (0..a.len()).filter(|&i| a.energy[i] > 0.0 && a.home[i] >= 0) {
            lives.entry(a.home[i]).or_default().push(i);
        }
        p.numbers.clear();
        for (t, who) in lives {
            let Some(h) = w.home_on(t as usize).filter(|&h| w.homes.village[h] < 0) else { continue };
            p.numbers.extend([t as f32, w.homes.house[h] as f32, w.days_of_food(t as usize) as f32, w.days_wanted() as f32, who.len() as f32]);
            for i in who {
                let minder = if a.age[i] < ADULT { w.minder_of(i).map_or(-1, |m| a.uid[m]) } else { -1 };
                let ago = |at: i32| if at < 0 { -1 } else { w.tick - at };
                p.numbers.extend([i as f32, a.age[i] as f32 / LIFE_YEAR as f32, w.fullness(i) as f32, minder as f32]);
                p.numbers.extend([a.stole_from[i], ago(a.stole_at[i]), a.fed_by[i], ago(a.fed_at[i])].map(|v| v as f32));
            }
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The table of what the core buildings cost and do: for each line the building, the value in force, the usual one, the least and
/// the most.
#[no_mangle]
pub extern "C" fn facts() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let line = |(fact, now): (&Fact, &f64)| [fact.of as f64, *now, fact.value, fact.range[0], fact.range[1]].map(|v| v as f32);
        p.numbers = FACTS.iter().zip(&island.world.facts).flat_map(line).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The names of its lines, as the bytes of one text with a line for each.
#[no_mangle]
pub extern "C" fn fact_names() -> bool {
    on(|p| {
        let all = FACTS.map(|fact| fact.name).join("\n");
        p.numbers = all.bytes().map(f32::from).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Changes a line of that table on this island.
#[no_mangle]
pub extern "C" fn fact(k: usize, value: f64) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.set_fact(k, value)))
}

/// How much of each kind a village may have (constants/earned.rs), kind by kind: what each upgrade adds, the start and the ceiling, each
/// as proposed and as it is in force now.
#[no_mangle]
pub extern "C" fn earned() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let line = |e: &Earned| e.adds.iter().chain([&e.start, &e.most]).map(|&n| n as f32).collect::<Vec<_>>();
        let pairs = usual_limits().into_iter().zip(&island.world.places.limits);
        p.numbers = pairs.flat_map(|(a, b)| line(&a).into_iter().zip(line(b)).flat_map(|(a, b)| [a, b])).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Changes one of those on this island: what an upgrade adds to a kind, or after all upgrades the start and the ceiling.
#[no_mangle]
pub extern "C" fn earn(kind: usize, what: usize, much: u16) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.set_earned(kind, what, much)))
}

/// What each stage asks of a village that wants to get there (constants/rise.rs): as proposed, and what is in force now.
#[no_mangle]
pub extern "C" fn stage_asks() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let pairs = GROWTH_STAGES.iter().zip(&island.world.stage_asks);
        p.numbers = pairs.flat_map(|(s, now)| s.asks.iter().zip(now).flat_map(|(a, b)| [*a as f32, *b as f32])).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Changes one of those on this island.
#[no_mangle]
pub extern "C" fn stage_ask(stage: usize, what: usize, much: f64) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.set_ask(stage, what, much)))
}

/// Switches these limits off or on again.
#[no_mangle]
pub extern "C" fn staging(is_on: bool) -> bool {
    on(|p| p.island.as_mut().map(|i| i.world.set_stages(is_on)).is_some())
}

/// Switches all limits off or on again, and the spot that everybody has with them.
#[no_mangle]
pub extern "C" fn limiting(is_on: bool) -> bool {
    on(|p| p.island.as_mut().map(|i| i.world.has_limits = is_on).is_some())
}

/// From now on village planners pay this share of what is usual for work, or offer none with 0.
#[no_mangle]
pub extern "C" fn wages(share: f64) -> bool {
    on(|p| p.island.as_mut().map(|i| i.world.pays = share).is_some())
}

/// Who decides what a village opens: 0 nobody, everything can be done at any time; 1 its planners, and only what they chose can
/// be begun; 2 its planners, but nothing is locked.
#[no_mangle]
pub extern "C" fn planners(how: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        (island.world.has_planners, island.world.locks) = (how > 0, how != 2);
        true
    })
}

/// What people can do about poison and illness: 0 nothing, 1 cook in pots, 2 that and healers.
#[no_mangle]
pub extern "C" fn healing(how: usize) -> bool {
    on(|p| p.island.as_mut().map(|i| (i.world.pots, i.world.healers) = (how > 0, how > 1)).is_some())
}

/// How many animals there have been: for each look six numbers, the tick, how many of each kind in the order of
/// KIND_NAMES, and how many of all that families keep. The last is how it is now.
#[no_mangle]
pub extern "C" fn beasts() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        let mut all = p.chronicle.beasts.clone();
        if all.last().is_none_or(|b| b.0 < w.tick) {
            all.push((w.tick, w.count_animals()));
        }
        p.numbers = all
            .iter()
            .flat_map(|(tick, n)| std::iter::once(*tick as f32).chain(n.map(|v| v as f32)))
            .collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Lets so many animals of a kind loose where they find food and nobody is near.
#[no_mangle]
pub extern "C" fn let_loose(kind: u8, many: usize) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.let_loose(kind, many) > 0))
}

/// Takes all animals of a kind off the island.
#[no_mangle]
pub extern "C" fn take_away(kind: u8) -> bool {
    on(|p| p.island.as_mut().is_some_and(|i| i.world.take_away(kind) > 0))
}

/// What is on tile t that people share: which of LIMITS, how many have a place there, and how many can.
#[no_mangle]
pub extern "C" fn places(t: usize) -> bool {
    on(|p| {
        let Some((what, taken, most)) = p.island.as_ref().and_then(|i| i.world.places_on(t)) else { return false };
        p.numbers = vec![what as f32, taken as f32, most as f32];
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Every square of the island for one building with its door that way, or any way with 4: see `World::squares_for`.
#[no_mangle]
pub extern "C" fn squares(what: usize, way: u8) -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers = island.world.squares_for(what, way);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Would this building stand around tile t, with its door that way? See `World::judge`.
#[no_mangle]
pub extern "C" fn judge(what: usize, t: usize, way: u8) -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers = island.world.judge(what, t, way);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Puts it up there, by the same rules. False if it does not fit.
#[no_mangle]
pub extern "C" fn put_up(what: usize, t: usize, way: u8) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let plot = island.world.plot_for(what, t, way);
        island.world.put_up(what, plot).is_ok()
    })
}

/// Lets the island live for so many ticks and then gives every village the four core buildings, whole and in working order, near its
/// store: for whoever wants to see them at once. Where there is no village yet, the best hut becomes the store of one.
#[no_mangle]
pub extern "C" fn give_cores(ticks: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        (0..ticks).for_each(|_| island.tick());
        let w = &mut island.world;
        if w.villages.tile.is_empty() {
            w.ask(7, 0);
        }
        w.give_cores()
    })
}

/// An island with nobody on it, and one of everything laid out beside a stream, with the sizes given: two numbers
/// for each building. Answers with six for each thing: what, its corner or -1 where there was no room, squares along
/// x and y, the way of its door and its middle square.
///
/// # Safety
/// `sizes` must point at twice BUILDINGS numbers.
#[no_mangle]
pub unsafe extern "C" fn lay_out(sizes: *const f32) -> bool {
    let sizes = std::slice::from_raw_parts(sizes, 2 * BUILDINGS);
    let sizes = std::array::from_fn(|k| [sizes[2 * k] as u8, sizes[2 * k + 1] as u8]);
    on(|p| {
        let set = Settings { w: 128, h: 128, founders: 34, parts: ALL };
        let mut island = Population::new(set, BOARD.0, vec![], Customs { mind: WHOLE, ..Customs::default() });
        p.numbers = island.world.lay_out(sizes);
        p.island = Some(island);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// What happened between people since the last call.
#[no_mangle]
pub extern "C" fn events() -> bool {
    on(|p| {
        p.numbers = p.events.iter().map(|&v| v as f32).collect();
        p.events.clear();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Who belongs together and who holds which land, as a watcher sees it: how many rows of people there
/// are, the group of each or -1, the family of each, and then for each block of BLOCK tiles the eight
/// numbers of a `Claim`. Ask now and then, not every tick.
#[no_mangle]
pub extern "C" fn territory() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let seen = p.chronicle.seen(&island.world, LOOKS);
        p.numbers = vec![seen.people.len() as f32];
        p.numbers.extend(seen.people.iter().chain(&seen.families).map(|&g| g as f32));
        for c in &seen.blocks {
            let (at, whose, sound) = c.post;
            p.numbers.extend([c.group as f32, c.how, c.rival as f32, c.part, c.family as f32]);
            p.numbers.extend([at as f32, whose as f32, sound]);
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// What each forager thinks of forager i: two numbers for each row, how it likes them, from -1 to 1, and how it fears
/// them, from 0 to 1.
#[no_mangle]
pub extern "C" fn regarded(i: usize) -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let (w, n) = (&island.world, island.world.agents.len());
        if !w.standing || i >= n {
            return false;
        }
        let of = |j: usize| if j != i && w.agents.energy[j] > 0.0 { [w.likes(j, i), w.fears(j, i)] } else { [0.0; 2] };
        p.numbers = (0..n).flat_map(of).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Where each forager is going, as a tile, or -1: one number for each row.
#[no_mangle]
pub extern "C" fn goals() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers = island.world.agents.goal_to.iter().map(|&t| t as f32).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Has the whole island do one thing with its dead: see AS_THEY_CHOOSE and the customs beside it.
#[no_mangle]
pub extern "C" fn custom(which: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.custom = which.min(IN_BEASTS as usize) as u8;
        true
    })
}

/// Do bodies rot and make others ill, from now on? When that ends, those that lie about or in the ground are gone.
#[no_mangle]
pub extern "C" fn rot(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.let_rot(yes > 0);
        true
    })
}

/// Tells everybody to farm, or leaves it to them again. Answers whether they are told now.
#[no_mangle]
pub extern "C" fn farm(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.told_to_farm = yes > 0 && island.world.harvests;
        p.numbers = vec![island.world.told_to_farm as u8 as f32];
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Lights a hut for whoever watches, and tells some to answer it: see `World::light_by_hand`. Its tile, or -1.
#[no_mangle]
pub extern "C" fn light(told: usize, buckets: usize) -> i32 {
    on(|p| p.island.as_mut().and_then(|i| i.world.light_by_hand(told, buckets)).map_or(-1, |t| t as i32))
}

/// What people are about who move herds together: for each plan how many numbers follow for it, its stage and its aim (see
/// world/drives.rs), the middle of the herd and how far it spreads, where it is to go, how many take part and how many tiles of way
/// are left; then for each of them where it is to stand and whether it waits there; then every second tile of the way.
#[no_mangle]
pub extern "C" fn plans() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        p.numbers.clear();
        for plan in w.plans.iter().flatten() {
            let way: Vec<usize> = if plan.aim == crate::world::drives::Aim::Rope { vec![] } else { w.way_of(plan).into_iter().step_by(2).collect() };
            let (to, hands) = (w.map.grid.centre(plan.to), &plan.hands);
            p.numbers.extend([(9 + 3 * hands.len() + 2 * way.len()) as f64, plan.stage as u8 as f64, plan.aim as u8 as f64, plan.spot.0, plan.spot.1, plan.spread, to.0, to.1, hands.len() as f64, way.len() as f64].map(|v| v as f32));
            p.numbers.extend(hands.iter().flat_map(|h| [h.post.0 as f32, h.post.1 as f32, h.waits as u8 as f32]));
            p.numbers.extend(way.into_iter().flat_map(|t| { let (x, y) = w.map.grid.centre(t); [x as f32, y as f32] }));
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The mines that villages work, see world/tracks.rs: for each the number of its village, its entrance, how far it has come, the
/// loads that came out and that its cart brought to the store; then the cart: how far it is made, the block that it stands in or -1,
/// where it is on the track, which way it rolls, what is in it and how much, and who goes with it, a row, or -1, and whether an ox pulls;
/// then how many tiles the track has, and each of them with how sound it is.
#[no_mangle]
pub extern "C" fn tracks() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        p.numbers.clear();
        for (k, l) in w.lines.iter().enumerate().filter(|(_, l)| l.village >= 0) {
            let c = &l.cart;
            let by = if c.by < 0 { None } else { w.row_of(c.by) };
            let drawn = by.is_some_and(|i| w.agents.leads[i] >= 0);
            let line = [l.village as f64, l.mouth as f64, w.mine_step(k) as f64, l.out, l.hauled, c.made, c.cell as f64, c.along, c.way, c.lode as f64, c.load];
            p.numbers.extend(line.map(|v| v as f32));
            p.numbers.extend([by.map_or(-1.0, |i| i as f32), drawn as u8 as f32, l.path.len() as f32]);
            p.numbers.extend(l.path.iter().flat_map(|&t| [t as f32, w.tiles.rails[t as usize] as f32]));
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Do villages make carts for their mines and lay tracks to them? What is there stays.
#[no_mangle]
pub extern "C" fn carts(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.lay_tracks(yes > 0);
        true
    })
}

/// Sends people to drive the wild cattle around (x, y) to tile t, into the pen if it lies in one. Answers 1 if they set out, or
/// else less than 0: minus one less the reason, by the order of `Why`.
#[no_mangle]
pub extern "C" fn send_drive(x: f64, y: f64, t: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let there = t < island.world.map.kind.len();
        let sent = if there { island.world.send_drive((x, y), t) } else { Err(crate::world::drives::Why::NoWay) };
        p.numbers = vec![sent.map_or_else(|why| -1.0 - why as u8 as f32, |_| 1.0)];
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Do people hunt wild animals only when they are hungry, from now on?
#[no_mangle]
pub extern "C" fn spares(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.spares = yes > 0;
        true
    })
}

/// Do villages that were robbed raise walls around their centers, from now on? What stands stays.
#[no_mangle]
pub extern "C" fn rings(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.has_rings = yes > 0;
        true
    })
}

/// How many times BASE_SPEED do people walk about their own business, from now on?
#[no_mangle]
pub extern "C" fn walks_at(times: f64) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.walks_at = times.clamp(1.0, 5.0);
        true
    })
}

/// Do people mind the way from now on, when they choose what to do?
#[no_mangle]
pub extern "C" fn minds_way(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.minds_way = if yes > 0 { MINDS_WAY } else { 0.0 };
        true
    })
}

/// Do woods last from now on: fires that take a log and no whole tree, stumps that sprout, and young trees that are left?
#[no_mangle]
pub extern "C" fn woods_last(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let w = &mut island.world;
        (w.saves_wood, w.stumps, w.spares_young) = (yes > 0, yes > 0, yes > 0);
        w.count_all_wood();
        true
    })
}

/// How full do both parents have to be before they have a child, from now on, from 0 to 1?
#[no_mangle]
pub extern "C" fn birth_full(share: f64) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.birth_full = share.clamp(0.0, 1.0);
        true
    })
}

/// Do people set about a hunt by a plan that is written out, from now on?
#[no_mangle]
pub extern "C" fn attacks(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.scripted = yes > 0;
        true
    })
}

/// Do packs of wolves keep to areas of their own from now on, so that there is only room for so many?
#[no_mangle]
pub extern "C" fn packs(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.pack_size = if yes > 0 { HOLDS_AREA } else { 0 };
        true
    })
}

/// Do some cook, carry water, bury the dead and herd for all, does the village feed whoever has a trade, and do they keep to it, from now on?
#[no_mangle]
pub extern "C" fn services(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.services = Services::all(yes > 0);
        island.world.keeping = Steady::all(yes > 0);
        true
    })
}

/// Does everybody with a trade keep hours, is everybody home by dark, and do guards watch in turns by night, from now on?
#[no_mangle]
pub extern "C" fn hours(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.habits = Habits::all(yes > 0);
        true
    })
}

/// The usual hours of each trade, in the order of their names: the ticks of the day in which they begin and end and in which their break
/// comes, or -1 three times for a trade without any. Each person's own are in `agents.works_from`, `works_long` and `rests_at`, and what
/// part of its day it is for somebody in `agents.part`.
#[no_mangle]
pub extern "C" fn trade_hours() -> bool {
    on(|p| {
        p.numbers.clear();
        for (trade, h) in HOURS.iter().enumerate() {
            let has = crate::goals::hours::has_hours(trade);
            let row = if has { [h.from, h.from + h.long, h.rests] } else { [-1; 3] };
            p.numbers.extend(row.map(|n| n as f32));
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Do animals come to the help of their own and turn on whoever hurts them, from now on?
#[no_mangle]
pub extern "C" fn stands(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.stands = yes > 0;
        true
    })
}

/// Do people weed in time, and may villages choose dung, water, ditches and covers for their fields, from now on?
#[no_mangle]
pub extern "C" fn better_farming(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let w = &mut island.world;
        (w.dungs, w.waters_beds, w.digs_ditches, w.covers_beds, w.weeds_soon) = (yes > 0, yes > 0, yes > 0, yes > 0, yes > 0);
        w.places.limits[OF_FIELDS] = limits_with(yes > 0)[OF_FIELDS];
        true
    })
}

/// Lets each family see to its animals by itself in its spare time, or leaves that to what people choose.
#[no_mangle]
pub extern "C" fn farms(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.farms = yes > 0;
        p.numbers = vec![yes.min(1) as f32];
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Gives every family that has a home, or builds one later, an animal that pulls, a plow and a sledge, or leaves
/// that to them again. Answers whether they are given now.
#[no_mangle]
pub extern "C" fn teams(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        island.world.gives_teams = yes > 0;
        if yes > 0 {
            island.world.give_teams();
        }
        p.numbers = vec![yes.min(1) as f32];
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Tells the person in this row to go for a goal, by its number, at the nearest place that is right for it.
/// Answers 1 if they set out, and 0 if there is no such place, or nobody.
#[no_mangle]
pub extern "C" fn order(i: usize, goal: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let a = &island.world.agents;
        let there = i < a.len() && a.energy[i] > 0.0 && a.age[i] >= ADULT / 2 && goal < GOALS;
        if there && goal == MINE as usize {
            island.world.know_mines_around(i);
        }
        let place = if there { island.world.place_for(i, goal as u8) } else { None };
        if let Some((at, who)) = place {
            island.world.agents.asleep[i] = 0;
            island.order(i, goal as u8, at, who);
        }
        p.numbers = vec![place.is_some() as u8 as f32];
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// One tick of one brain, layer by layer, in the order of `THOUGHT` in web/src/engine.js.
#[no_mangle]
pub extern "C" fn thought(i: usize) -> bool {
    on(|p| {
        let Some(Some(b)) = p.island.as_ref().and_then(|c| c.brains.get(i)) else { return false };
        let chances = if b.choice.chance > 0.0 {
            odds(&b.thought.logits, &b.choice.can)
        } else {
            [0.0; CHOICES]
        };
        // What was chosen: the goal, the place among those it was told of, whether it went on with what it was at, and
        // when. Then how likely each goal was, and last to go on.
        let c = b.choice.act as usize;
        let (goal, place, on) = match chosen(c) {
            Choose::Goal(goal, q) => (goal, q, false),
            Choose::Ground(goal, _) => (goal, 0, false),
            Choose::GoOn => (b.senses.at, AT_IT, true),
            Choose::Offer(k) => (b.told.hired().get(k).copied().unwrap_or(IDLE), 0, false),
        };
        let mut goals = [0.0; GOALS + 1];
        for (c, chance) in chances.iter().enumerate() {
            let which = match chosen(c) {
                Choose::GoOn => GOALS,
                Choose::Offer(k) if *chance > 0.0 => b.told.hired()[k] as usize,
                _ => goal_of(c, b.senses.at) as usize % GOALS,
            };
            goals[which] += chance;
        }
        let asked = p.island.as_ref().map_or(0, |c| c.world.agents.goal_asked[i]);
        let out = &mut p.numbers;
        out.clear();
        out.extend([goal as f32, place as f32, on as u8 as f32, asked as f32]);
        out.extend(goals);
        out.extend(b.senses.places.as_flattened());
        out.extend(b.senses.me);
        out.extend(b.thought.hidden.as_flattened());
        out.extend(b.choice.memory);
        out.extend(b.memory);
        tell(&mut p.answer, out[..].column())
    })
}

/// What weighed in the last choice of the person in this row, see `Brain::weigh`: the goal and how likely it was,
/// what else it nearly was and how likely, and how likely the goal is out of habit. Then for each of FACTORS, and for
/// memory: how likely the goal would have been without it, how much of it there is, and how much there usually is.
#[no_mangle]
pub extern "C" fn reasons(i: usize) -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let Some(Some(b)) = island.brains.get(i) else { return false };
        let a = &island.world.agents;
        if (p.weighed.0, p.weighed.1) == (a.uid[i], a.goal_asked[i]) {
            return tell(&mut p.answer, p.weighed.2[..].column());
        }
        let grown = |(j, b): (usize, _)| if island.world.agents.age[j] >= ADULT { b } else { None };
        let usual = Usual::of(island.brains.iter().map(Option::as_deref).enumerate().filter_map(grown));
        let Some(w) = b.weigh(&usual) else { return false };
        let mut all = vec![w.goal as f32, w.chance, w.other as f32, w.others, w.habit];
        all.extend(w.without.as_flattened());
        p.weighed = (a.uid[i], a.goal_asked[i], all);
        tell(&mut p.answer, p.weighed.2[..].column())
    })
}

/// The story of the peoples on the island from line `from` on, seven numbers for each: the tick, what (see `What`), which
/// group, on which tile, and three more that depend on what it is.
#[no_mangle]
pub extern "C" fn annals(from: usize) -> bool {
    on(|p| {
        let lines = p.chronicle.moments.get(from..).unwrap_or_default();
        p.numbers = lines
            .iter()
            .flat_map(|m| [m.tick, m.what as i32, m.group, m.tile, m.about[0], m.about[1], m.about[2]])
            .map(|v| v as f32)
            .collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// How each group stands, the largest first: sixteen numbers in the order of STANDING in web/src/story.js.
#[no_mangle]
pub extern "C" fn standings() -> bool {
    on(|p| {
        p.numbers.clear();
        for s in p.chronicle.standings() {
            let ids = [s.group, s.family, s.village].map(|v| v as f32);
            let counts = [s.stage(), s.people, s.grown, s.families, s.huts, s.houses, s.patches, s.neighbours, s.walls, s.gates];
            p.numbers.extend(ids);
            p.numbers.extend(counts.map(|v| v as f32));
            p.numbers.extend([walled(&s) as u8 as f32, s.middle.0 as f32, s.middle.1 as f32]);
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The curves of one group: for each dot the tick, people, homes and patches of land.
#[no_mangle]
pub extern "C" fn curve(group: i32) -> bool {
    on(|p| {
        let dots = p.chronicle.dots.iter().filter(|d| d.group == group);
        p.numbers = dots.flat_map(|d| [d.tick as f32, d.people as f32, d.homes as f32, d.patches as f32]).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// The table of buildings and trades, one after the other: how far it is made, whether it is a trade, grown people for it, its
/// level, who looks after it or -1, then how many others it needs first and which, and how many goods it takes and for each which and how much.
#[no_mangle]
pub extern "C" fn advance_table() -> bool {
    on(|p| {
        p.numbers.clear();
        for (k, a) in ADVANCES.iter().enumerate() {
            let planner = PLANNERS.iter().position(|p| p.looks_after.contains(&k)).map_or(-1.0, |p| p as f32);
            p.numbers.extend([
                a.made as u8 as f32,
                a.trade as u8 as f32,
                a.grown as f32,
                OPENINGS.iter().any(|way| way.opens.contains(&k) && !way.free) as u8 as f32,
                planner,
                a.needs.len() as f32,
            ]);
            p.numbers.extend(a.needs.iter().map(|&k| k as f32));
            p.numbers.push(a.takes.len() as f32);
            p.numbers
                .extend(a.takes.iter().flat_map(|&(good, much)| [good as u8 as f32, much as f32]));
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// How far each group that is followed has come: its number, how many grown people it has, and for each advance in the order of MARK
/// in web/src/advances.js since when it is open, begun and there, how many there are and were, offers made and taken, since when a trade is tried and known and by how many, and how tries ended.
#[no_mangle]
pub extern "C" fn advances() -> bool {
    on(|p| {
        p.numbers.clear();
        for s in p.chronicle.standings() {
            let Some(c) = p.chronicle.advances.groups.get(&s.group) else { continue };
            p.numbers.extend([s.group as f32, s.grown as f32]);
            for m in &c.marks {
                p.numbers.extend([
                    m.open as f32,
                    m.begun as f32,
                    m.first as f32,
                    m.now as f32,
                    m.most as f32,
                    m.offered as f32,
                    m.taken as f32,
                    m.tried as f32,
                    m.known as f32,
                    m.know as f32,
                ]);
                p.numbers.extend(m.ends.map(|n| n as f32));
            }
        }
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// How trained people and untrained ones fare who live on the same island: for each of the two, how many landed, are
/// alive, were born, grew up, died, starved of those, huts that they built and gifts, then how many died of what, in 16 numbers. After both, for each row how much of
/// that brain is trained, or -1.
#[no_mangle]
pub extern "C" fn sides() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers.clear();
        for s in p.chronicle.both() {
            let all = [s.landed, s.alive, s.born, s.grown_up, s.died, s.starved, s.huts, s.gifts];
            p.numbers.extend(all.iter().chain(&s.causes).map(|&v| v as f32));
        }
        let a = &island.world.agents;
        let much = |i: usize| if a.energy[i] > 0.0 { p.chronicle.trained(a.uid[i]).unwrap_or(1.0) } else { -1.0 };
        p.numbers.extend((0..a.len()).map(much));
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Bodies get hungry and thirsty so many times as fast as usual.
#[no_mangle]
pub extern "C" fn needs(times: f64) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        (island.world.burns, island.world.dries) = (times * TICKS_WERE / DAY as f64, times * TICKS_WERE / DAY as f64);
        true
    })
}

/// Do people have packs? Without, those that they have lie empty on their backs no more.
#[no_mangle]
pub extern "C" fn backpacks(yes: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let w = &mut island.world;
        w.has_packs = yes > 0;
        if yes == 0 {
            (0..w.agents.len()).for_each(|i| w.spill_pack(i));
        }
        true
    })
}

/// All connections of one brain, in the order of `TABLES` in web/src/engine.js.
#[no_mangle]
pub extern "C" fn wires(i: usize) -> bool {
    on(|p| {
        let Some(Some(b)) = p.island.as_ref().and_then(|c| c.brains.get(i)) else { return false };
        tell(&mut p.answer, b.genome[..].column())
    })
}

#[no_mangle]
pub extern "C" fn genes_each() -> usize {
    GENES
}

/// Before the memory is kept as it is, for a page that opens on an island that has lived for days. See web/keep.mjs.
#[no_mangle]
pub extern "C" fn tidy() {
    on(|p| p.island.iter_mut().for_each(|island| island.tidy()));
}

/// Has chance go another way from here on, so that a page that opens on the same kept island every time doesn't tell the same
/// days again. Nothing that is there by now changes.
#[no_mangle]
pub extern "C" fn stir(by: f64) {
    on(|p| p.island.iter_mut().for_each(|island| island.world.rng = Rng::from_seed(by as u64)));
}

/// Numbers in all that a school has learned.
#[no_mangle]
pub extern "C" fn state_each() -> usize {
    STATE
}
