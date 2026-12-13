use image::RgbImage;

pub struct Texture {
    pixels: RgbImage,
}

impl Texture {
    pub fn load(path: &str) -> Result<Self, String> {
        let pixels = image::open(path)
            .map_err(|e| format!("{path}: {e}"))?
            .into_rgb8();
        if pixels.width() == 0 || pixels.height() == 0 {
            return Err(format!("{path}: empty image"));
        }
        Ok(Self { pixels })
    }

    pub fn sample(&self, u: f64, v: f64) -> [u8; 3] {
        let (width, height) = self.pixels.dimensions();
        let x = u.rem_euclid(1.0) * width as f64 - 0.5;
        let y = (v * height as f64 - 0.5).clamp(0.0, (height - 1) as f64);
        let x0 = x.floor() as i64;
        let y0 = y.floor() as u32;
        let y1 = (y0 + 1).min(height - 1);
        let tx = x - x0 as f64;
        let ty = y - y0 as f64;

        // Wrap horizontally; clamp at the poles.
        let left = x0.rem_euclid(width as i64) as u32;
        let right = (left + 1) % width;
        let a = self.pixels.get_pixel(left, y0).0;
        let b = self.pixels.get_pixel(right, y0).0;
        let c = self.pixels.get_pixel(left, y1).0;
        let d = self.pixels.get_pixel(right, y1).0;
        std::array::from_fn(|i| {
            let top = a[i] as f64 * (1.0 - tx) + b[i] as f64 * tx;
            let bottom = c[i] as f64 * (1.0 - tx) + d[i] as f64 * tx;
            (top * (1.0 - ty) + bottom * ty).round() as u8
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texture_seam() {
        let texture = Texture {
            pixels: RgbImage::from_raw(2, 2, vec![200, 0, 0, 0, 200, 0, 0, 0, 200, 200, 200, 200])
                .unwrap(),
        };
        assert_eq!(texture.sample(0.25, 0.0), [200, 0, 0]);
        assert_eq!(texture.sample(0.25, 1.0), [0, 0, 200]);
        assert_eq!(texture.sample(0.0, 0.0), [100, 100, 0]);
        assert_eq!(texture.sample(1.0, 0.0), [100, 100, 0]);
        assert_eq!(texture.sample(0.5, 0.5), [100, 100, 100]);
    }
}
