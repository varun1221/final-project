use crate::shape::{Hit, Shape};
use glam::Vec3;

// a shape that moves while the shutter is open
pub struct Moving {
    pub shape: Box<dyn Shape>,
    pub velocity: Vec3, // how far it mov time 0 to 1
}

impl Shape for Moving {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32, time: f32) -> Option<Hit> {
        // move the ray back instead of moving the shape
        let offset = self.velocity * time;
        if let Some(mut hit) = self.shape.hit(e - offset, d, t_min, t_max, time) {
            hit.p = hit.p + offset; // back to where the shape really is
            Some(hit)
        } else {
            None
        }
    }
}