use image::{ImageFormat, ImageResult, Rgb, RgbImage};

pub struct Film {
    pixels: RgbImage,
}
impl Film {
    pub fn new(width: u32, height: u32) -> Film {
        Film {
            pixels: RgbImage::new(width, height),
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: [u8; 3]) {
        self.pixels.put_pixel(x, y, Rgb(color));
    }

    #[cfg(test)]
    pub fn get_pixel(&self, x: u32, y: u32) -> [u8; 3] {
        self.pixels.get_pixel(x, y).0
    }
    pub fn save_png(&self, path: &str) -> ImageResult<()> {
        self.pixels.save_with_format(path, ImageFormat::Png)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_and_png() {
        let mut film = Film::new(2, 2);
        film.set_pixel(0, 0, [255, 0, 0]);
        film.set_pixel(1, 1, [0, 255, 0]);
        assert_eq!(film.get_pixel(0, 0), [255, 0, 0]);
        assert_eq!(film.get_pixel(1, 1), [0, 255, 0]);
        assert_eq!(film.get_pixel(1, 0), [0, 0, 0]);

        let path = "film_test.png";
        film.save_png(path).unwrap();
        let saved = image::open(path).unwrap().to_rgb8();
        std::fs::remove_file(path).unwrap();

        assert_eq!(saved.dimensions(), (2, 2));
        assert_eq!(saved.get_pixel(0, 0).0, film.get_pixel(0, 0));
        assert_eq!(saved.get_pixel(1, 1).0, film.get_pixel(1, 1));
        assert_eq!(saved.get_pixel(1, 0).0, [0, 0, 0]);
    }
}
