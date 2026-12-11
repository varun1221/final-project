use crate::film::Color;
use crate::ray::Ray;
use crate::shape::{Hit, Shape};
use glam::Vec3;

// a rectangle light
pub struct Light {
    pub position: Vec3,   // one corner
    pub edge_u: Vec3,     // first side
    pub edge_v: Vec3,     // second side
    pub intensity: Color,
}

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>,
    pub ambient: Color, 
    pub background: Color,
    pub shadow_n: u32,    // n x n shadow rays per area light
}

impl Scene {
    // find the closest shape the ray hits
    pub fn nearest_hit(&self, ray: &Ray) -> Option<Hit> {
        let mut closest_t = f32::INFINITY;
        let mut closest = None;

        for shape in &self.shapes {
            // only count hits closer
            if let Some(hit) = shape.hit(ray.origin, ray.direction, 0.0, closest_t, ray.time) {                closest_t = hit.t;
                closest = Some(hit);
            }
        }

        closest
    }

    // anything hit between t_min and t_max? (this is for shadows)
    pub fn any_hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> bool {
        for shape in &self.shapes {
            if shape.hit(ray.origin, ray.direction, t_min, t_max, ray.time).is_some() {
                return true; // stop at the first hit
            }
        }
        false
    }
}