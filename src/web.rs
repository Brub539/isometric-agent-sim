//! The door to the browser: one island at a time, for web/src/engine.js, and a school for web/src/school.js. Plain functions over one
//! memory, no glue code. Whatever is large stays here, and the page reads it in place.

use std::cell::RefCell;

use crate::brain::genome::{Mutation, GENES};
use crate::brain::network::odds;
use crate::brain::WHOLE;
use crate::columns::{AsColumn, Column};
use crate::evolution::population::{Customs, Population};
use crate::evolution::stock;
use crate::settings::*;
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

/// A new island whose founders all have one brain, each with some changes of its own.
///
/// # Safety
/// `brain` must point at GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn begin(size: usize, founders: usize, seed: f64, brain: *const f32) {
    let brain = std::slice::from_raw_parts(brain, GENES);
    let set = Settings { w: size, h: size, shape: 0, founders, parts: ALL };
    let mutation = Mutation { odds: 0.01, size: 0.3 };
    let customs = Customs { mind: WHOLE, mutation, ..Customs::default() };
    let stock = stock::varied(brain, 48, mutation, seed as u64);
    on(|p| p.island = Some(Population::new(set, seed as u64, stock, customs)))
}

/// Gives everyone on the island this brain, and keeps at least so many alive with newcomers. With
/// none to keep, the people are on their own again.
///
/// # Safety
/// `brain` must point at GENES numbers.
#[no_mangle]
pub unsafe extern "C" fn share(brain: *const f32, least: usize) {
    let brain = std::slice::from_raw_parts(brain, GENES).to_vec().into_boxed_slice();
    on(|p| {
        let Some(island) = &mut p.island else { return };
        island.customs = Customs { least, frozen: least > 0, ..island.customs };
        island.share(&brain.try_into().unwrap());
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
    let recipe = Recipe { islands, ..RECIPE };
    let mut trainer = Trainer::untrained(seed as u64, recipe, ALL, WHOLE);
    match n {
        GENES => trainer.go_on_from(from),
        STATE => trainer.resume(from),
        _ => {}
    }
    on(|p| p.trainer = Some(trainer))
}

/// One update. Answers with the steps it took, the mean life, the number on an island and the share
/// of what comes that the critic foresaw.
#[no_mangle]
pub extern "C" fn train() -> bool {
    on(|p| {
        let Some(trainer) = &mut p.trainer else { return false };
        let before = trainer.steps;
        let did = trainer.update();
        let steps = (trainer.steps - before) as f32;
        p.numbers = vec![steps, did.life as f32, did.people as f32, did.foresight as f32];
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

/// One tick of one brain, layer by layer, in the order of `THOUGHT` in web/src/engine.js.
#[no_mangle]
pub extern "C" fn thought(i: usize) -> bool {
    on(|p| {
        let Some(Some(b)) = p.island.as_ref().and_then(|c| c.brains.get(i)) else { return false };
        let logits = std::array::from_fn(|a| b.thought.logits[a] + b.choice.learned[a]);
        let chances =
            if b.choice.chance > 0.0 { odds(&logits, &b.choice.can) } else { [0.0; N_ACTIONS] };
        let out = &mut p.numbers;
        out.clear();
        out.push(b.choice.act as f32);
        out.extend(chances);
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
