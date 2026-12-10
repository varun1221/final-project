use crate::camera::Camera;
use crate::film::Film;
use crate::material::shade_pixel;                
use crate::scene::Scene;
use glam::Vec3;


// turn a pixel into a 0 to 1 value
// flip y because pixel rows start at the top, but t starts at the bottom
fn pixel_to_uv(x: f32, y: f32, width: u32, height: u32) -> (f32, f32) {
    let s = x / width as f32;
    let t = 1.0 - y / height as f32;
    (s, t)
}

// n x n samples per pixel
pub fn render(scene: &Scene, camera: &Camera, film: &mut Film, n: u32) {
    for y in 0..film.height {
        for x in 0..film.width {
            let mut sum = Vec3::ZERO;

            // one random spot in each subpixel
            for j in 0..n {
                for i in 0..n {
                    let sx = x as f32 + (i as f32 + rand::random::<f32>()) / n as f32;
                    let sy = y as f32 + (j as f32 + rand::random::<f32>()) / n as f32;

                    let (s, t) = pixel_to_uv(sx, sy, film.width, film.height); // pixel to 0-1
                    let ray = camera.ray(s, t);

                    let color = match scene.nearest_hit(&ray) {
                        Some(hit) => shade_pixel(&hit, &ray, scene), 
                        None => scene.background,                   
                    };
                    sum += color;
                }
            }

            let color = sum / (n * n) as f32; // average the samples
            film.set_pixel(x, y, color);
        }
    }
}