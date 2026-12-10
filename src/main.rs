mod camera;
mod film;
mod material;

mod plane;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod mesh;
mod obj;

use camera::Camera;
use film::Film;
use glam::{vec3, Vec3};
use material::Material;
use plane::Plane;
use render::render;
use scene::{Light, Scene};
use shape::Shape;
use mesh::PolyMesh;
use obj::load_obj;

// make a material
fn mat(r: f32, g: f32, b: f32, specular: f32, shininess: f32) -> Material {
    Material {
        diffuse: vec3(r, g, b),
        specular: vec3(specular, specular, specular),
        shininess,
    }
}

// gray ground plane at y = 0
fn floor(gray: f32) -> Box<dyn Shape> {
    Box::new(Plane::new(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), mat(gray, gray, gray, 0.0, 1.0)))
}

fn save_image(scene: &Scene, eye: Vec3, target: Vec3, path: &str, n: u32) {
    let mut film = Film::new(1024, 768);
    let cam = Camera::new(eye, target, Vec3::Y, 60.0, film.aspect());
    render(scene, &cam, &mut film, n);
    film.save(path);
    println!("saved {path}");
}

// square pyramid from lecture 11
fn pyramid(m: Material) -> PolyMesh {
    PolyMesh {
        vertices: vec![
            vec3(-1.0, 0.0,  1.0), 
            vec3( 1.0, 0.0,  1.0), 
            vec3( 1.0, 0.0, -1.0), 
            vec3(-1.0, 0.0, -1.0),
            vec3( 0.0, 1.5,  0.0),
        ],
        triangles: vec![
            [0, 3, 2], [0, 2, 1],  //base
            [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4], // sides
        ],
        normals: vec![],
        normal_indices: vec![],
        material: m,
    }
}

// render scene from 3 camera angles
fn render_blender_scene() {
    // read each .obj file
    let vase_text = std::fs::read_to_string("images/vase.obj").unwrap();
    let table_text = std::fs::read_to_string("images/table.obj").unwrap();
    let backdrop_text = std::fs::read_to_string("images/backdrop.obj").unwrap();

    // turn each one into a mesh with its own material
    let vase = load_obj(&vase_text, mat(0.18, 0.36, 0.72, 0.6, 55.0));         // blue
    let table = load_obj(&table_text, mat(0.55, 0.38, 0.24, 0.1, 9.0));        // brown
    let backdrop = load_obj(&backdrop_text, mat(0.62, 0.61, 0.6, 0.0, 1.0));   // gray

    //3 meshes and 3 lights
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(vase), Box::new(table), Box::new(backdrop)];
    let mut scene = Scene {
        shapes,
        lights: vec![
            Light { position: vec3( 2.45, 5.1, 3.65), edge_u: vec3(1.5, 0.0, 0.0), edge_v: vec3(0.0, 0.0, 1.5), intensity: vec3(0.6, 0.6, 0.6) },    // main (area)
            Light { position: vec3(-4.3, 2.8, 3.1), edge_u: Vec3::ZERO, edge_v: Vec3::ZERO, intensity: vec3(0.25, 0.25, 0.3) },  // fill
            Light { position: vec3( 0.4, 6.3, 1.2), edge_u: Vec3::ZERO, edge_v: Vec3::ZERO, intensity: vec3(0.2, 0.2, 0.2) },    // top
        ],
        ambient: vec3(0.07, 0.07, 0.07),
        background: vec3(0.1, 0.1, 0.12),
        shadow_n: 1,
    };

    // every camera looks at the vase
    let target = vec3(0.0, 1.5, 0.0);

    //testing
    let eye = vec3(0.0, 2.2, 5.5);
    scene.shadow_n = 4;
    save_image(&scene, eye, target, "renders/testing.png", 2);
}

fn main() {
    render_blender_scene();
}

