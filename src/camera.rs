use glam::Vec3;
use crate::ray::Ray;
use std::f32::consts::TAU;


pub struct Camera {
    origin: Vec3, 
    u: Vec3,      
    v: Vec3,      
    w: Vec3,      
    lower_left: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
    lens_radius: f32,
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32, aperture: f32, focus_dist: f32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        let viewport_h = 2.0 * h;              
        let viewport_w = aspect * viewport_h;  

        let w = (eye - target).normalize();
        let u = up.cross(w).normalize();
        let v = w.cross(u);

        let horizontal = focus_dist * viewport_w * u;
        let vertical = focus_dist * viewport_h * v;
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - focus_dist * w;

        let lens_radius = aperture * 0.5;

        Self { origin: eye, u, v, w, lower_left, horizontal, vertical, lens_radius}
    }

    pub fn ray(&self, s: f32, t: f32) -> Ray {
        // random point on the lens (disk)
        let r = self.lens_radius * rand::random::<f32>().sqrt();
        let angle = TAU * rand::random::<f32>();
        let offset = self.u * (r * angle.cos()) + self.v * (r * angle.sin());

        // start on the lens, aim at the point on the focus plane
        let start = self.origin + offset;
        let p = self.lower_left + s * self.horizontal + t * self.vertical;
        let mut ray = Ray::new(start, p - start);
        ray.time = rand::random::<f32>(); // random time in the shutter
        ray
    }
}
