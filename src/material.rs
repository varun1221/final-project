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
        // point lights only need 1 shadow ray
        let m_n = if light.edge_u == Vec3::ZERO { 1 } else { scene.shadow_n };
        let mut light_sum = Vec3::ZERO;

        // one random spot in each cell of the light
        for j in 0..m_n {
            for i in 0..m_n {
                let a = (i as f32 + rand::random::<f32>()) / m_n as f32;
                let b = (j as f32 + rand::random::<f32>()) / m_n as f32;
                let point = light.position + light.edge_u * a + light.edge_v * b;

                let to_light = point - hit.p;     
                let t_light = to_light.length();           //distance to the light
                let l = to_light / t_light;                

                // shadow teest
                let mut shadow_ray = Ray::new(hit.p, l);
                shadow_ray.time = ray.time; // same moment as the camera ray
                if scene.any_hit(&shadow_ray, EPS, t_light) {
                    continue;
                }
                let h = (v + l).normalize(); 

                // diffuse (lambert)
                light_sum += m.diffuse * light.intensity * n.dot(l).max(0.0);

                // specular (blinn-phong highlight)
                light_sum += m.specular * light.intensity * n.dot(h).max(0.0).powf(m.shininess);
            }
        }
        // average the shadow rays
        color += light_sum / (m_n * m_n) as f32;
    }

    // keeps color between 0 and 1
    color.clamp(Vec3::ZERO, Vec3::ONE)
}