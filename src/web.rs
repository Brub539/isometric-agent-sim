//! The door to the browser: one island at a time, for web/src/engine.js, and a school for web/src/school.js. Plain functions over one
//! memory, no glue code. Whatever is large stays here, and the page reads it in place.

use std::cell::RefCell;

use crate::brain::genome::{Mutation, GENES};
use crate::brain::network::odds;
use crate::brain::WHOLE;
use crate::columns::{AsColumn, Column};
use crate::evolution::groups::Watcher;
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
use crate::training::batch::island;
use crate::training::ppo::*;
use crate::training::school::*;

const ALL: u32 = (1 << PARTS.len()) - 1;

#[derive(Default)]
struct Page {
    island: Option<Population>,
    teacher: Option<Teacher>,
    /// The round of all teachers together, and how many people are left on islands that ended.
    all: Round,
    kept: f64,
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

/// A new island. Its people all have one brain, each with some changes of its own, and pass them on;
/// or they are the first island of a batch, and all exactly alike.
///
/// # Safety
/// `brain` must point at GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn begin(
    size: usize,
    people: usize,
    seed: f64,
    brain: *const f32,
    batch: bool,
) {
    let brain = std::slice::from_raw_parts(brain, GENES);
    let mut set = Settings { w: size, h: size, founders: people, parts: ALL };
    let mutation = Mutation { odds: 0.01, size: 0.3 };
    let mut customs = Customs { mind: WHOLE, mutation, ..Customs::default() };
    let mut stock = stock::varied(brain, 48, mutation, seed as u64);
    if batch {
        (set, customs.frozen) = (island(0, ALL), true);
        let brain = brain.to_vec().into_boxed_slice().try_into().unwrap();
        stock = vec![stock::one(&brain)];
    }
    on(|p| {
        p.island = Some(Population::new(set, seed as u64, stock, customs));
        p.watcher = Watcher::default();
    })
}

/// Opens a school: one of several teachers of the same brain, with so many islands. `from` holds
/// nothing for an untrained brain, GENES numbers for a brain, or STATE numbers to go on where a
/// school stopped. `winters`: how far summer and winter lie apart at first, 1 for as far as in the
/// end. `again`: the share of islands that begin some time before everyone died on another one.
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
) {
    let from = std::slice::from_raw_parts(from, n);
    let recipe = Recipe { mild: winters, epochs: EPOCHS, ..RECIPE };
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
        (p.all.decided as usize / RECIPE.look).max(1)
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

/// Runs the island; returns how many are alive.
#[no_mangle]
pub extern "C" fn tick(times: usize) -> usize {
    on(|p| {
        let Some(island) = &mut p.island else { return 0 };
        for _ in 0..times {
            island.tick();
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
/// are, the group of each or -1, then for each block of BLOCK tiles the group that holds it, -1 for
/// nobody or -2 for several, and then for each block how fresh its signs are. Ask now and then, not
/// every tick.
#[no_mangle]
pub extern "C" fn territory() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let seen = p.watcher.look(&island.world);
        p.numbers = vec![seen.people.len() as f32];
        p.numbers.extend(seen.people.iter().chain(&seen.blocks).map(|&g| g as f32));
        p.numbers.extend(seen.fresh);
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Where each forager is going, as a tile, or -1: one number for each row.
#[no_mangle]
pub extern "C" fn goals() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers =
            island.brains.iter().map(|b| b.as_ref().map_or(-1.0, |b| b.goal as f32)).collect();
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
        let out = &mut p.numbers;
        out.clear();
        out.push(b.choice.act as f32);
        out.extend(&chances[..PLAIN]);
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
