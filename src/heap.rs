//! Room in memory for the browser, where each engine has one thread. Whatever is small and given back
//! is kept on a list for its size and handed out again at once. Living asks for so many small things
//! that the usual way of finding room took a quarter of its time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;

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
        let new = Layout::from_size_align_unchecked(size, layout.align());
        match (small(&layout), small(&new)) {
            (false, false) => return System.realloc(at, layout, size),
            (true, true) if list(layout.size()).0 == list(size).0 => return at,
            _ => {}
        }
        let to = self.alloc(new);
        if !to.is_null() {
            std::ptr::copy_nonoverlapping(at, to, layout.size().min(size));
            self.dealloc(at, layout);
        }
        to
    }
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
        let heap = Heap::new();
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
