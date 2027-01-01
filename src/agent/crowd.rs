//! Who and what is near whom.

/// People or animals sorted by the block of tiles they are in, so that neighbours are found without asking
/// everyone.
#[derive(Clone)]
pub struct Crowd {
    cols: usize,
    rows: usize,
    start: Vec<u32>,
    who: Vec<u32>,
}

const BLOCK: f64 = 8.0;

impl Crowd {
    pub fn new(w: usize, h: usize) -> Self {
        let (cols, rows) = (w.div_ceil(BLOCK as usize), h.div_ceil(BLOCK as usize));
        Crowd { cols, rows, start: vec![0; cols * rows + 1], who: vec![] }
    }

    pub fn sort(&mut self, px: &[f64], py: &[f64], there: impl Fn(usize) -> bool) {
        let cols = self.cols;
        let block = |i: usize| (py[i] / BLOCK) as usize * cols + (px[i] / BLOCK) as usize;
        self.start.fill(0);
        for i in 0..px.len() {
            if there(i) {
                self.start[block(i) + 1] += 1;
            }
        }
        for b in 1..self.start.len() {
            self.start[b] += self.start[b - 1];
        }
        self.who.clear();
        self.who.resize(self.start[self.start.len() - 1] as usize, 0);
        let mut next = self.start.clone();
        for i in 0..px.len() {
            if there(i) {
                let b = block(i);
                self.who[next[b] as usize] = i as u32;
                next[b] += 1;
            }
        }
    }

    /// Calls `f` with everyone who might be within reach of a point, and some who are not.
    #[inline(always)]
    pub fn each(&self, x: f64, y: f64, reach: f64, mut f: impl FnMut(usize)) {
        let low = |v: f64| ((v - reach) / BLOCK).max(0.0) as usize;
        let high = |v: f64, n: usize| (((v + reach) / BLOCK) as usize).min(n - 1);
        for row in low(y)..=high(y, self.rows) {
            let (a, b) = (row * self.cols + low(x), row * self.cols + high(x, self.cols));
            for &i in &self.who[self.start[a] as usize..self.start[b + 1] as usize] {
                f(i as usize);
            }
        }
    }
}
