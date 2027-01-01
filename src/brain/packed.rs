//! What a brain is told, without the zeros. Most of what could be there isn't, so this is a tenth
//! of the size, and the network never has to look at what is missing.

use crate::agent::senses::Senses;
use crate::brain::math::pick;
use crate::constants::*;

#[derive(Clone, Default)]
pub struct Packed {
    /// Which sense, and how strong: first the body, then each place, then each tile near by.
    facts: Vec<(u16, f32)>,
    /// Where each of these ends in `facts`.
    ends: Vec<u16>,
    /// A bit for each place that is on offer.
    offered: u32,
    /// The goal that one is at, for the last place.
    pub at: u8,
    /// The goal of each piece of work that is offered.
    hired: [u8; OFFERS],
    works: u8,
}

impl Packed {
    pub fn new(s: &Senses) -> Self {
        let mut p = Packed::default();
        p.pack(s);
        p
    }

    /// Packs other senses, in the room there is already.
    pub fn pack(&mut self, s: &Senses) {
        self.facts.clear();
        self.ends.clear();
        self.offered = 1;
        self.at = s.at;
        self.add(&s.me);
        for q in 0..PLACES {
            // Nobody can choose a place that is not on offer, so nothing is thought about it.
            if q > 0 && s.goals[q] < 0 {
                self.ends.push(self.facts.len() as u16);
                continue;
            }
            self.offered |= 1 << q;
            self.add(&s.places[q]);
        }
        s.near.iter().for_each(|near| self.add(&near.place));
        self.works = s.work.len() as u8;
        for (k, offer) in s.work.iter().enumerate() {
            self.hired[k] = offer.goal;
            self.add(&offer.place);
        }
    }

    fn add(&mut self, all: &[f32]) {
        pick(all, 0, &mut self.facts);
        self.ends.push(self.facts.len() as u16);
    }

    fn part(&self, k: usize) -> &[(u16, f32)] {
        let begin = if k == 0 { 0 } else { self.ends[k - 1] as usize };
        &self.facts[begin..self.ends[k] as usize]
    }

    #[inline(always)]
    pub fn me(&self) -> &[(u16, f32)] {
        self.part(0)
    }

    #[inline(always)]
    pub fn place(&self, q: usize) -> &[(u16, f32)] {
        self.part(1 + q)
    }

    #[inline(always)]
    pub fn offers(&self, q: usize) -> bool {
        self.offered >> q & 1 == 1
    }

    /// How many places are on offer, the one underfoot among them.
    pub fn places(&self) -> usize {
        self.offered.count_ones() as usize
    }

    /// How many tiles near by there are.
    #[inline(always)]
    pub fn tiles(&self) -> usize {
        self.ends.len() - 1 - PLACES - self.works as usize
    }

    /// The goals of the work that is offered. It is looked at after the tiles near by.
    #[inline(always)]
    pub fn hired(&self) -> &[u8] {
        &self.hired[..self.works as usize]
    }

    /// Tiles near by and offers of work.
    #[inline(always)]
    pub fn more(&self) -> usize {
        self.ends.len() - 1 - PLACES
    }

    #[inline(always)]
    pub fn near(&self, k: usize) -> &[(u16, f32)] {
        self.part(1 + PLACES + k)
    }
}
