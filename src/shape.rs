use crate::material::Material;
use glam::Vec3;

// where a shape is at
pub struct Transform {
    pub translate: Vec3,
    pub rotation: Vec3, 
    pub scale: Vec3,    
}

impl Transform {
    
    pub fn new(translate: Vec3) -> Self {
        Self { translate, rotation: Vec3::ZERO, scale: Vec3::ONE }
    }
}

// everything the shader needs to hit
pub struct Hit {
    pub t: f32,             
    pub p: Vec3,         
    pub n: Vec3,            
    pub material: Material,
}

// every shape has a hit method
pub trait Shape {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32, time: f32) -> Option<Hit>;
}