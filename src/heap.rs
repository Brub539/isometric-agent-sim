//! Room in memory. Whatever is small and given back is kept on a list for its size and handed out again
//! at once. Living asks for so many small things that the usual way of finding room took a quarter of
//! its time in the browser, where each engine has one thread (`Heap`), and made the cores wait for each
//! other where they share one memory (`Heaps`).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, Ordering};

/// The largest size that has a list, and how much is asked for at a time.
const LARGEST: usize = 1 << 15;
const CHUNK: usize = 1 << 17;
const ALIGN: usize = 16;
/// Sizes up to 128 go in steps of 16, and from there in four steps for each doubling.
const LISTS: usize = 8 + 4 * 8;

struct Lists {
    free: [*mut u8; LISTS],
    chunk: *mut u8,
    left: usize,
}

pub struct Heap(UnsafeCell<Lists>);

// There is only one thread.
unsafe impl Sync for Heap {}

/// The list for a size, and the size that everything on it has.
#[inline(always)]
fn list(size: usize) -> (usize, usize) {
    if size <= 128 {
        let k = size.saturating_sub(1) / 16;
        return (k, (k + 1) * 16);
    }
    let top = usize::BITS as usize - 1 - (size - 1).leading_zeros() as usize;
    let quarter = 1 << (top - 2);
    let k = (size - 1 - (1 << top)) / quarter;
    (8 + 4 * (top - 7) + k, (1 << top) + (k + 1) * quarter)
}

impl Heap {
    pub const fn new() -> Self {
        Heap(UnsafeCell::new(Lists {
            free: [std::ptr::null_mut(); LISTS],
            chunk: std::ptr::null_mut(),
            left: 0,
        }))
    }
}

fn small(layout: &Layout) -> bool {
    layout.size() <= LARGEST && layout.align() <= ALIGN
}

unsafe impl GlobalAlloc for Heap {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !small(&layout) {
            return System.alloc(layout);
        }
        let lists = &mut *self.0.get();
        let (k, size) = list(layout.size());
        let first = lists.free[k];
        if !first.is_null() {
            lists.free[k] = *(first as *mut *mut u8);
            return first;
        }
        if lists.left < size {
            let chunk = System.alloc(Layout::from_size_align_unchecked(CHUNK, ALIGN));
            if chunk.is_null() {
                return chunk;
            }
            (lists.chunk, lists.left) = (chunk, CHUNK);
        }
        let at = lists.chunk;
        (lists.chunk, lists.left) = (at.add(size), lists.left - size);
        at
    }

    #[inline]
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        if !small(&layout) {
            return System.dealloc(at, layout);
        }
        let lists = &mut *self.0.get();
        let (k, _) = list(layout.size());
        *(at as *mut *mut u8) = lists.free[k];
        lists.free[k] = at;
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        grow(self, at, layout, size)
    }
}

/// The same where many threads share the memory: each has lists of its own, so nobody waits for anybody.
/// Of each size a thread keeps up to two handfuls. What it is given back beyond that goes to a depot,
/// a whole handful at a time, and there whoever has run out takes one: what one thread makes and
/// another throws away never piles up.
pub struct Heaps;

/// Bytes in a handful, and the fewest and the most pieces in one.
const HANDFUL: usize = 1 << 16;

fn handful(size: usize) -> u32 {
    (HANDFUL / size).clamp(2, 256) as u32
}

struct Own {
    free: [*mut u8; LISTS],
    count: [u32; LISTS],
    /// A whole handful, or nothing.
    spare: [*mut u8; LISTS],
    chunk: *mut u8,
    left: usize,
}

thread_local! {
    static OWN: UnsafeCell<Own> = const {
        UnsafeCell::new(Own {
            free: [std::ptr::null_mut(); LISTS],
            count: [0; LISTS],
            spare: [std::ptr::null_mut(); LISTS],
            chunk: std::ptr::null_mut(),
            left: 0,
        })
    };
}

/// Handfuls of one size, linked by the second word of their first piece.
#[repr(align(64))]
struct Depot {
    busy: AtomicBool,
    top: UnsafeCell<*mut u8>,
}

// Whoever looks at `top` holds `busy`.
unsafe impl Sync for Depot {}

static DEPOTS: [Depot; LISTS] = [const {
    Depot { busy: AtomicBool::new(false), top: UnsafeCell::new(std::ptr::null_mut()) }
}; LISTS];

impl Depot {
    #[inline]
    fn alone<T>(&self, f: impl FnOnce(&mut *mut u8) -> T) -> T {
        while self.busy.swap(true, Ordering::Acquire) {
            std::hint::spin_loop();
        }
        let out = f(unsafe { &mut *self.top.get() });
        self.busy.store(false, Ordering::Release);
        out
    }

    unsafe fn put(&self, first: *mut u8) {
        self.alone(|top| {
            *(first as *mut *mut u8).add(1) = *top;
            *top = first;
        });
    }

    unsafe fn take(&self) -> *mut u8 {
        self.alone(|top| {
            let first = *top;
            if !first.is_null() {
                *top = *(first as *mut *mut u8).add(1);
            }
            first
        })
    }
}

impl Own {
    /// A piece of a size of which there is none on the list.
    #[cold]
    unsafe fn more(&mut self, k: usize, size: usize) -> *mut u8 {
        let mut first = std::mem::replace(&mut self.spare[k], std::ptr::null_mut());
        if first.is_null() {
            first = DEPOTS[k].take();
        }
        if !first.is_null() {
            self.free[k] = *(first as *mut *mut u8);
            self.count[k] = handful(size) - 1;
            return first;
        }
        if self.left < size {
            let chunk = System.alloc(Layout::from_size_align_unchecked(CHUNK, ALIGN));
            if chunk.is_null() {
                return chunk;
            }
            (self.chunk, self.left) = (chunk, CHUNK);
        }
        let at = self.chunk;
        (self.chunk, self.left) = (at.add(size), self.left - size);
        at
    }

    /// The list is a whole handful: it becomes the spare one, and that goes to the depot.
    #[cold]
    unsafe fn put_by(&mut self, k: usize) {
        let spare = std::mem::replace(&mut self.spare[k], self.free[k]);
        (self.free[k], self.count[k]) = (std::ptr::null_mut(), 0);
        if !spare.is_null() {
            DEPOTS[k].put(spare);
        }
    }
}

unsafe impl GlobalAlloc for Heaps {
    #[inline]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !small(&layout) {
            return System.alloc(layout);
        }
        let (k, size) = list(layout.size());
        OWN.with(|own| {
            let own = &mut *own.get();
            let first = own.free[k];
            if first.is_null() {
                return own.more(k, size);
            }
            own.free[k] = *(first as *mut *mut u8);
            own.count[k] -= 1;
            first
        })
    }

    #[inline]
    unsafe fn dealloc(&self, at: *mut u8, layout: Layout) {
        if !small(&layout) {
            return System.dealloc(at, layout);
        }
        let (k, size) = list(layout.size());
        OWN.with(|own| {
            let own = &mut *own.get();
            *(at as *mut *mut u8) = own.free[k];
            own.free[k] = at;
            own.count[k] += 1;
            if own.count[k] == handful(size) {
                own.put_by(k);
            }
        })
    }

    unsafe fn realloc(&self, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        grow(self, at, layout, size)
    }
}

/// Another size for what lies at `at`, there if it fits.
unsafe fn grow(heap: &impl GlobalAlloc, at: *mut u8, layout: Layout, size: usize) -> *mut u8 {
    let new = Layout::from_size_align_unchecked(size, layout.align());
    match (small(&layout), small(&new)) {
        (false, false) => return System.realloc(at, layout, size),
        (true, true) if list(layout.size()).0 == list(size).0 => return at,
        _ => {}
    }
    let to = heap.alloc(new);
    if !to.is_null() {
        std::ptr::copy_nonoverlapping(at, to, layout.size().min(size));
        heap.dealloc(at, layout);
    }
    to
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_size_fits_on_its_list() {
        let mut before = (0, 0);
        for size in 1..=LARGEST {
            let (k, room) = list(size);
            assert!(room >= size && room % 16 == 0 && k < LISTS, "{size}: {k} {room}");
            assert!(room == before.1 || k > before.0 || size == 1, "{size}");
            before = (k, room);
        }
    }

    #[test]
    fn what_was_given_back_is_used_again_and_nothing_overlaps() {
        use_and_give_back(&Heap::new());
    }

    /// Several threads at once, and each gives back what the one before it asked for.
    #[test]
    fn nor_does_it_where_threads_pass_things_on() {
        std::thread::scope(|all| (0..4).for_each(|_| drop(all.spawn(|| use_and_give_back(&Heaps)))));
        let layout = |k: usize| Layout::from_size_align(1 + k * 37 % 3_000, 8).unwrap();
        let mut held: Vec<usize> = vec![];
        for round in 0..20u8 {
            held = std::thread::scope(|all| {
                all.spawn(|| {
                    for (k, &at) in held.iter().enumerate() {
                        let at = at as *mut u8;
                        let bytes = unsafe { std::slice::from_raw_parts(at, layout(k).size()) };
                        assert!(bytes.iter().all(|&b| b == round - 1));
                        unsafe { Heaps.dealloc(at, layout(k)) };
                    }
                    let take = |k| unsafe {
                        let at = Heaps.alloc(layout(k));
                        at.write_bytes(round, layout(k).size());
                        at as usize
                    };
                    (0..5_000).map(take).collect()
                })
                .join()
                .unwrap()
            });
        }
    }

    fn use_and_give_back(heap: &impl GlobalAlloc) {
        let mut held: Vec<(*mut u8, Layout, u8)> = vec![];
        let mut dice = crate::rng::Rng::from_seed(3);
        for round in 0..20_000 {
            if held.len() > 300 || (!held.is_empty() && dice.unit() < 0.4) {
                let (at, layout, mark) = held.swap_remove(dice.below(held.len()));
                let bytes = unsafe { std::slice::from_raw_parts(at, layout.size()) };
                assert!(bytes.iter().all(|&b| b == mark));
                if dice.unit() < 0.5 {
                    unsafe { heap.dealloc(at, layout) };
                    continue;
                }
                let size = 1 + dice.below(40_000);
                let at = unsafe { heap.realloc(at, layout, size) };
                let kept = unsafe { std::slice::from_raw_parts(at, size.min(layout.size())) };
                assert!(kept.iter().all(|&b| b == mark));
                unsafe { at.write_bytes(mark, size) };
                held.push((at, Layout::from_size_align(size, 8).unwrap(), mark));
            } else {
                let layout = Layout::from_size_align(1 + dice.below(5_000), 8).unwrap();
                let at = unsafe { heap.alloc(layout) };
                assert!(at as usize % 16 == 0);
                unsafe { at.write_bytes(round as u8, layout.size()) };
                held.push((at, layout, round as u8));
            }
        }
    }
}
