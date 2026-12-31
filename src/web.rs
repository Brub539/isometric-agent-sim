//! The door to the browser: one island at a time, for web/src/engine.js, and a school, for
//! web/src/school.js. Plain functions over one
//! memory, no glue code. Whatever is large stays here, and the page reads it in place.

use std::cell::RefCell;

use crate::brain::genome::{of, Mutation, GENES};
use crate::brain::network::odds;
use crate::brain::WHOLE;
use crate::columns::{AsColumn, Column};
use crate::constants::{BUILDINGS, SIZES as TAKES};
use crate::evolution::groups::Watcher;
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
use crate::simulation::World;
use crate::training::island::{ROOM_FOR_ONE, SIZES};
use crate::training::ppo::*;
use crate::training::school::*;
use crate::world::board::BOARD;

const ALL: u32 = EVERY_PART;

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
    watcher: Watcher,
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

/// A new island. Its people all have one brain, each with some changes of its own, and pass them on.
///
/// # Safety
/// `brain` must point at GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn begin(size: usize, people: usize, seed: f64, brain: *const f32) {
    let brain = std::slice::from_raw_parts(brain, GENES);
    let set = Settings { w: size, h: size, founders: people, parts: ALL };
    let mutation = Mutation { odds: 0.01, size: 0.3 };
    let customs = Customs { mind: WHOLE, mutation, ..Customs::default() };
    let stock = stock::varied(brain, 48, mutation, seed as u64);
    on(|p| {
        p.island = Some(Population::new(set, seed as u64, stock, customs));
        p.tale = None;
        p.watcher = Watcher::default();
    })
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
        p.island = Some(tale.begin(WHOLE));
        (p.tale, p.watcher) = (Some(tale), Watcher::default());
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

/// Switches all limits off or on again, and the spot that everybody has with them.
#[no_mangle]
pub extern "C" fn limiting(is_on: bool) -> bool {
    on(|p| p.island.as_mut().map(|i| i.world.has_limits = is_on).is_some())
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
        let seen = p.watcher.look(&island.world);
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

/// Where each forager is going, as a tile, or -1: one number for each row.
#[no_mangle]
pub extern "C" fn goals() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers = island.world.agents.goal_to.iter().map(|&t| t as f32).collect();
        tell(&mut p.answer, p.numbers[..].column())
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

/// Tells the person in this row to go for a goal, by its number, at the nearest place that is right for it.
/// Answers 1 if they set out, and 0 if there is no such place, or nobody.
#[no_mangle]
pub extern "C" fn order(i: usize, goal: usize) -> bool {
    on(|p| {
        let Some(island) = &mut p.island else { return false };
        let a = &island.world.agents;
        let there = i < a.len() && a.energy[i] > 0.0 && a.age[i] >= ADULT / 2 && goal < GOALS;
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

/// Numbers in all that a school has learned.
#[no_mangle]
pub extern "C" fn state_each() -> usize {
    STATE
}
