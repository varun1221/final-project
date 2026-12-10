use crate::material::Material;
use crate::mesh::PolyMesh;
use glam::Vec3;

// simplified .obj loader,  triangles, vertices, vertex normals
pub fn load_obj(text: &str, material: Material) -> PolyMesh {
    let mut mesh = PolyMesh {                       
        vertices: Vec::new(),
        triangles: Vec::new(),
        normals: Vec::new(),
        normal_indices: Vec::new(),
        material,
    };
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
            Some("v") => {
                let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                mesh.vertices.push(Vec3::new(p[0], p[1], p[2]));
            }
            Some("vn") => {                         
                let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                mesh.normals.push(Vec3::new(p[0], p[1], p[2]));
            }
            Some("f") => {
                let idx: Vec<usize> = w.clone().map(|s| s.split('/').next().unwrap()   
                                           .parse::<usize>().unwrap() - 1)      
                                     .collect();
                let nidx: Vec<usize> = w.map(|s| s.split('/').nth(2).unwrap()      
                                            .parse::<usize>().unwrap() - 1)
                                      .collect();
                mesh.triangles.push([idx[0], idx[1], idx[2]]);
                mesh.normal_indices.push([nidx[0], nidx[1], nidx[2]]);
            }
            _ => {}      
        }
    }
    mesh
}