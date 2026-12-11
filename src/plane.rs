use crate::material::Material;
use crate::shape::{Hit, Shape, Transform};
use glam::Vec3;

pub struct Plane {
    pub transform: Transform, // a point on the plane
    pub n: Vec3,              
    pub material: Material,
}

impl Plane {
    pub fn new(a: Vec3, n: Vec3, material: Material) -> Self {
        Self { transform: Transform::new(a), n, material }
    }
}

impl Shape for Plane {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32, time: f32) -> Option<Hit> {
        let a = self.transform.translate; // point on the plane
        let denom = d.dot(self.n);
        if denom.abs() < 1e-6 { return None; } // parallel

        let t = (a - e).dot(self.n) / denom;
        if t < t_min || t > t_max { return None; } 

        let n = if denom < 0.0 { self.n } else { -self.n }; 
        Some(Hit { t, p: e + t * d, n, material: self.material })
    }
}
