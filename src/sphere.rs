use crate::material::Material;                    
use crate::shape::{Hit, Shape, Transform};        
use glam::Vec3;

pub struct Sphere {
    pub transform: Transform,                 
    pub r: f32,
    pub material: Material,                       
}

impl Sphere {
    pub fn new(c: Vec3, r: f32, material: Material) -> Self {    
        Self { transform: Transform::new(c), r, material }        
    }
}

impl Shape for Sphere {                       
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32, time: f32) -> Option<Hit> {   
        let center = self.transform.translate;    
        let ec = e - center;                      //nolonger self.c
        let a = d.dot(d);
        let b = 2.0 * d.dot(ec);
        let c = ec.dot(ec) - self.r * self.r;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 { return None; }
        let sq = disc.sqrt();

        let mut t = (-b - sq) / (2.0 * a);
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a);
            if t < t_min || t > t_max { return None; }
        }
        let p = e + t * d;
        Some(Hit { t, p, n: (p - center) / self.r, material: self.material })   
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    fn sphere() -> Sphere {
        let red = Material { diffuse: vec3(1.0, 0.0, 0.0), specular: vec3(0.0, 0.0, 0.0), shininess: 1.0 }; //new test
        Sphere::new(vec3(0.0, 0.0, -5.0), 1.0, red)                                                         
    }

    // ray from origin straight down -z which hits the front of the sphere at z = -4
    #[test]
    fn hit_gives_correct_point() {
        let hit = sphere().hit(vec3(0.0, 0.0, 0.0), vec3(0.0, 0.0, -1.0), 0.0, f32::INFINITY).unwrap();
        assert_eq!(hit.t, 4.0);
        assert_eq!(hit.p, vec3(0.0, 0.0, -4.0));
    }

    // ray pointing up never touches the sphere
    #[test]
    fn miss_returns_none() {
        let hit = sphere().hit(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), 0.0, f32::INFINITY);
        assert!(hit.is_none());
    }
}