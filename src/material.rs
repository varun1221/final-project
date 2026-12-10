use crate::film::Color;
use crate::ray::Ray;
use crate::scene::Scene;
use crate::shape::Hit;
use glam::Vec3;

const EPS: f32 = 1e-3; // shadow rays a little off the surface

// how a surface looks
#[derive(Clone, Copy)]
pub struct Material {
    pub diffuse: Color,  // surface color
    pub specular: Color, // highlight color
    pub shininess: f32,  // phong power
}

// Blinn-Phong shading with shadows
pub fn shade_pixel(hit: &Hit, ray: &Ray, scene: &Scene) -> Color {
    let m = hit.material;
    let n = hit.n;
    let v = -ray.direction.normalize(); // towardeye

    // start with ambient (ka = kd)
    let mut color = m.diffuse * scene.ambient;

    for light in &scene.lights {
        let to_light = light.position - hit.p;     
        let t_light = to_light.length();           //distance to the light
        let l = to_light / t_light;                

        // shadow teest
        let shadow_ray = Ray::new(hit.p, l);
        if scene.any_hit(&shadow_ray, EPS, t_light) {
            continue;
        }

        let h = (v + l).normalize(); 

        // diffuse (lambert)
        color += m.diffuse * light.intensity * n.dot(l).max(0.0);

        // specular (blinn-phong highlight)
        color += m.specular * light.intensity * n.dot(h).max(0.0).powf(m.shininess);
    }

    // keeps color between 0 and 1
    color.clamp(Vec3::ZERO, Vec3::ONE)
}