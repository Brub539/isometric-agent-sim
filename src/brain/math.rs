//! The little arithmetic that brains run on. Every sum here is defined to the last bit: which number
//! is added after which never changes, only how many are worked on at a time. So whoever has wide
//! registers (`wide`) gets the same answers as everybody else, only sooner.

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

/// Adds the dot product of each row of a table with `v` to each of `to`.
#[inline(always)]
pub fn dots<const N: usize>(to: &mut [f32], table: &[f32], v: &[f32; N]) {
    let rows = table.as_chunks::<N>().0;
    let done = wide::dots(to, rows, v);
    to[done..].iter_mut().zip(&rows[done..]).for_each(|(t, row)| *t += dot(row, v));
}

/// Adds x times each of `from` to each of `to`.
#[inline(always)]
pub fn add_scaled(to: &mut [f32], x: f32, from: &[f32]) {
    for (t, f) in to.iter_mut().zip(from) {
        *t += x * f;
    }
}

/// Adds to `sum` some rows of a table, each times its number.
#[inline(always)]
pub fn gather<const N: usize>(sum: &mut [f32; N], table: &[f32], some: &[(u16, f32)]) {
    let rows = table.as_chunks::<N>().0;
    wide::sweep(sum, some.len(), |k| (&rows[some[k].0 as usize], some[k].1));
}

/// The same with every row of a table.
#[inline(always)]
pub fn blend<const N: usize>(sum: &mut [f32; N], table: &[[f32; N]], xs: &[f32]) {
    let n = table.len().min(xs.len());
    let (table, xs) = (&table[..n], &xs[..n]);
    wide::sweep(sum, n, |k| (&table[k], xs[k]));
}

/// Softsign: between -1 and 1, and never quite flat.
#[inline(always)]
pub fn squash(v: f32) -> f32 {
    v / (1.0 + v.abs())
}

/// Facts without the zeros: which, and how strong.
#[inline(always)]
pub fn pick(all: &[f32], first: u16, to: &mut Vec<(u16, f32)>) {
    let (chunks, rest) = all.as_chunks::<LANES>();
    let mut at = first;
    for chunk in chunks {
        let mut there = (0..LANES).fold(0u32, |m, k| m | ((chunk[k] != 0.0) as u32) << k);
        while there != 0 {
            let k = there.trailing_zeros() as usize;
            to.push((at + k as u16, chunk[k]));
            there &= there - 1;
        }
        at += LANES as u16;
    }
    let there = rest.iter().enumerate().filter(|(_, &x)| x != 0.0);
    to.extend(there.map(|(k, &x)| (at + k as u16, x)));
}

/// Many short lists of facts, turned around: for each row of a table, which of the lists hold it, and
/// how strongly. A row of the gradient is then fetched and put back once, and not once for each fact.
/// The lists stay in their order, so the sums are the same to the last bit.
#[derive(Clone, Default)]
pub struct Turned {
    /// The rows that are in any list, and where the entries of each end.
    rows: Vec<(u16, u32)>,
    entries: Vec<(u16, f32)>,
}

impl Turned {
    /// `lists`: the number of a list, what is added to each of its rows, and its facts.
    pub fn of<'a, I>(rows: usize, lists: impl Fn() -> I) -> Self
    where
        I: Iterator<Item = (u16, usize, &'a [(u16, f32)])>,
    {
        let mut next = vec![0u32; rows + 1];
        lists().for_each(|(_, first, facts)| {
            facts.iter().for_each(|f| next[first + f.0 as usize + 1] += 1)
        });
        let mut all = Turned::default();
        for k in 0..rows {
            next[k + 1] += next[k];
            if next[k + 1] > next[k] {
                all.rows.push((k as u16, next[k + 1]));
            }
        }
        all.entries = vec![(0, 0.0); next[rows] as usize];
        lists().for_each(|(which, first, facts)| {
            for &(k, x) in facts {
                let at = &mut next[first + k as usize];
                all.entries[*at as usize] = (which, x);
                *at += 1;
            }
        });
        all
    }

    /// Adds to each row of `to` what the lists that hold it bring: x times the row of `from` with the
    /// number of the list.
    pub fn add<const N: usize>(&self, to: &mut [f32], from: &[[f32; N]]) {
        let to = to.as_chunks_mut::<N>().0;
        let mut begin = 0;
        for &(row, end) in &self.rows {
            let some = &self.entries[begin..end as usize];
            gather(&mut to[row as usize], from.as_flattened(), some);
            begin = end as usize;
        }
    }
}

/// Sixteen numbers at a time, the sums kept in registers from the first row to the last.
#[cfg(all(target_arch = "x86_64", target_feature = "avx512f"))]
mod wide {
    use super::LANES;
    use std::arch::x86_64::*;

    /// Adds to `sum` n rows, each times its number, in their order.
    #[inline(always)]
    pub fn sweep<'a, const N: usize>(
        sum: &mut [f32; N],
        n: usize,
        row: impl Fn(usize) -> (&'a [f32; N], f32),
    ) {
        const MANY: usize = 4 * LANES;
        let mut at = 0;
        // SAFETY: every read and write lies within N numbers, and `target_feature` says that these
        // instructions are there.
        unsafe {
            while at + MANY <= N {
                let to = sum.as_mut_ptr().add(at);
                let mut s: [__m512; 4] =
                    std::array::from_fn(|k| _mm512_loadu_ps(to.add(k * LANES)));
                for k in 0..n {
                    let (from, x) = row(k);
                    let (from, x) = (from.as_ptr().add(at), _mm512_set1_ps(x));
                    let part = |k: usize| _mm512_mul_ps(x, _mm512_loadu_ps(from.add(k * LANES)));
                    s[0] = _mm512_add_ps(s[0], part(0));
                    s[1] = _mm512_add_ps(s[1], part(1));
                    s[2] = _mm512_add_ps(s[2], part(2));
                    s[3] = _mm512_add_ps(s[3], part(3));
                }
                (0..4).for_each(|k| _mm512_storeu_ps(to.add(k * LANES), s[k]));
                at += MANY;
            }
            while at < N {
                let mask = if N - at >= LANES { !0 } else { (1u16 << (N - at)) - 1 };
                let to = sum.as_mut_ptr().add(at);
                let mut s = _mm512_maskz_loadu_ps(mask, to);
                for k in 0..n {
                    let (from, x) = row(k);
                    let from = _mm512_maskz_loadu_ps(mask, from.as_ptr().add(at));
                    s = _mm512_add_ps(s, _mm512_mul_ps(_mm512_set1_ps(x), from));
                }
                _mm512_mask_storeu_ps(to, mask, s);
                at += LANES;
            }
        }
    }

    /// Dot products of sixteen rows at a time: their sixteen lanes are turned around, so that they are
    /// added up side by side. Returns how many rows it did.
    #[inline(always)]
    pub fn dots<const N: usize>(to: &mut [f32], rows: &[[f32; N]], v: &[f32; N]) -> usize {
        let (tos, rows) = (to.as_chunks_mut::<LANES>().0, rows.as_chunks::<LANES>().0);
        let done = tos.len().min(rows.len()) * LANES;
        let whole = N / LANES * LANES;
        for (to, rows) in tos.iter_mut().zip(rows) {
            // SAFETY: as above.
            unsafe {
                let lanes = std::array::from_fn(|r| {
                    let mut s = _mm512_setzero_ps();
                    for at in (0..whole).step_by(LANES) {
                        let (a, b) = (rows[r].as_ptr().add(at), v.as_ptr().add(at));
                        s = _mm512_add_ps(s, _mm512_mul_ps(_mm512_loadu_ps(a), _mm512_loadu_ps(b)));
                    }
                    s
                });
                let mut sum = _mm512_setzero_ps();
                turn(lanes).into_iter().for_each(|lane| sum = _mm512_add_ps(sum, lane));
                if whole < N {
                    let rest: [f32; LANES] = std::array::from_fn(|r| {
                        rows[r][whole..].iter().zip(&v[whole..]).map(|(x, y)| x * y).sum()
                    });
                    sum = _mm512_add_ps(sum, _mm512_loadu_ps(rest.as_ptr()));
                }
                _mm512_storeu_ps(to.as_mut_ptr(), _mm512_add_ps(_mm512_loadu_ps(to.as_ptr()), sum));
            }
        }
        done
    }

    /// Rows become columns.
    #[inline(always)]
    unsafe fn turn(r: [__m512; LANES]) -> [__m512; LANES] {
        let pairs: [__m512d; LANES] = std::array::from_fn(|k| {
            let (a, b) = (r[k & !1], r[k | 1]);
            _mm512_castps_pd(if k % 2 == 0 {
                _mm512_unpacklo_ps(a, b)
            } else {
                _mm512_unpackhi_ps(a, b)
            })
        });
        // Four rows each: k % 4 says which column of every group of four it holds.
        let fours: [__m512; LANES] = std::array::from_fn(|k| {
            let (g, c) = (k & !3, k % 4);
            let (a, b) = (pairs[g + c / 2], pairs[g + 2 + c / 2]);
            _mm512_castpd_ps(if c % 2 == 0 {
                _mm512_unpacklo_pd(a, b)
            } else {
                _mm512_unpackhi_pd(a, b)
            })
        });
        let eights: [__m512; LANES] = std::array::from_fn(|k| {
            let (half, odd, c) = (k & 8, (k >> 2) & 1, k % 4);
            let (a, b) = (fours[half + c], fours[half + 4 + c]);
            if odd == 0 {
                _mm512_shuffle_f32x4::<0x88>(a, b)
            } else {
                _mm512_shuffle_f32x4::<0xdd>(a, b)
            }
        });
        // Column 4 g + c lies in the groups with g even (0x88) or odd (0xdd).
        std::array::from_fn(|k| {
            let (g, c) = (k / 4, k % 4);
            let (a, b) = (eights[(g & 1) * 4 + c], eights[8 + (g & 1) * 4 + c]);
            if g < 2 {
                _mm512_shuffle_f32x4::<0x88>(a, b)
            } else {
                _mm512_shuffle_f32x4::<0xdd>(a, b)
            }
        })
    }
}

/// For everyone else the compiler does as many at a time as it can.
#[cfg(not(all(target_arch = "x86_64", target_feature = "avx512f")))]
mod wide {
    /// Four rows at a time, so that the sum is fetched and put back a quarter as often.
    #[inline(always)]
    pub fn sweep<'a, const N: usize>(
        sum: &mut [f32; N],
        n: usize,
        row: impl Fn(usize) -> (&'a [f32; N], f32),
    ) {
        let fours = n / 4 * 4;
        for k in (0..fours).step_by(4) {
            let [(a, x), (b, y), (c, z), (d, w)] = [row(k), row(k + 1), row(k + 2), row(k + 3)];
            for i in 0..N {
                sum[i] = (((sum[i] + x * a[i]) + y * b[i]) + z * c[i]) + w * d[i];
            }
        }
        for (row, x) in (fours..n).map(row) {
            super::add_scaled(sum, x, row);
        }
    }

    pub fn dots<const N: usize>(_: &mut [f32], _: &[[f32; N]], _: &[f32; N]) -> usize {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    /// As plainly as can be.
    fn plain<const N: usize>(sum: &mut [f32; N], rows: &[[f32; N]], some: &[(u16, f32)]) {
        some.iter().for_each(|&(k, x)| (0..N).for_each(|i| sum[i] += x * rows[k as usize][i]));
    }

    fn same<const N: usize>(dice: &mut Rng) {
        let mut any = || dice.normal() as f32;
        let rows: Vec<[f32; N]> = (0..37).map(|_| std::array::from_fn(|_| any())).collect();
        let some: Vec<(u16, f32)> = (0..50).map(|k| ((k * 7 % 37) as u16, any())).collect();
        let mut sums = [std::array::from_fn(|k| k as f32); 2];
        plain(&mut sums[0], &rows, &some);
        gather(&mut sums[1], rows.as_flattened(), &some);
        assert_eq!(sums[0].map(f32::to_bits), sums[1].map(f32::to_bits));
        let mut all = [vec![0.5; 37], vec![0.5; 37]];
        all[0].iter_mut().zip(&rows).for_each(|(t, row)| *t += dot(row, &rows[3]));
        dots(&mut all[1], rows.as_flattened(), &rows[3]);
        assert_eq!(all[0], all[1]);
        let lists = || some.chunks(9).enumerate().map(|(k, facts)| (k as u16, 0, facts));
        let mut tables = [vec![[0.25f32; N]; 37], vec![[0.25f32; N]; 37]];
        for (k, _, facts) in lists() {
            facts
                .iter()
                .for_each(|f| add_scaled(&mut tables[0][f.0 as usize], f.1, &rows[k as usize]));
        }
        Turned::of(37, lists).add(tables[1].as_flattened_mut(), &rows);
        assert_eq!(tables[0], tables[1]);
    }

    #[test]
    fn many_at_a_time_come_to_the_same_as_one_by_one() {
        let mut dice = Rng::from_seed(8);
        same::<64>(&mut dice);
        same::<16>(&mut dice);
        same::<18>(&mut dice);
        same::<7>(&mut dice);
        same::<48>(&mut dice);
    }

    #[test]
    fn only_zeros_are_left_out() {
        let all: Vec<f32> = (0..73).map(|k| if k % 3 == 0 { k as f32 } else { 0.0 }).collect();
        let mut found = vec![];
        pick(&all, 5, &mut found);
        let there = (1..25).map(|k| (3 * k + 5, 3.0 * k as f32));
        assert_eq!(found, there.collect::<Vec<_>>());
    }
}
