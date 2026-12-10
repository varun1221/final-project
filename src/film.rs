use glam::Vec3;


pub type Color = Vec3;


pub struct Film {
    pub width: u32,         
    pub height: u32,        
    pub pixels: Vec<Color>, 
}

impl Film {
    pub fn new(width: u32, height: u32) -> Self {
        Self { width, height, pixels: vec![Vec3::ZERO; (width * height) as usize] }
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        self.pixels[(y * self.width + x) as usize] = color;
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        self.pixels[(y * self.width + x) as usize]
    }

    pub fn save(&self, path: &str) {
        let mut img = image::RgbImage::new(self.width, self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let c = self.get_pixel(x, y) * 255.0;
                img.put_pixel(x, y, image::Rgb([c.x as u8, c.y as u8, c.z as u8]));
            }
        }
        img.save(path).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    #[test]
    fn set_and_get_pixel() {
        let mut film = Film::new(10, 10);
        film.set_pixel(3, 4, vec3(1.0, 0.0, 0.0));
        assert_eq!(film.get_pixel(3, 4), vec3(1.0, 0.0, 0.0));
    }

    //set pixels, write to a file, check the image
    #[test]
    fn save_and_check_png() {
        let mut film = Film::new(10, 10);
        film.set_pixel(0, 0, vec3(1.0, 0.0, 0.0));
        film.set_pixel(9, 9, vec3(0.0, 0.0, 1.0));
        film.save("test_film.png");

        let img = image::open("test_film.png").unwrap().to_rgb8();
        assert_eq!(img.get_pixel(0, 0).0, [255, 0, 0]);
        assert_eq!(img.get_pixel(9, 9).0, [0, 0, 255]);
    }
}