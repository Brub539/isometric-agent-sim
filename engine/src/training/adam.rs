//! Adam (Kingma & Ba 2015), with the gradient's length held in check.

pub struct Adam {
    mean: Vec<f32>,
    square: Vec<f32>,
    steps: i32,
}

const LONGEST: f32 = 0.5;

impl Adam {
    pub fn new(size: usize) -> Self {
        Adam { mean: vec![0.0; size], square: vec![0.0; size], steps: 0 }
    }

    pub fn step(&mut self, weights: &mut [f32], gradient: &[f32], rate: f32) {
        let length = gradient.iter().map(|g| g * g).sum::<f32>().sqrt();
        if !length.is_finite() {
            return;
        }
        self.steps += 1;
        let shrink = (LONGEST / (length + 1e-6)).min(1.0);
        let (early, late) = (1.0 - 0.9f32.powi(self.steps), 1.0 - 0.999f32.powi(self.steps));
        for (k, w) in weights.iter_mut().enumerate() {
            let g = shrink * gradient[k];
            self.mean[k] += 0.1 * (g - self.mean[k]);
            self.square[k] += 0.001 * (g * g - self.square[k]);
            *w -= rate * (self.mean[k] / early) / ((self.square[k] / late).sqrt() + 1e-5);
        }
    }
}
