use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use std::f64::consts::TAU;

pub struct PixelSampler {
    pub pixel: SmallRng,
    pub lens: SmallRng,
    pub light: SmallRng,
}

fn mix_seed(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

impl PixelSampler {
    pub fn new(seed: u64, pixel: u64) -> PixelSampler {
        let seed = mix_seed(seed ^ mix_seed(pixel));
        PixelSampler {
            pixel: SmallRng::seed_from_u64(mix_seed(seed)),
            lens: SmallRng::seed_from_u64(mix_seed(seed ^ 1)),
            light: SmallRng::seed_from_u64(mix_seed(seed ^ 2)),
        }
    }
}

pub fn jittered_sample(index: u32, grid: u32, rng: &mut SmallRng) -> (f64, f64) {
    (
        ((index % grid) as f64 + rng.gen::<f64>()) / grid as f64,
        ((index / grid) as f64 + rng.gen::<f64>()) / grid as f64,
    )
}

pub fn sample_unit_disk(u: f64, v: f64) -> (f64, f64) {
    let radius = u.sqrt();
    let theta = TAU * v;
    (radius * theta.cos(), radius * theta.sin())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jitter_cells() {
        let mut rng = SmallRng::seed_from_u64(116);
        for i in 0..64 {
            let (x, y) = jittered_sample(i, 8, &mut rng);
            assert_eq!((x * 8.0) as u32, i % 8);
            assert_eq!((y * 8.0) as u32, i / 8);
        }
    }

    #[test]
    fn disk_samples() {
        let mut rng = SmallRng::seed_from_u64(116);
        let mut radius_squared = 0.0;
        let mut mean = (0.0, 0.0);
        for _ in 0..20000 {
            let (x, y) = sample_unit_disk(rng.gen(), rng.gen());
            assert!(x * x + y * y <= 1.0 + 1e-12);
            radius_squared += x * x + y * y;
            mean.0 += x;
            mean.1 += y;
        }
        assert!((radius_squared / 20000.0 - 0.5).abs() < 0.015);
        assert!((mean.0 / 20000.0).abs() < 0.015);
        assert!((mean.1 / 20000.0).abs() < 0.015);
    }

    #[test]
    fn separate_seeds() {
        let mut a = PixelSampler::new(116, 24);
        let mut b = PixelSampler::new(116, 24);
        for _ in 0..10 {
            let _: f64 = a.light.gen();
            assert_eq!(a.pixel.gen::<f64>(), b.pixel.gen::<f64>());
        }
    }
}
