//! Water finds its way to the sea, cuts valleys and fills lakes.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use super::terrain::Grid;
use crate::constants::*;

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
struct Drainage {
    filled: Vec<f64>,
    down: Vec<usize>,
    order: Vec<usize>,
}

/// Floods the land from the sea, always over the lowest shore first (Barnes et al. 2014,
/// priority-flood).
fn drain(g: Grid, f: &[f64], sea: f64) -> Drainage {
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
fn gather(rain: &[f64], d: &Drainage) -> Vec<f64> {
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

pub struct Rivers {
    pub fresh: Vec<bool>,
    pub flowx: Vec<f64>,
    pub flowy: Vec<f64>,
}

/// Lakes in the hollows, rivers where enough water comes together. Levels are changed so that no
/// river runs uphill.
pub fn rivers(g: Grid, f: &[f64], sea: f64, rain: &[f64], level: &mut [i8]) -> Rivers {
    let d = drain(g, f, sea);
    let flow = gather(rain, &d);
    let n = f.len();
    let mut out = Rivers { fresh: vec![false; n], flowx: vec![0.0; n], flowy: vec![0.0; n] };
    let most = d.order.iter().filter(|&&t| f[t] > sea).fold(0.0, |m: f64, &t| m.max(flow[t]));
    let enough = (9.0 + n as f64 / 1500.0).min(0.6 * most);
    for &t in &d.order {
        let down = d.down[t];
        if d.filled[t] > f[t] + 0.012 {
            out.fresh[t] = true;
        } else if flow[t] >= enough && f[t] > sea {
            out.fresh[t] = true;
            out.flowx[t] = (down % g.w) as f64 - (t % g.w) as f64;
            out.flowy[t] = (down / g.w) as f64 - (t / g.w) as f64;
        }
    }
    for &t in &d.order {
        if out.fresh[t] {
            level[t] = level[t].max(level[d.down[t]]);
        }
    }
    for &t in d.order.iter().rev() {
        let down = d.down[t];
        if out.fresh[t] && out.fresh[down] {
            level[down] = level[down].min(level[t]);
        }
    }
    out
}

/// Numbers every body of fresh water, none larger than 8 x 8 tiles so that a long river is many.
pub fn water_bodies(g: Grid, kind: &[u8]) -> (Vec<i32>, usize) {
    let block = |t: usize| ((t % g.w) / 8, (t / g.w) / 8);
    let (mut body, mut count) = (vec![-1; kind.len()], 0);
    for s in 0..kind.len() {
        if kind[s] != FRESH || body[s] >= 0 {
            continue;
        }
        body[s] = count;
        let mut stack = vec![s];
        while let Some(t) = stack.pop() {
            g.sides(t, |n| {
                if block(n) == block(t) && kind[n] == FRESH && body[n] < 0 {
                    body[n] = count;
                    stack.push(n);
                }
            });
        }
        count += 1;
    }
    (body, count as usize)
}
