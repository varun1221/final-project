use crate::material::Material;
use glam::Vec3;
use crate::shape::Shape;
use crate::shape::Hit;

    //triangle mesh
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,         // vertex table
    pub triangles: Vec<[usize; 3]>,  // index table
    pub normals: Vec<Vec3>,          // vertex normals
    pub normal_indices: Vec<[usize; 3]>, // three normal indices per triangle
    pub material: Material,
}

impl PolyMesh {
    // the points of triangle
    pub fn corners(&self, t: usize) -> [Vec3; 3] {
        let [i, j, k] = self.triangles[t];
        [self.vertices[i], self.vertices[j], self.vertices[k]]
    }

    //the vertex normals of triangle
    pub fn corner_normals(&self, t: usize) -> [Vec3; 3] {
        let [i, j, k] = self.normal_indices[t];
        [self.normals[i], self.normals[j], self.normals[k]]
    }

    //flat normal of triangle
    pub fn face_normal(&self, t: usize) -> Vec3 {
        let [a, b, c] = self.corners(t);
        (b - a).cross(c - a).normalize()
    }

    //smooth normal, the weighted average of normals
    pub fn shading_normal(&self, t: usize, beta: f32, gamma: f32) -> Vec3 {
        if self.normals.is_empty() {
            return self.face_normal(t); // flat shading since no vertex normals
        }
        let [na, nb, nc] = self.corner_normals(t);
        let alpha = 1.0 - beta - gamma;
        let n = alpha * na + beta * nb + gamma * nc;
        n.normalize()
    }
}

//ray e + t d against triangle (a, b, c) -> (t, beta, gamma) of the hit
pub fn hit_triangle(a: Vec3, b: Vec3, c: Vec3, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<(f32, f32, f32)> {
    let e1 = b - a; // the two edge vectors
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p); // = the determinant of the 3x3 system
    if det.abs() < 1e-8 { return None; } // ray parallel to the plane
    let inv = 1.0 / det;
    let s = e - a;
    let beta = s.dot(p) * inv; // Cramer's rule
    if beta < 0.0 || beta > 1.0 { return None; }
    let q = s.cross(e1);
    let gamma = d.dot(q) * inv; 
    if gamma < 0.0 || beta + gamma > 1.0 { return None; }
    let t = e2.dot(q) * inv;
    if t < t_min || t > t_max { return None; }
    Some((t, beta, gamma))
}

// hits the whole mesh
impl Shape for PolyMesh {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut best = None; // (t, beta, gamma, triangle) of the nearest hit
        let mut closest = t_max;

        // linear search: test every triangle, keep the nearest
        for tri in 0..self.triangles.len() {
            let [a, b, c] = self.corners(tri);
            if let Some((th, beta, gamma)) = hit_triangle(a, b, c, e, d, t_min, closest) {
                closest = th; // only nearer hits from now on
                best = Some((th, beta, gamma, tri));
            }
        }

        // if a triangle was hit, unpack the nearest one and build the Hit
        if let Some((th, beta, gamma, tri)) = best {
            let mut n = self.shading_normal(tri, beta, gamma);
            if n.dot(d) > 0.0 {
                n = -n; // so itfaces the ray
            }
            return Some(Hit { t: th, p: e + th * d, n, material: self.material });
        }
        None // missed triangle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    
    fn slide_mesh() -> PolyMesh {
        let gray = Material { diffuse: vec3(0.5, 0.5, 0.5), specular: vec3(0.0, 0.0, 0.0), shininess: 1.0 };
        PolyMesh {
            vertices: vec![
                vec3(0.0, 0.0, 0.0), 
                vec3(2.0, 0.0, 0.0), 
                vec3(4.0, 0.0, 0.0), 
                vec3(1.0, 1.8, 0.0), 
                vec3(3.0, 1.8, 0.0), 
                vec3(2.0, 3.6, 0.0), 
            ],
            triangles: vec![[0, 1, 3], [1, 4, 3], [1, 2, 4], [3, 4, 5]],
            normals: vec![vec3(0.0, 0.0, 1.0)], 
            normal_indices: vec![[0, 0, 0], [0, 0, 0], [0, 0, 0], [0, 0, 0]],
            material: gray,
        }
    }

    #[test]
    fn corners_of_triangle_1() {
        let [a, b, c] = slide_mesh().corners(1);
        assert_eq!(a, vec3(2.0, 0.0, 0.0));
        assert_eq!(b, vec3(3.0, 1.8, 0.0));
        assert_eq!(c, vec3(1.0, 1.8, 0.0));
    }

    #[test]
    fn loop_over_triangles() {
        let mesh = slide_mesh();
        for t in 0..mesh.triangles.len() {
            let [na, nb, nc] = mesh.corner_normals(t);
            assert_eq!(na, vec3(0.0, 0.0, 1.0));
            assert_eq!(nb, vec3(0.0, 0.0, 1.0));
            assert_eq!(nc, vec3(0.0, 0.0, 1.0));
        }
    }

    #[test]
    fn mesh_hit_gives_correct_point() {
        let hit = slide_mesh().hit(vec3(2.0, 1.0, 5.0), vec3(0.0, 0.0, -1.0), 0.0, f32::INFINITY).unwrap();
        assert_eq!(hit.t, 5.0);
        assert_eq!(hit.p, vec3(2.0, 1.0, 0.0));
    }

    #[test]
    fn mesh_miss_returns_none() {
        let hit = slide_mesh().hit(vec3(10.0, 10.0, 5.0), vec3(0.0, 0.0, -1.0), 0.0, f32::INFINITY);
        assert!(hit.is_none());
    }
}