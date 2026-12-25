//! The door to the browser: one island at a time, for web/src/engine.js, and a school for web/src/school.js. Plain functions over one
//! memory, no glue code. Whatever is large stays here, and the page reads it in place.

use std::cell::RefCell;

use crate::brain::genome::{Mutation, GENES};
use crate::brain::network::odds;
use crate::brain::WHOLE;
use crate::columns::{AsColumn, Column};
use crate::evolution::groups::{self, Watcher};
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
use crate::training::batch::island;
use crate::training::ppo::*;

const ALL: u32 = (1 << PARTS.len()) - 1;

#[derive(Default)]
struct Page {
    island: Option<Population>,
    trainer: Option<Trainer>,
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

/// Opens a school of so many islands. `from` holds nothing for an untrained brain, GENES numbers for
/// a brain, or STATE numbers to go on where a school stopped.
///
/// # Safety
/// `from` must point at `n` numbers.
#[no_mangle]
pub unsafe extern "C" fn open_school(seed: f64, islands: usize, from: *const f32, n: usize) {
    let from = std::slice::from_raw_parts(from, n);
    let kept = 6_000 * islands; // a phone has little room
    let recipe = Recipe { islands, kept, ..RECIPE };
    let mut trainer = Trainer::untrained(seed as u64, recipe, ALL, WHOLE);
    match n {
        GENES => trainer.go_on_from(from),
        STATE => trainer.resume(from),
        _ => {}
    }
    on(|p| p.trainer = Some(trainer))
}

/// Lands the people of the next batch. Returns the seed of its first island.
#[no_mangle]
pub extern "C" fn begin_batch() -> f64 {
    on(|p| p.trainer.as_mut().map_or(0.0, |t| t.begin_batch() as f64))
}

/// Lets the batch live on for so many ticks. Says whether it is over.
#[no_mangle]
pub extern "C" fn live(ticks: usize) -> bool {
    on(|p| p.trainer.as_mut().is_none_or(|t| t.live(ticks)))
}

/// Learns from the batch. Answers with the ticks lived in it, the lives that ended, how long its
/// islands lasted and how many people were left on each.
#[no_mangle]
pub extern "C" fn learn() -> bool {
    on(|p| {
        let Some(trainer) = &mut p.trainer else { return false };
        let b = trainer.learn();
        p.numbers = [b.lived, b.deaths, b.lasted, b.left].map(|v| v as f32).to_vec();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// All that the school has learned. It begins with the brain.
#[no_mangle]
pub extern "C" fn learned() -> bool {
    on(|p| {
        let Some(trainer) = &p.trainer else { return false };
        p.numbers = trainer.state();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Several schools teach one brain: each goes on from the mean of what all have learned.
///
/// # Safety
/// `state` must point at STATE numbers.
#[no_mangle]
pub unsafe extern "C" fn agree(state: *const f32) {
    let state = std::slice::from_raw_parts(state, STATE);
    on(|p| {
        if let Some(trainer) = &mut p.trainer {
            trainer.resume(state)
        }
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

/// Who belongs together, as a watcher sees it: for each row the row of one of its group, or -1.
#[no_mangle]
pub extern "C" fn groups() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        p.numbers = groups::groups(&island.world).iter().map(|&g| g as f32).collect();
        tell(&mut p.answer, p.numbers[..].column())
    })
}

/// Four numbers for each block of the land: the group whose tracks it shows, -1 for nobody's and -2
/// where several share it; then the tile of the mark that stands there, or -1, how plain it
/// is, and the row of whoever made it.
/// Call `groups` first: it takes the answer of that.
#[no_mangle]
pub extern "C" fn land() -> bool {
    on(|p| {
        let Some(island) = &p.island else { return false };
        let w = &island.world;
        let of: Vec<i32> = p.numbers.iter().map(|&g| g as i32).collect();
        let held = groups::land(w, &of);
        p.numbers.clear();
        for holder in held {
            p.numbers.extend([holder as f32, -1.0, 0.0, -1.0]);
        }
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
