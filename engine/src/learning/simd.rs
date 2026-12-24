//! Sixteen numbers at a time, in whatever registers the machine has. Every layer of the brain is a
//! multiple of sixteen wide.

pub const LANES: usize = 16;

#[cfg(target_feature = "avx512f")]
mod lanes {
    use std::arch::x86_64::*;

    #[derive(Clone, Copy)]
    pub struct F16(__m512);

    // SAFETY: this module exists only where the compiler was told that every machine running the
    // program has these instructions; the slices are checked to be sixteen long.
    impl F16 {
        #[inline(always)]
        pub fn splat(v: f32) -> Self {
            unsafe { F16(_mm512_set1_ps(v)) }
        }
        #[inline(always)]
        pub fn load(v: &[f32; 16]) -> Self {
            unsafe { F16(_mm512_loadu_ps(v.as_ptr())) }
        }
        #[inline(always)]
        pub fn store(self, v: &mut [f32; 16]) {
            unsafe { _mm512_storeu_ps(v.as_mut_ptr(), self.0) }
        }
        #[inline(always)]
        pub fn add(self, o: Self) -> Self {
            unsafe { F16(_mm512_add_ps(self.0, o.0)) }
        }
        #[inline(always)]
        pub fn mul(self, o: Self) -> Self {
            unsafe { F16(_mm512_mul_ps(self.0, o.0)) }
        }
        /// self * a + b
        #[inline(always)]
        pub fn mul_add(self, a: Self, b: Self) -> Self {
            unsafe { F16(_mm512_fmadd_ps(self.0, a.0, b.0)) }
        }
        /// `yes` where self is above zero, `no` elsewhere.
        #[inline(always)]
        pub fn pick(self, yes: Self, no: Self) -> Self {
            unsafe { F16(_mm512_mask_blend_ps(_mm512_cmp_ps_mask::<_CMP_GT_OQ>(self.0, _mm512_setzero_ps()), no.0, yes.0)) }
        }
        #[inline(always)]
        pub fn sum(self) -> f32 {
            unsafe { _mm512_reduce_add_ps(self.0) }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod lanes {
    use std::arch::wasm32::*;

    /// Four registers of four.
    #[derive(Clone, Copy)]
    pub struct F16([v128; 4]);

    #[inline(always)]
    fn each(f: impl Fn(usize) -> v128) -> F16 {
        F16([f(0), f(1), f(2), f(3)])
    }

    // SAFETY: .cargo/config.toml switches these instructions on for every browser build; the slices are
    // sixteen long, and WebAssembly loads need no alignment.
    impl F16 {
        #[inline(always)]
        pub fn splat(v: f32) -> Self {
            F16([f32x4_splat(v); 4])
        }
        #[inline(always)]
        pub fn load(v: &[f32; 16]) -> Self {
            each(|k| unsafe { v128_load(v.as_ptr().add(4 * k) as *const v128) })
        }
        #[inline(always)]
        pub fn store(self, v: &mut [f32; 16]) {
            for k in 0..4 {
                unsafe { v128_store(v.as_mut_ptr().add(4 * k) as *mut v128, self.0[k]) }
            }
        }
        #[inline(always)]
        pub fn add(self, o: Self) -> Self {
            each(|k| f32x4_add(self.0[k], o.0[k]))
        }
        #[inline(always)]
        pub fn mul(self, o: Self) -> Self {
            each(|k| f32x4_mul(self.0[k], o.0[k]))
        }
        #[inline(always)]
        pub fn mul_add(self, a: Self, b: Self) -> Self {
            each(|k| f32x4_add(f32x4_mul(self.0[k], a.0[k]), b.0[k]))
        }
        #[inline(always)]
        pub fn pick(self, yes: Self, no: Self) -> Self {
            each(|k| v128_bitselect(yes.0[k], no.0[k], f32x4_gt(self.0[k], f32x4_splat(0.0))))
        }
        #[inline(always)]
        pub fn sum(self) -> f32 {
            let v = f32x4_add(f32x4_add(self.0[0], self.0[1]), f32x4_add(self.0[2], self.0[3]));
            (f32x4_extract_lane::<0>(v) + f32x4_extract_lane::<1>(v)) + (f32x4_extract_lane::<2>(v) + f32x4_extract_lane::<3>(v))
        }
    }
}

#[cfg(not(any(target_feature = "avx512f", target_arch = "wasm32")))]
mod lanes {
    /// Two halves of eight, which compilers turn into vector instructions by themselves.
    #[derive(Clone, Copy)]
    pub struct F16([[f32; 8]; 2]);

    #[inline(always)]
    fn both(f: impl Fn(usize, usize) -> f32) -> F16 {
        let mut out = [[0.0; 8]; 2];
        for h in 0..2 {
            for k in 0..8 {
                out[h][k] = f(h, k);
            }
        }
        F16(out)
    }

    impl F16 {
        #[inline(always)]
        pub fn splat(v: f32) -> Self {
            F16([[v; 8]; 2])
        }
        #[inline(always)]
        pub fn load(v: &[f32; 16]) -> Self {
            both(|h, k| v[h * 8 + k])
        }
        #[inline(always)]
        pub fn store(self, v: &mut [f32; 16]) {
            v.copy_from_slice(self.0.as_flattened());
        }
        #[inline(always)]
        pub fn add(self, o: Self) -> Self {
            both(|h, k| self.0[h][k] + o.0[h][k])
        }
        #[inline(always)]
        pub fn mul(self, o: Self) -> Self {
            both(|h, k| self.0[h][k] * o.0[h][k])
        }
        #[inline(always)]
        pub fn mul_add(self, a: Self, b: Self) -> Self {
            both(|h, k| self.0[h][k] * a.0[h][k] + b.0[h][k])
        }
        #[inline(always)]
        pub fn pick(self, yes: Self, no: Self) -> Self {
            both(|h, k| if self.0[h][k] > 0.0 { yes.0[h][k] } else { no.0[h][k] })
        }
        #[inline(always)]
        pub fn sum(self) -> f32 {
            let v = both(|_, k| self.0[0][k] + self.0[1][k]).0[0];
            ((v[0] + v[4]) + (v[1] + v[5])) + ((v[2] + v[6]) + (v[3] + v[7]))
        }
    }
}

pub use lanes::F16;

#[inline(always)]
fn parts<const C: usize>(v: &[f32; C]) -> &[[f32; 16]] {
    const { assert!(C.is_multiple_of(LANES), "a length that is no multiple of 16 would lose its tail") };
    v.as_chunks::<16>().0
}

#[inline(always)]
fn parts_mut<const C: usize>(v: &mut [f32; C]) -> &mut [[f32; 16]] {
    const { assert!(C.is_multiple_of(LANES), "a length that is no multiple of 16 would lose its tail") };
    v.as_chunks_mut::<16>().0
}

#[inline(always)]
fn parts_of<const C: usize>(v: &[f32; C], c: usize) -> F16 {
    F16::load(&parts(v)[c])
}

const LEAK: f32 = 0.01;

/// Layer norm and leaky ReLU over the units that `on` marks with a one; the others stay silent.
#[derive(Clone, Copy)]
pub struct Units<const C: usize> {
    pub norm: [f32; C],
    pub act: [f32; C],
    pub scale: f32,
}

impl<const C: usize> Units<C> {
    pub const SILENT: Self = Units { norm: [0.0; C], act: [0.0; C], scale: 0.0 };

    #[inline(always)]
    pub fn fire(raw: &[f32; C], on: &[f32; C], n: f32) -> Self {
        let mean = F16::splat(-dot(raw, on) / n);
        let mut u = Self::SILENT;
        let mut square = F16::splat(0.0);
        for c in 0..C / LANES {
            let v = parts_of(raw, c).add(mean).mul(parts_of(on, c));
            square = v.mul_add(v, square);
            v.store(&mut parts_mut(&mut u.norm)[c]);
        }
        u.scale = 1.0 / (square.sum() / n + 1e-4).sqrt();
        let (scale, leak) = (F16::splat(u.scale), F16::splat(LEAK));
        for c in 0..C / LANES {
            let v = parts_of(&u.norm, c).mul(scale);
            v.store(&mut parts_mut(&mut u.norm)[c]);
            v.pick(v, v.mul(leak)).store(&mut parts_mut(&mut u.act)[c]);
        }
        u
    }

    /// Turns a gradient with respect to the activity into one with respect to the raw input.
    #[inline(always)]
    pub fn back(&self, d: &[f32; C], on: &[f32; C], n: f32) -> [f32; C] {
        let mut g = [0.0; C];
        let leak = F16::splat(LEAK);
        let (mut sum, mut along) = (F16::splat(0.0), F16::splat(0.0));
        for c in 0..C / LANES {
            let (d, norm) = (parts_of(d, c).mul(parts_of(on, c)), parts_of(&self.norm, c));
            let v = norm.pick(d, d.mul(leak));
            sum = sum.add(v);
            along = v.mul_add(norm, along);
            v.store(&mut parts_mut(&mut g)[c]);
        }
        let (mean, along, scale) = (F16::splat(-sum.sum() / n), F16::splat(-along.sum() / n), F16::splat(self.scale));
        for c in 0..C / LANES {
            let v = parts_of(&self.norm, c).mul_add(along, parts_of(&g, c).add(mean)).mul(parts_of(on, c));
            v.mul(scale).store(&mut parts_mut(&mut g)[c]);
        }
        g
    }
}

#[inline(always)]
pub fn dot<const C: usize>(a: &[f32; C], b: &[f32; C]) -> f32 {
    let mut acc = F16::splat(0.0);
    for (p, q) in parts(a).iter().zip(parts(b)) {
        acc = F16::load(p).mul_add(F16::load(q), acc);
    }
    acc.sum()
}

/// out += x w for one row of inputs. Four running sums keep the processor's pipelines full.
#[inline(always)]
pub fn times<const R: usize, const C: usize>(x: &[f32; R], w: &[[f32; C]], out: &mut [f32; C]) {
    let w = &w[..R];
    for c in 0..C / LANES {
        let mut acc = [F16::splat(0.0); 4];
        let mut r = 0;
        while r + 4 <= R {
            for l in 0..4 {
                acc[l] = F16::splat(x[r + l]).mul_add(F16::load(&parts(&w[r + l])[c]), acc[l]);
            }
            r += 4;
        }
        while r < R {
            acc[0] = F16::splat(x[r]).mul_add(F16::load(&parts(&w[r])[c]), acc[0]);
            r += 1;
        }
        let total = acc[0].add(acc[1]).add(acc[2].add(acc[3]));
        let o = &mut parts_mut(out)[c];
        F16::load(o).add(total).store(o);
    }
}

/// w += step z, then z = fade z + x grad. Returns the squared length of the new z.
#[inline(always)]
pub fn sweep<const C: usize>(w: &mut [f32; C], z: &mut [f32; C], step: &[f32; C], fade: f32, x: f32, grad: &[f32; C]) -> f32 {
    let (fade, x) = (F16::splat(fade), F16::splat(x));
    let mut size = F16::splat(0.0);
    for c in 0..C / LANES {
        let (pw, pz) = (&mut parts_mut(w)[c], &mut parts_mut(z)[c]);
        let old = F16::load(pz);
        F16::load(&parts(step)[c]).mul_add(old, F16::load(pw)).store(pw);
        let new = fade.mul_add(old, x.mul(F16::load(&parts(grad)[c])));
        new.store(pz);
        size = new.mul_add(new, size);
    }
    size.sum()
}
