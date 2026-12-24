//! Port of isosim/world/terrain.py.

use crate::rng::Rng;
use crate::settings::{DX, DY, LEVELS, MAX_STEP, WATER};

const SIDES: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

pub struct Land {
    pub level: Vec<i8>,
    pub ttype: Vec<u8>,
    pub flowx: Vec<f64>,
    pub flowy: Vec<f64>,
    pub land: Vec<u32>,
    pub fertile: Vec<bool>,
    pub horizon: Vec<f64>,
}

#[inline]
pub fn passable(w: usize, h: usize, level: &[i8], x0: i32, y0: i32, x1: i32, y1: i32) -> bool {
    if x1 < 0 || y1 < 0 || x1 >= w as i32 || y1 >= h as i32 {
        return false;
    }
    let d = level[y1 as usize * w + x1 as usize] as i32 - level[y0 as usize * w + x0 as usize] as i32;
    (-MAX_STEP..=MAX_STEP).contains(&d)
}

fn smooth(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn heightfield(w: usize, h: usize, rng: &mut Rng) -> Vec<f64> {
    let (wf, hf) = (w as f64, h as f64);
    let m = w.min(h) as f64;
    let mut f = vec![0.0f64; w * h];

    for _ in 0..3 + rng.below(4) {
        let cx = (0.22 + 0.56 * rng.unit()) * wf;
        let cy = (0.22 + 0.56 * rng.unit()) * hf;
        let r = (0.16 + 0.24 * rng.unit()) * m;
        let a = 0.45 + 0.55 * rng.unit();
        for y in 0..h {
            for x in 0..w {
                let (ex, ey) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                let q = 1.0 - (ex * ex + ey * ey) / (r * r);
                if q > 0.0 {
                    f[y * w + x] += a * q * q;
                }
            }
        }
    }

    for (cell, amp) in [(m / 4.0, 0.50), (m / 9.0, 0.22)] {
        let gw = (wf / cell) as usize + 2;
        let gh = (hf / cell) as usize + 2;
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

    for y in 0..h {
        let v = (y as f64 + 0.5) / hf * 2.0 - 1.0;
        for x in 0..w {
            let u = (x as f64 + 0.5) / wf * 2.0 - 1.0;
            let e = (1.0 - u * u * u * u) * (1.0 - v * v * v * v);
            f[y * w + x] = (f[y * w + x] + 0.35) * e;
        }
    }
    let mut f = blur(w, h, &f);

    for _ in 0..1 + rng.below(3) {
        let cx = (0.2 + 0.6 * rng.unit()) * wf;
        let cy = (0.2 + 0.6 * rng.unit()) * hf;
        let r = (0.10 + 0.09 * rng.unit()) * m;
        let a = 0.22 + 0.16 * rng.unit();
        let way = 1 + rng.below(8);
        for y in 0..h {
            for x in 0..w {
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

fn blur(w: usize, h: usize, f: &[f64]) -> Vec<f64> {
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

fn terrace(f: &[f64]) -> Vec<i8> {
    let mut ranked = f.to_vec();
    ranked.sort_by(|a, b| a.total_cmp(b));
    let (sea, top) = (ranked[f.len() * 36 / 100], ranked[f.len() - 1]);
    f.iter()
        .map(|&v| {
            if v <= sea {
                return 0;
            }
            let mut t = (v - sea) / (top - sea);
            t *= 0.62 + 0.38 * t;
            LEVELS.min(1 + (t * LEVELS as f64) as i32) as i8
        })
        .collect()
}

type Rivers = (Vec<bool>, Vec<f64>, Vec<f64>);

fn rivers(w: usize, h: usize, f: &[f64], level: &mut [i8], rng: &mut Rng) -> Rivers {
    let n = w * h;
    let (mut flowx, mut flowy, mut river) = (vec![0.0; n], vec![0.0; n], vec![false; n]);
    for _ in 0..1 + rng.below(3) {
        let mut src = None;
        for _ in 0..60 {
            let t = rng.below(n);
            if level[t] >= 4 && !river[t] {
                src = Some(t);
                break;
            }
        }
        let Some(src) = src else { continue };
        let mut path = vec![src];
        let mut seen = vec![false; n];
        seen[src] = true;
        let mut t = src;
        while level[t] > 0 && !river[t] {
            let (x, y) = ((t % w) as i32, (t / w) as i32);
            let mut next: Option<usize> = None;
            for (sx, sy) in SIDES {
                let (nx, ny) = (x + sx, y + sy);
                if nx >= 0 && nx < w as i32 && ny >= 0 && ny < h as i32 {
                    let k = ny as usize * w + nx as usize;
                    if !seen[k] && next.is_none_or(|b| f[k] < f[b]) {
                        next = Some(k);
                    }
                }
            }
            let Some(k) = next else { break };
            path.push(k);
            seen[k] = true;
            t = k;
        }
        if level[t] > 0 && !river[t] {
            continue;
        }
        let mut bed = level[src];
        for p in path.windows(2) {
            let (a, b) = (p[0], p[1]);
            bed = bed.min(level[a]);
            level[a] = bed;
            river[a] = true;
            flowx[a] = (b % w) as f64 - (a % w) as f64;
            flowy[a] = (b / w) as f64 - (a / w) as f64;
        }
    }
    (river, flowx, flowy)
}

fn mainland(w: usize, h: usize, level: &[i8], ttype: &[u8]) -> Vec<u32> {
    let mut seen = vec![false; w * h];
    let mut best: Vec<u32> = vec![];
    for s in 0..w * h {
        if seen[s] || ttype[s] == WATER {
            continue;
        }
        seen[s] = true;
        let (mut stack, mut dry) = (vec![s], vec![]);
        while let Some(t) = stack.pop() {
            if ttype[t] != WATER {
                dry.push(t as u32);
            }
            let (x, y) = ((t % w) as i32, (t / w) as i32);
            for (sx, sy) in SIDES {
                let (nx, ny) = (x + sx, y + sy);
                if passable(w, h, level, x, y, nx, ny) {
                    let k = ny as usize * w + nx as usize;
                    if !seen[k] {
                        seen[k] = true;
                        stack.push(k);
                    }
                }
            }
        }
        if dry.len() > best.len() {
            best = dry;
        }
    }
    best.sort_unstable();
    best
}

pub fn generate(w: usize, h: usize, rng: &mut Rng) -> Land {
    let f = heightfield(w, h, rng);
    let mut level = terrace(&f);
    let (river, flowx, flowy) = rivers(w, h, &f, &mut level, rng);
    let ttype: Vec<u8> = level
        .iter()
        .zip(&river)
        .map(|(&k, &r)| match k {
            0 => WATER,
            _ if r => WATER,
            1 => 1,
            2..=5 => 2,
            6..=7 => 3,
            _ => 4,
        })
        .collect();
    let land = mainland(w, h, &level, &ttype);
    let mut fertile = vec![false; w * h];
    land.iter().for_each(|&t| fertile[t as usize] = true);
    let horizon = super::sunlight::horizon(w, h, &level);
    Land { level, ttype, flowx, flowy, land, fertile, horizon }
}
