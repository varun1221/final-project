use crate::camera::Camera;
use crate::film::Film;
use crate::material::shade_pixel;                
use crate::scene::Scene;

// turn a pixel into a 0 to 1 value
// flip y because pixel rows start at the top, but t starts at the bottom
fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    let s = x as f32 / width as f32;
    let t = 1.0 - y as f32 / height as f32;
    (s, t)
}

pub fn render(scene: &Scene, camera: &Camera, film: &mut Film) {
    for y in 0..film.height {
        for x in 0..film.width {
            let (s, t) = pixel_to_uv(x, y, film.width, film.height); // pixel to 0-1
            let ray = camera.ray(s, t);

            let color = match scene.nearest_hit(&ray) {
                Some(hit) => shade_pixel(&hit, &ray, scene), 
                None => scene.background,                   
            };

            film.set_pixel(x, y, color);
        }
    }
}