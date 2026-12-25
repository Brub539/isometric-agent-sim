//! How people walk and what they do for nothing.

use std::collections::VecDeque;
use std::path::Path;

use isosim_engine::brain::WHOLE;
use isosim_engine::evolution::population::{Customs, Population};
use isosim_engine::evolution::stock;
use isosim_engine::settings::*;
use isosim_engine::world::paths::effort;
use rayon::prelude::*;

use super::{Done, ALL};

const ISLANDS: u64 = 24;
/// Ticks before an arrival that count as the way there.
const TRIP: usize = 32;
/// Trips shorter than this many tiles of grass say little.
const SHORT: f64 = 2.0;

/// Sums over everyone, in the order of NAMES: how often it happened, and out of how many.
type Sums = [(f64, f64); NAMES.len()];
const NAMES: [&str; 8] = [
    "time spent walking",
    "steps that undo the last one",
    "steps into a wall",
    "acts that change nothing",
    "drinks when not thirsty",
    "way walked to water, next to the cheapest",
    "way walked home, next to the cheapest",
    "way walked to food, next to the cheapest",
];

#[derive(Clone, Default)]
struct Track {
    uid: i32,
    act: u8,
    tiles: VecDeque<usize>,
    /// Ticks since it last drank, was home and ate.
    since: [usize; 3],
}

/// What the way through these tiles cost, and what the cheapest one costs.
fn trip(p: &Population, tiles: &VecDeque<usize>) -> Option<(f64, f64)> {
    let land = &p.world.map;
    let hops = tiles.iter().zip(tiles.iter().skip(1)).filter(|(a, b)| a != b);
    let walked = hops.map(|(&a, &b)| {
        let ((ax, ay), (bx, by)) = (land.grid.place(a), land.grid.place(b));
        effort(land, a, b, ax != bx && ay != by)
    });
    let cheapest = p.world.paths.way(land, tiles[0], *tiles.back()?)?.0;
    (tiles.len() == TRIP && cheapest >= SHORT).then_some((walked.sum(), cheapest))
}

fn watch(p: &mut Population, tracks: &mut Vec<Track>, sums: &mut Sums) {
    let water: Vec<f64> = p.world.agents.water.clone();
    p.tick();
    let a = &p.world.agents;
    tracks.resize_with(a.len(), Track::default);
    let mut see = |k: usize, met: bool| {
        sums[k].0 += met as u8 as f64;
        sums[k].1 += 1.0;
    };
    let mut trips = vec![];
    for (i, track) in tracks.iter_mut().enumerate() {
        if track.uid != a.uid[i] {
            *track = Track { uid: a.uid[i], ..Track::default() };
        }
        if a.energy[i] <= 0.0 || a.carried[i] || a.born[i] != 0 {
            continue;
        }
        let (act, before) = (a.last_action[i], track.act);
        let (walks, walked) = ((1..9).contains(&act), (1..9).contains(&before));
        see(0, walks);
        if walks {
            see(2, a.blocked[i]);
            if walked {
                see(1, matches!((act + 8 - before) % 8, 3..=5));
            }
        }
        if act >= EAT {
            see(3, !a.worked[i]);
        }
        if act == DRINK_UP {
            see(4, water.get(i).is_some_and(|&w| w > 0.95 * WATER_FULL));
        }
        track.act = act;
        track.tiles.push_back(p.world.tile(i));
        if track.tiles.len() > TRIP {
            track.tiles.pop_front();
        }
        let home = a.home[i] == p.world.tile(i) as i32;
        for (k, there) in
            [act == DRINK_UP && a.worked[i], home, a.ate[i] >= 0].into_iter().enumerate()
        {
            track.since[k] += 1;
            if there {
                if track.since[k] >= TRIP {
                    trips.extend(trip(p, &track.tiles).map(|t| (5 + k, t)));
                }
                track.since[k] = 0;
            }
        }
    }
    for (k, (walked, cheapest)) in trips {
        sums[k].0 += walked;
        sums[k].1 += cheapest;
    }
}

pub fn run(paths: &[String]) -> Done {
    for path in paths {
        let brains = stock::load(Path::new(path))?;
        let set = Settings { w: 48, h: 48, shape: 0, founders: 30, parts: ALL };
        let customs = Customs { mind: WHOLE, least: 20, frozen: true, ..Customs::default() };
        let live = |k: u64| {
            let mut p = Population::new(set, 60_000 + k, brains.clone(), customs);
            let (mut tracks, mut sums) = (vec![], Sums::default());
            for _ in 0..2 * YEAR {
                watch(&mut p, &mut tracks, &mut sums);
            }
            sums
        };
        let all: Vec<Sums> = (0..ISLANDS).into_par_iter().map(live).collect();
        println!("{path}");
        for (k, name) in NAMES.iter().enumerate() {
            let (met, asked) = all.iter().fold((0.0, 0.0), |s, a| (s.0 + a[k].0, s.1 + a[k].1));
            let v = met / f64::max(asked, 1.0);
            println!(
                "  {name:42} {}",
                if k < 5 { format!("{:.0}%", 100.0 * v) } else { format!("{v:.2} x") }
            );
        }
    }
    Ok(())
}
