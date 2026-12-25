//! The little arithmetic that brains run on, written so that the compiler can do many numbers at a
//! time.

const LANES: usize = 16;

#[inline(always)]
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0.0f32; LANES];
    let (mut x, mut y) = (a.chunks_exact(LANES), b.chunks_exact(LANES));
    for (x, y) in (&mut x).zip(&mut y) {
        for k in 0..LANES {
            lanes[k] += x[k] * y[k];
        }
    }
    let rest: f32 = x.remainder().iter().zip(y.remainder()).map(|(x, y)| x * y).sum();
    lanes.iter().sum::<f32>() + rest
}

/// Adds x times each of `from` to each of `to`.
#[inline(always)]
pub fn add_scaled(to: &mut [f32], x: f32, from: &[f32]) {
    for (t, f) in to.iter_mut().zip(from) {
        *t += x * f;
    }
}

/// Softsign: between -1 and 1, and never quite flat.
#[inline(always)]
pub fn squash(v: f32) -> f32 {
    v / (1.0 + v.abs())
}
