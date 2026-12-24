//! The door to the browser: one colony at a time, for web/engine.js. Plain functions over one memory, no
//! glue code. Whatever is large stays here, and the page reads it in place.

use std::cell::RefCell;

use crate::columns::{AsColumn, Column};
use crate::learning::colony::{Colony, Customs, Inherit};
use crate::learning::genome::{Genome, GENES};
use crate::learning::mind::{Mind, OPINIONS};
use crate::learning::nursery::judge;
use crate::recording::{temper_row, Rhythm};
use crate::settings::*;

#[derive(Default)]
struct Page {
    colony: Option<Colony>,
    /// Where the last answer lies: address, length, bytes per number, and whether signed (1) or a fraction (2).
    answer: [usize; 4],
    numbers: Vec<f32>,
    file: Vec<u8>,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
}

fn on<R>(f: impl FnOnce(&mut Page) -> R) -> R {
    PAGE.with_borrow_mut(f)
}

fn tell(answer: &mut [usize; 4], column: Column) -> bool {
    let (kind, at, n, size) = column.raw();
    *answer = [at as usize, n, size, match kind.as_bytes()[0] { b'i' => 1, b'f' => 2, _ => 0 }];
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

/// A new island. `n`: width, height, shape, slots, food, regrow, animals, parts, selection, crossover, mutation,
/// seed, founders, brain parts, inherit, mutation rate and size of brains. `stock`: genomes of the founders.
///
/// # Safety
/// `n` must point at 17 numbers and `stock` at `genomes` times GENES of them.
#[no_mangle]
pub unsafe extern "C" fn begin(n: *const f64, stock: *const f32, genomes: usize) {
    let n = std::slice::from_raw_parts(n, 17);
    let stock: Vec<Genome> = if genomes == 0 { vec![] } else { std::slice::from_raw_parts(stock, genomes * GENES).chunks(GENES).map(|g| Genome(g.to_vec())).collect() };
    let set = Settings {
        w: n[0] as usize, h: n[1] as usize, shape: n[2] as u8, slots: n[3] as usize, food: n[4] as usize, regrow: n[5], animals: n[6] as usize,
        parts: n[7] as u32, selection: n[8] as u8, crossover: n[9] as u8, mutation: n[10] as u8,
    };
    let customs = Customs { parts: n[13] as u32, inherit: if n[14] > 0.0 { Inherit::Parents } else { Inherit::Stock }, mutation_rate: n[15], mutation_size: n[16] as f32 };
    on(|p| p.colony = Some(Colony::new(set, n[11] as u64, n[12] as usize, &stock, customs)))
}

#[no_mangle]
pub extern "C" fn tick(times: usize) -> usize {
    on(|p| {
        let Some(c) = &mut p.colony else { return 0 };
        for _ in 0..times {
            c.tick(false);
        }
        c.alive()
    })
}

/// One list of the world by name; false if there is none.
///
/// # Safety
/// `name` must point at `n` bytes.
#[no_mangle]
pub unsafe extern "C" fn column(name: *const u8, n: usize) -> bool {
    let name = std::str::from_utf8(std::slice::from_raw_parts(name, n)).unwrap_or("");
    on(|p| p.colony.as_ref().and_then(|c| c.world.column(name)).is_some_and(|c| tell(&mut p.answer, c)))
}

/// Six numbers for every slot: value, error, surprise, reward, hidden units, whom it copies.
#[no_mangle]
pub extern "C" fn minds() {
    on(|p| {
        let Some(c) = &p.colony else { return };
        p.numbers.clear();
        for f in &c.foragers {
            let row = f.as_ref().map_or([0.0; 6], |f| {
                let m = &f.mind;
                [m.value, m.error, m.surprise, m.reward, m.units as f32, m.teacher as f32]
            });
            p.numbers.extend(row);
        }
        tell(&mut p.answer, p.numbers[..].column());
    })
}

/// Two numbers for every slot: what it knows of plants and of animals. See `judge`.
#[no_mangle]
pub extern "C" fn known() {
    on(|p| {
        let Some(c) = &p.colony else { return };
        p.numbers.clear();
        for f in &c.foragers {
            p.numbers.extend(f.as_ref().map_or([0.0; 2], |f| judge(&c.world, &f.mind.opinions(&c.world)).map(|v| v as f32)));
        }
        tell(&mut p.answer, p.numbers[..].column());
    })
}

/// Everything in one head. The order is that of `INSIDE` in web/engine.js.
#[no_mangle]
pub extern "C" fn inspect(i: usize) -> bool {
    on(|p| {
        let Some(c) = &p.colony else { return false };
        let Some(Some(f)) = c.foragers.get(i) else { return false };
        let (m, out) = (&f.mind, &mut p.numbers);
        let birth = Mind::grow(&f.genome, c.customs.parts);
        let opinions = [birth.opinions(&c.world), m.opinions(&c.world)];
        out.clear();
        m.describe(out);
        out.extend(temper_row(&m.temper));
        out.extend(opinions.as_flattened());
        for o in &opinions {
            out.extend(judge(&c.world, o).map(|v| v as f32));
        }
        out.extend([m.lessons as f32, m.change_since(&f.genome, c.customs.parts)]);
        out.extend(birth.weights());
        out.extend(m.weights());
        tell(&mut p.answer, out[..].column())
    })
}

/// One tick of one head, layer by layer, in the order of `THOUGHT` in web/engine.js.
#[no_mangle]
pub extern "C" fn thought(i: usize) -> bool {
    on(|p| {
        let Some(Some(f)) = p.colony.as_ref().and_then(|c| c.foragers.get(i)) else { return false };
        let (t, out) = (f.mind.thought(), &mut p.numbers);
        out.clear();
        for part in [&t.said[..], &t.probs, &t.places, &t.me, &t.hidden, &t.judged, &t.memory_in, &t.memory] {
            out.extend(part);
        }
        tell(&mut p.answer, out[..].column())
    })
}

/// All connections of one head, as they are or as they were at birth, then how much each unit of memory keeps, then
/// the answers of `Mind::rethink` with memory and without.
#[no_mangle]
pub extern "C" fn wires(i: usize, at_birth: bool) -> bool {
    on(|p| {
        let Some(c) = &p.colony else { return false };
        let Some(Some(f)) = c.foragers.get(i) else { return false };
        let out = &mut p.numbers;
        out.clear();
        if at_birth {
            out.extend(Mind::grow(&f.genome, c.customs.parts).weights());
        } else {
            out.extend(f.mind.weights());
        }
        out.extend(f.mind.temper.keep);
        out.extend(f.mind.rethink(true));
        out.extend(f.mind.rethink(false));
        tell(&mut p.answer, out[..].column())
    })
}

#[no_mangle]
pub extern "C" fn opinions_each() -> usize {
    OPINIONS
}

#[no_mangle]
pub extern "C" fn genes_each() -> usize {
    GENES
}

#[no_mangle]
pub extern "C" fn record(seed: f64, moments: i32, beliefs: i32, days: i32) {
    on(|p| {
        if let Some(c) = &mut p.colony {
            c.record(seed as u64, Rhythm { moments, beliefs, days, follow: -1, from: 0, until: 0, brains: 0 });
        }
    })
}

/// The record so far, as the bytes of a file.
#[no_mangle]
pub extern "C" fn recorded() -> bool {
    on(|p| {
        let Some(file) = p.colony.as_ref().and_then(|c| c.recorded()) else { return false };
        p.file = file;
        tell(&mut p.answer, p.file[..].column())
    })
}
