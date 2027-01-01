//! Water finds its way to the sea, cuts valleys and fills lakes.

use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, VecDeque};

use super::terrain::Grid;

/// A tile and its height, ordered by height.
#[derive(PartialEq)]
struct Shore(f64, usize);

impl Eq for Shore {}

impl PartialOrd for Shore {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Shore {
    fn cmp(&self, o: &Self) -> Ordering {
        self.0.total_cmp(&o.0).then(self.1.cmp(&o.1))
    }
}

/// For every tile above the sea: its height once hollows are full, the tile it drains to, and all
/// of them from the shore inwards.
pub struct Drainage {
    pub filled: Vec<f64>,
    pub down: Vec<usize>,
    pub order: Vec<usize>,
}

/// Floods the land from the sea, always over the lowest shore first (Barnes et al. 2014,
/// priority-flood).
pub fn drain(g: Grid, f: &[f64], sea: f64) -> Drainage {
    let mut d = Drainage { filled: f.to_vec(), down: vec![usize::MAX; f.len()], order: vec![] };
    let mut seen: Vec<bool> = f.iter().map(|&v| v <= sea).collect();
    let mut shore: BinaryHeap<_> =
        (0..f.len()).filter(|&t| seen[t]).map(|t| Reverse(Shore(f[t], t))).collect();
    while let Some(Reverse(Shore(z, t))) = shore.pop() {
        g.sides(t, |n| {
            if !seen[n] {
                seen[n] = true;
                d.down[n] = t;
                d.filled[n] = f[n].max(z);
                d.order.push(n);
                shore.push(Reverse(Shore(d.filled[n], n)));
            }
        });
    }
    d
}

/// Rain that passes through each tile on its way down.
pub fn gather(rain: &[f64], d: &Drainage) -> Vec<f64> {
    let mut flow = rain.to_vec();
    for &t in d.order.iter().rev() {
        flow[d.down[t]] += flow[t];
    }
    flow
}

/// Stream power: the more water and the steeper the fall, the deeper the cut.
pub fn erode(g: Grid, f: &[f64], sea: f64, rain: &[f64]) -> Vec<f64> {
    let d = drain(g, f, sea);
    let flow = gather(rain, &d);
    let mut out = f.to_vec();
    for &t in &d.order {
        let fall = d.filled[t] - d.filled[d.down[t]];
        out[t] = f[t] - (0.10 * flow[t].sqrt() * fall).min(0.6 * fall);
    }
    out
}

/// Where rivers run and lakes lie, and the land right beside them; and on how many tiles rivers run.
pub fn waterside(g: Grid, f: &[f64], sea: f64, rain: &[f64]) -> (Vec<bool>, usize) {
    let course = Course { enough: None, lakes: &[], dams: &[], ditches: &[], beds: &[] };
    let water = rivers(g, f, sea, rain, &mut vec![0; f.len()], course);
    let mut beside = water.fresh.clone();
    for t in (0..beside.len()).filter(|&t| water.fresh[t]) {
        g.sides(t, |n| beside[n] = true);
    }
    (beside, water.order.iter().filter(|&&t| water.flow[t] >= water.enough && f[t] > sea).count())
}

/// How much rain makes a river, for rivers to run on so many tiles.
pub fn enough_for(tiles: usize, g: Grid, f: &[f64], sea: f64, rain: &[f64]) -> Option<f64> {
    let d = drain(g, f, sea);
    let mut flow: Vec<f64> = gather(rain, &d).into_iter().zip(f).filter(|p| *p.1 > sea).map(|p| p.0).collect();
    flow.sort_by(|a, b| b.total_cmp(a));
    flow.get(tiles).copied()
}

/// Fills hollows that were not there before the ground was shaped, so that no water gathers where none did.
pub fn fill_new_hollows(g: Grid, before: &[f64], f: &mut [f64], sea: f64) {
    let (was, is) = (drain(g, before, sea), drain(g, f, sea));
    for t in 0..f.len() {
        if was.filled[t] <= before[t] + HOLLOW {
            f[t] = is.filled[t];
        }
    }
}

/// What the course of all waters goes by besides the heights: how much rain makes a river, the hollows that
/// held a lake before anybody came, and the height, in levels, of what stands across tile t, if it is
/// something that holds water back.
pub struct Course<'a> {
    pub enough: Option<f64>,
    pub lakes: &'a [bool],
    pub dams: &'a [(u32, i8)],
    /// Where people have dug.
    pub ditches: &'a [bool],
    /// The tiles of broad beds, each with the one in the middle of the river that fills it.
    pub beds: &'a [(u32, u32)],
}

/// How much rain makes a river on a map of so many tiles.
pub fn enough_for_a_river(tiles: usize) -> f64 {
    9.0 + tiles as f64 / 1500.0
}

#[derive(Clone)]
pub struct Rivers {
    pub enough: f64,
    pub fresh: Vec<bool>,
    /// Rain that passes through each tile, where it goes next, and all tiles from the sea inwards.
    pub flow: Vec<f64>,
    pub down: Vec<usize>,
    pub order: Vec<usize>,
    pub flowx: Vec<f64>,
    pub flowy: Vec<f64>,
    /// The tiles of broad beds, and of ditches that water ran into, with the tile of the river or lake that it
    /// came from.
    pub led: Vec<(u32, u32)>,
}

/// How much deeper than its rim a hollow has to be to hold water.
pub const HOLLOW: f64 = 0.012;

/// Lakes in the hollows, rivers where enough water comes together. Levels are changed so that no
/// river runs uphill. A hollow that people made fills only from water that runs into it or past it, and
/// what is dug lower than the water beside it leads that away, as far as it goes on.
pub fn rivers(
    g: Grid,
    f: &[f64],
    sea: f64,
    rain: &[f64],
    level: &mut [i8],
    course: Course,
) -> Rivers {
    let d = drain(g, f, sea);
    let flow = gather(rain, &d);
    let n = f.len();
    let (mut fresh, mut flowx, mut flowy) = (vec![false; n], vec![0.0; n], vec![0.0; n]);
    let most = d.order.iter().filter(|&&t| f[t] > sea).fold(0.0, |m: f64, &t| m.max(flow[t]));
    let enough = course.enough.unwrap_or(enough_for_a_river(n).min(0.6 * most));
    let mut dam = vec![None; n];
    course.dams.iter().for_each(|&(t, high)| dam[t as usize] = Some(high));
    for &t in &d.order {
        let down = d.down[t];
        let ditch = course.ditches.get(t) == Some(&true) && flow[t] < enough;
        if dam[t].is_some() || ditch {
            continue;
        }
        if d.filled[t] > f[t] + HOLLOW {
            fresh[t] = course.lakes.get(t) != Some(&false) || flow[t] >= enough || fresh[down];
        } else if flow[t] >= enough && f[t] > sea {
            fresh[t] = true;
            flowx[t] = (down % g.w) as f64 - (t % g.w) as f64;
            flowy[t] = (down / g.w) as f64 - (t / g.w) as f64;
        }
    }
    for &t in &d.order {
        if fresh[t] {
            let down = d.down[t];
            level[t] = level[t].max(dam[down].unwrap_or(level[down]));
        }
    }
    for &t in d.order.iter().rev() {
        let down = d.down[t];
        if fresh[t] && fresh[down] {
            level[down] = level[down].min(level[t]);
        }
    }
    let mut led: Vec<(u32, u32)> = vec![];
    for &(t, middle) in course.beds {
        let (b, m) = (t as usize, middle as usize);
        if fresh[m] && !fresh[b] && dam[b].is_none() && f[b] > sea {
            (fresh[b], level[b]) = (true, level[m]);
            (flowx[b], flowy[b]) = (flowx[m], flowy[m]);
            led.push((t, middle));
        }
    }
    if course.ditches.contains(&true) {
        let mut runs: VecDeque<(usize, usize)> =
            d.order.iter().filter(|&&t| fresh[t]).map(|&t| (t, t)).collect();
        // What runs out of a broad bed comes from its middle.
        let from: std::collections::HashMap<u32, u32> = led.iter().copied().collect();
        runs.iter_mut().for_each(|run| run.1 = from.get(&(run.0 as u32)).map_or(run.1, |&m| m as usize));
        while let Some((t, from)) = runs.pop_front() {
            g.sides(t, |n| {
                let ditch = course.ditches[n] && dam[n].is_none() && f[n] > sea;
                if ditch && !fresh[n] && f[n] <= d.filled[from] {
                    fresh[n] = true;
                    level[n] = level[from];
                    led.push((n as u32, from as u32));
                    runs.push_back((n, from));
                }
            });
        }
    }
    Rivers { led, enough, fresh, flow, down: d.down, order: d.order, flowx, flowy }
}

/// Fresh water that rises and falls as one.
#[derive(Clone)]
pub struct Pool {
    /// Its tiles, the last to run dry first.
    pub tiles: Vec<u32>,
    /// Rain that reaches it without passing through another one, and the pool it runs on into.
    pub rain: f64,
    pub down: Option<usize>,
    /// It stands still, so it can freeze.
    pub still: bool,
    /// No river comes here any more, and what is left runs off.
    pub left: bool,
}

/// Cuts all fresh water into pools of at most 8 x 8 tiles, so that a long river is many. Those
/// upstream come first. Also returns the pool of each tile, or -1.
/// `left`: tiles of old beds with some water in them, which make pools of their own. `basin`: which great lake a
/// tile belongs to, or 0. Such a lake is one pool, which shrinks from its shores to its deepest place, by the
/// heights `f`.
pub fn pools(g: Grid, r: &Rivers, left: &[bool], (basin, f): (&[u8], &[f64])) -> (Vec<Pool>, Vec<i32>) {
    let left = |t: usize| left.get(t) == Some(&true);
    let mut block: Vec<_> = (0..r.fresh.len()).map(|t| ((t % g.w) / 8, (t / g.w) / 8)).collect();
    for (t, &lake) in basin.iter().enumerate().filter(|&(t, &lake)| lake > 0 && r.fresh[t]) {
        block[t] = (usize::MAX, lake as usize);
    }
    let mut rank = vec![(0, 0); r.fresh.len()];
    r.order.iter().enumerate().for_each(|(k, &t)| rank[t] = (k, 0));
    // The water in a ditch is that of the river beside it.
    for (k, &(t, from)) in r.led.iter().enumerate() {
        block[t as usize] = block[from as usize];
        rank[t as usize] = (rank[from as usize].0, k + 1);
    }
    let mut found: Vec<Vec<u32>> = vec![];
    let mut seen = vec![false; r.fresh.len()];
    for &s in &r.order {
        if !(r.fresh[s] || left(s)) || seen[s] {
            continue;
        }
        seen[s] = true;
        let (mut stack, mut tiles) = (vec![s], vec![]);
        while let Some(t) = stack.pop() {
            tiles.push(t as u32);
            g.sides(t, |n| {
                let alike = left(n) == left(s) && (r.fresh[n] || left(n));
                if block[n] == block[t] && alike && !seen[n] {
                    seen[n] = true;
                    stack.push(n);
                }
            });
        }
        tiles.sort_by_key(|&t| rank[t as usize]);
        found.push(tiles);
    }
    found.sort_by_key(|tiles| Reverse(rank[tiles[0] as usize]));
    let mut pool_of = vec![-1; r.fresh.len()];
    for (k, tiles) in found.iter().enumerate() {
        tiles.iter().for_each(|&t| pool_of[t as usize] = k as i32);
    }
    let next = |k: usize| {
        let mut t = r.down[found[k][0] as usize];
        while t != usize::MAX && (pool_of[t] < 0 || pool_of[t] == k as i32) {
            t = r.down[t];
        }
        (t != usize::MAX).then(|| pool_of[t] as usize).filter(|&n| n > k)
    };
    let passes = |k: usize| found[k].iter().map(|&t| r.flow[t as usize]).fold(0.0, f64::max);
    let mut rain: Vec<f64> = (0..found.len()).map(passes).collect();
    for k in (0..found.len()).rev() {
        if let Some(n) = next(k) {
            rain[n] = (rain[n] - passes(k)).max(0.5);
        }
    }
    let still = |tiles: &[u32]| {
        tiles.iter().all(|&t| r.flowx[t as usize] == 0.0 && r.flowy[t as usize] == 0.0)
    };
    let pools = (0..found.len()).map(|k| Pool {
        rain: if left(found[k][0] as usize) { 0.0 } else { rain[k] },
        left: left(found[k][0] as usize),
        down: next(k),
        still: still(&found[k]),
        tiles: found[k].clone(),
    });
    let mut pools: Vec<Pool> = pools.collect();
    for pool in pools.iter_mut().filter(|p| block[p.tiles[0] as usize].0 == usize::MAX) {
        pool.tiles.sort_by(|&a, &b| f[a as usize].total_cmp(&f[b as usize]).then(a.cmp(&b)));
    }
    (pools, pool_of)
}
