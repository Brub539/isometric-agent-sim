//! Port of isosim/world/terrain.py.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::climate::rainfall;
use crate::rng::Rng;
use crate::settings::*;

pub const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// The parts of an island that never change.
pub struct Land {
    pub level: Vec<i8>,
    pub kind: Vec<u8>,
    pub flowx: Vec<f64>,
    pub flowy: Vec<f64>,
    pub land: Vec<u32>,
    pub fertile: Vec<bool>,
    pub rain: Vec<f64>,
    pub warmth: Vec<f64>,
    pub horizon: Vec<f64>,
    pub wind: usize,
    /// Which body of fresh water a tile belongs to, or -1.
    pub body: Vec<i32>,
    pub bodies: usize,
}

#[inline]
pub fn passable(w: usize, h: usize, level: &[i8], x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    if x1 < 0 || y1 < 0 || x1 >= w as i32 || y1 >= h as i32 {
        return false;
    }
    let d = level[y1 as usize * w + x1 as usize] as i32 - level[y0 as usize * w + x0 as usize] as i32;
    (-MAX_STEP..=MAX_STEP).contains(&d)
}

/// Calls `f` with each of the four neighbours of tile t that is on the map.
#[inline]
pub fn sides(w: usize, h: usize, t: usize, mut f: impl FnMut(usize)) {
    let (x, y) = ((t % w) as i32, (t / w) as i32);
    for (sx, sy) in SIDES {
        let (nx, ny) = (x + sx, y + sy);
        if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
            f(ny as usize * w + nx as usize);
        }
    }
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

/// The rows and columns a disc of radius r around a point may touch.
fn around(c: f64, r: f64, n: usize) -> std::ops::Range<usize> {
    ((c - r) as i32).max(0) as usize..n.min(((c + r) as i32 + 2).max(0) as usize)
}

fn cone(w: usize, h: usize, f: &mut [f64], cx: f64, cy: f64, r: f64, a: f64) {
    for y in around(cy, r, h) {
        for x in around(cx, r, w) {
            let (ex, ey) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
            let q = 1.0 - (ex * ex + ey * ey) / (r * r);
            if q > 0.0 {
                f[y * w + x] += a * q * q;
            }
        }
    }
}

fn noise(w: usize, h: usize, f: &mut [f64], rng: &mut Rng, cell: f64, amp: f64) {
    let gw = (w as f64 / cell) as usize + 2;
    let gh = (h as f64 / cell) as usize + 2;
    let grid: Vec<f64> = (0..gw * gh).map(|_| rng.unit()).collect();
    for y in 0..h {
        let gy = y as f64 / cell;
        let iy = gy as usize;
        let fy = smooth(gy - iy as f64);
        for x in 0..w {
            let gx = x as f64 / cell;
            let ix = gx as usize;
            let fx = smooth(gx - ix as f64);
            let (a, b) = (grid[iy * gw + ix], grid[iy * gw + ix + 1]);
            let (c, d) = (grid[(iy + 1) * gw + ix], grid[(iy + 1) * gw + ix + 1]);
            let top = a + (b - a) * fx;
            let bot = c + (d - c) * fx;
            f[y * w + x] += amp * (top + (bot - top) * fy);
        }
    }
}

fn heightfield(w: usize, h: usize, shape: usize, rng: &mut Rng) -> Vec<f64> {
    let (wf, hf) = (w as f64, h as f64);
    let m = w.min(h) as f64;
    let crowd = w * h / 1024;
    let mut f = vec![0.0f64; w * h];
    match shape {
        0 => {
            for _ in 0..4 + rng.below(4) + crowd / 2 {
                let cx = (0.2 + 0.6 * rng.unit()) * wf;
                let cy = (0.2 + 0.6 * rng.unit()) * hf;
                let r = (0.13 + 0.25 * rng.unit()) * m;
                let a = 0.4 + 0.6 * rng.unit();
                cone(w, h, &mut f, cx, cy, r, a);
            }
        }
        1 => {
            for _ in 0..7 + crowd {
                let cx = (0.1 + 0.8 * rng.unit()) * wf;
                let cy = (0.1 + 0.8 * rng.unit()) * hf;
                let r = (0.10 + 0.13 * rng.unit()) * m;
                let a = 0.4 + 0.6 * rng.unit();
                cone(w, h, &mut f, cx, cy, r, a);
            }
        }
        2 => {
            for k in 0..16 {
                let (mut a, mut b) = (DX[1 + k / 2], DY[1 + k / 2]);
                if k % 2 == 1 {
                    a = (a + DX[1 + (k / 2 + 1) % 8]) * 0.54;
                    b = (b + DY[1 + (k / 2 + 1) % 8]) * 0.54;
                }
                let r = 0.30 + 0.04 * rng.unit();
                let wide = (0.13 + 0.05 * rng.unit()) * m;
                let high = 0.5 + 0.5 * rng.unit();
                cone(w, h, &mut f, (0.5 + r * a) * wf, (0.5 + r * b) * hf, wide, high);
            }
        }
        _ => {
            let lean = 0.6 * rng.unit() - 0.3;
            for _ in 0..7 + crowd / 3 {
                let t = 0.12 + 0.76 * rng.unit();
                let off = 0.5 + lean * (t - 0.5) * 2.0 + 0.10 * (rng.unit() - 0.5);
                let wide = (0.12 + 0.14 * rng.unit()) * m;
                let high = 0.5 + 0.6 * rng.unit();
                cone(w, h, &mut f, t * wf, off * hf, wide, high);
            }
        }
    }
    noise(w, h, &mut f, rng, m / 3.7, 0.55);
    noise(w, h, &mut f, rng, if m < 72.0 { m / 9.0 } else { 8.0 }, 0.20);

    for y in 0..h {
        let v = (y as f64 + 0.5) / hf * 2.0 - 1.0;
        for x in 0..w {
            let u = (x as f64 + 0.5) / wf * 2.0 - 1.0;
            let q = u * u + v * v - 0.6 * u * u * v * v;
            f[y * w + x] = (f[y * w + x] + BASE[shape]) * if q < 1.0 { 1.0 - q * q } else { 0.0 };
        }
    }
    let mut f = blur(w, h, &f);

    for _ in 0..1 + rng.below(3) + crowd {
        let cx = (0.15 + 0.7 * rng.unit()) * wf;
        let cy = (0.15 + 0.7 * rng.unit()) * hf;
        let r = 3.0 + 3.0 * rng.unit();
        let a = 0.20 + 0.16 * rng.unit();
        let way = 1 + rng.below(8);
        for y in around(cy, r, h) {
            for x in around(cx, r, w) {
                let (ex, ey) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                let d2 = ex * ex + ey * ey;
                if d2 >= r * r {
                    continue;
                }
                let q = 1.0 - d2 / (r * r);
                let along = ex * DX[way] + ey * DY[way];
                let edge = if along > 0.0 && along * along > 0.4 * d2 { 1.0 } else { 0.12 };
                f[y * w + x] += a * if q < edge { q / edge } else { 1.0 };
            }
        }
    }
    f
}

const SEA_SHARE: [f64; 4] = [0.42, 0.62, 0.46, 0.50];
const BASE: [f64; 4] = [0.30, 0.10, 0.18, 0.12];

pub fn blur(w: usize, h: usize, f: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let (mut total, mut count) = (0.0, 0);
            for ny in y.saturating_sub(1)..(y + 2).min(h) {
                for nx in x.saturating_sub(1)..(x + 2).min(w) {
                    total += f[ny * w + nx];
                    count += 1;
                }
            }
            out[y * w + x] = total / count as f64;
        }
    }
    out
}

#[derive(PartialEq)]
struct Shore(f64, usize);
impl Eq for Shore {}
impl PartialOrd for Shore {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Shore {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&o.0).then(self.1.cmp(&o.1))
    }
}

struct Drainage {
    filled: Vec<f64>,
    down: Vec<usize>,
    order: Vec<usize>,
}

/// Priority-flood from the sea; see the Python version.
fn drain(w: usize, h: usize, f: &[f64], sea: f64) -> Drainage {
    let mut d = Drainage { filled: f.to_vec(), down: vec![usize::MAX; w * h], order: vec![] };
    let mut seen: Vec<bool> = f.iter().map(|&v| v <= sea).collect();
    let mut heap: BinaryHeap<_> = (0..w * h).filter(|&t| seen[t]).map(|t| Reverse(Shore(f[t], t))).collect();
    while let Some(Reverse(Shore(z, t))) = heap.pop() {
        sides(w, h, t, |n| {
            if !seen[n] {
                seen[n] = true;
                d.down[n] = t;
                d.filled[n] = if f[n] < z { z } else { f[n] };
                d.order.push(n);
                heap.push(Reverse(Shore(d.filled[n], n)));
            }
        });
    }
    d
}

fn gather(rain: &[f64], d: &Drainage) -> Vec<f64> {
    let mut flow = rain.to_vec();
    for &t in d.order.iter().rev() {
        flow[d.down[t]] += flow[t];
    }
    flow
}

fn erode(w: usize, h: usize, f: &[f64], sea: f64, rain: &[f64]) -> Vec<f64> {
    let d = drain(w, h, f, sea);
    let flow = gather(rain, &d);
    let mut out = f.to_vec();
    for &t in &d.order {
        let fall = d.filled[t] - d.filled[d.down[t]];
        let cut = 0.10 * flow[t].sqrt() * fall;
        out[t] = f[t] - if cut < 0.6 * fall { cut } else { 0.6 * fall };
    }
    out
}

type Rivers = (Vec<bool>, Vec<f64>, Vec<f64>);

fn rivers(w: usize, h: usize, f: &[f64], sea: f64, rain: &[f64], level: &mut [i8]) -> Rivers {
    let d = drain(w, h, f, sea);
    let flow = gather(rain, &d);
    let n = w * h;
    let (mut fresh, mut flowx, mut flowy) = (vec![false; n], vec![0.0; n], vec![0.0; n]);
    let most = d.order.iter().filter(|&&t| f[t] > sea).fold(0.0, |m: f64, &t| if flow[t] > m { flow[t] } else { m });
    let enough = (9.0 + n as f64 / 1500.0).min(0.6 * most);
    for &t in &d.order {
        let down = d.down[t];
        if d.filled[t] > f[t] + 0.012 {
            fresh[t] = true;
        } else if flow[t] >= enough && f[t] > sea {
            fresh[t] = true;
            flowx[t] = ((down % w) as i32 - (t % w) as i32) as f64;
            flowy[t] = ((down / w) as i32 - (t / w) as i32) as f64;
        }
    }
    for &t in &d.order {
        if fresh[t] && level[t] < level[d.down[t]] {
            level[t] = level[d.down[t]];
        }
    }
    for &t in d.order.iter().rev() {
        let down = d.down[t];
        if fresh[t] && fresh[down] && level[down] > level[t] {
            level[down] = level[t];
        }
    }
    (fresh, flowx, flowy)
}

fn mainland(w: usize, h: usize, level: &[i8], kind: &[u8]) -> Vec<u32> {
    let mut seen = vec![false; w * h];
    let mut best: Vec<u32> = vec![];
    for s in 0..w * h {
        if seen[s] || kind[s] <= FRESH {
            continue;
        }
        seen[s] = true;
        let (mut stack, mut dry) = (vec![s], vec![]);
        while let Some(t) = stack.pop() {
            if kind[t] > FRESH {
                dry.push(t as u32);
            }
            sides(w, h, t, |k| {
                let d = level[k] as i32 - level[t] as i32;
                if d.abs() <= MAX_STEP && !seen[k] {
                    seen[k] = true;
                    stack.push(k);
                }
            });
        }
        if dry.len() > best.len() {
            best = dry;
        }
    }
    best.sort_unstable();
    best
}

fn ground(level: i32, warmth: f64, rain: f64, fresh: bool, wet_beside: bool, coast: bool) -> u8 {
    if level == 0 {
        SEA
    } else if fresh {
        FRESH
    } else if warmth < 13.5 {
        SNOW
    } else if level >= LEVELS - 2 || (level >= LEVELS - 4 && rain < 0.45) {
        ROCK
    } else if coast && level == 1 {
        SAND
    } else if wet_beside && rain > 0.62 {
        MARSH
    } else if rain < 0.26 {
        SAND
    } else if rain > 0.58 {
        FOREST
    } else {
        GRASS
    }
}

fn water_bodies(w: usize, h: usize, kind: &[u8]) -> (Vec<i32>, usize) {
    let (mut body, mut count) = (vec![-1; w * h], 0);
    for s in 0..w * h {
        if kind[s] != FRESH || body[s] >= 0 {
            continue;
        }
        body[s] = count;
        let mut stack = vec![s];
        while let Some(t) = stack.pop() {
            sides(w, h, t, |n| {
                let same_block = (n % w) / 8 == (t % w) / 8 && (n / w) / 8 == (t / w) / 8;
                if same_block && kind[n] == FRESH && body[n] < 0 {
                    body[n] = count;
                    stack.push(n);
                }
            });
        }
        count += 1;
    }
    (body, count as usize)
}

pub fn generate(w: usize, h: usize, shape: usize, rng: &mut Rng) -> Land {
    let mut f = heightfield(w, h, shape, rng);
    let mut ranked = f.clone();
    ranked.sort_by(|a, b| a.total_cmp(b));
    let sea = ranked[(f.len() as f64 * SEA_SHARE[shape]) as usize];
    let wind = rng.below(4);
    let rain = rainfall(w, h, &f, sea, wind);
    for _ in 0..2 {
        f = erode(w, h, &f, sea, &rain);
    }
    let top = f.iter().cloned().fold(f64::MIN, f64::max);
    let mut level: Vec<i8> = f
        .iter()
        .map(|&v| {
            if v <= sea {
                return 0;
            }
            let t = (v - sea) / (top - sea);
            LEVELS.min(1 + (t * (0.80 + 0.20 * t) * LEVELS as f64) as i32) as i8
        })
        .collect();
    let (fresh, flowx, flowy) = rivers(w, h, &f, sea, &rain, &mut level);
    let warmth: Vec<f64> = level.iter().map(|&k| SEA_TEMPERATURE - LAPSE * k as f64).collect();
    let kind: Vec<u8> = (0..w * h)
        .map(|t| {
            let mut beside = false;
            sides(w, h, t, |n| beside |= fresh[n] && level[n] == level[t]);
            let (x, y) = (t % w, t / w);
            let coast = (y.saturating_sub(1)..(y + 2).min(h))
                .any(|ny| (x.saturating_sub(1)..(x + 2).min(w)).any(|nx| level[ny * w + nx] == 0));
            ground(level[t] as i32, warmth[t], rain[t], fresh[t], beside, coast)
        })
        .collect();
    let land = mainland(w, h, &level, &kind);
    let mut fertile = vec![false; w * h];
    land.iter().for_each(|&t| fertile[t as usize] = true);
    let (body, bodies) = water_bodies(w, h, &kind);
    let horizon = super::sunlight::horizon(w, h, &level);
    Land { level, kind, flowx, flowy, land, fertile, rain, warmth, horizon, wind, body, bodies }
}
