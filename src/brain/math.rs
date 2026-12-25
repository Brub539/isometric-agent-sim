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

/// Adds to `sum` some rows of a table, each times its number. Four rows at a time, so that the sum is
/// fetched and put back a quarter as often; the order of the additions stays the same.
#[inline(always)]
pub fn gather<const N: usize>(sum: &mut [f32; N], table: &[f32], some: &[(u16, f32)]) {
    let rows = table.as_chunks::<N>().0;
    let (fours, rest) = some.as_chunks::<4>();
    for four in fours {
        let [a, b, c, d] = four.map(|(k, _)| &rows[k as usize]);
        let [x, y, z, w] = four.map(|(_, x)| x);
        for i in 0..N {
            sum[i] = (((sum[i] + x * a[i]) + y * b[i]) + z * c[i]) + w * d[i];
        }
    }
    for &(k, x) in rest {
        add_scaled(sum, x, &rows[k as usize]);
    }
}

/// The same with every row of a table.
#[inline(always)]
pub fn blend<const N: usize>(sum: &mut [f32; N], table: &[[f32; N]], xs: &[f32]) {
    let ((tables, rest), (fours, last)) = (table.as_chunks::<4>(), xs.as_chunks::<4>());
    for ([a, b, c, d], [x, y, z, w]) in tables.iter().zip(fours) {
        for i in 0..N {
            sum[i] = (((sum[i] + x * a[i]) + y * b[i]) + z * c[i]) + w * d[i];
        }
    }
    for (row, &x) in rest.iter().zip(last) {
        add_scaled(sum, x, row);
    }
}

/// Softsign: between -1 and 1, and never quite flat.
#[inline(always)]
pub fn squash(v: f32) -> f32 {
    v / (1.0 + v.abs())
}
