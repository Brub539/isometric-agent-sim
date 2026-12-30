//! Chance: L'Ecuyer's combined generator, exact in whole numbers on every machine.

#[derive(Clone, Copy)]
pub struct Rng(pub i64, pub i64);

impl Rng {
    pub fn from_seed(seed: u64) -> Self {
        let mut z = seed;
        let mut next = |m: u64| {
            z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut t = z;
            t = (t ^ (t >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            t = (t ^ (t >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            t ^= t >> 31;
            (1 + t % (m - 1)) as i64
        };
        let a = next(2147483563);
        let b = next(2147483399);
        Rng(a, b)
    }

    #[inline]
    pub fn unit(&mut self) -> f64 {
        self.0 = 40014 * self.0 % 2147483563;
        self.1 = 40692 * self.1 % 2147483399;
        let mut z = self.0 - self.1;
        if z < 1 {
            z += 2147483562;
        }
        z as f64 / 2147483563.0
    }

    #[inline]
    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize
    }

    /// Close to a standard normal: twelve uniforms, using only exact arithmetic.
    pub fn normal(&mut self) -> f64 {
        (0..12).fold(0.0, |t, _| t + self.unit()) - 6.0
    }
}
