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

// render a scene from one camera and save it
fn save_image(scene: &Scene, eye: Vec3, target: Vec3, path: &str) {
    let mut film = Film::new(1024, 768);
    let cam = Camera::new(eye, target, Vec3::Y, 60.0, film.aspect());
    render(scene, &cam, &mut film);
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


// the 4 triangles standing up and facing the camera
// normals tilt outward so the flat triangles shade smoothly
fn four_triangles(offset: Vec3, m: Material) -> PolyMesh {
    let mut vertices = vec![
        vec3(0.0, 0.0, 0.0),
        vec3(2.0, 0.0, 0.0),
        vec3(4.0, 0.0, 0.0),
        vec3(1.0, 1.8, 0.0),
        vec3(3.0, 1.8, 0.0),
        vec3(2.0, 3.6, 0.0),
    ];
    for i in 0..vertices.len() {
        vertices[i] = vertices[i] + offset;
    }

    // one normal per vertex, tilted away from the middle
    let normals = vec![
        vec3(-0.5, -0.35, 0.8),
        vec3( 0.0, -0.45, 0.9),
        vec3( 0.5, -0.35, 0.8),
        vec3(-0.45, 0.2, 0.87),
        vec3( 0.45, 0.2, 0.87),
        vec3( 0.0,  0.5, 0.87),
    ];

    let triangles = vec![[0, 1, 3], [1, 4, 3], [1, 2, 4], [3, 4, 5]];

    // each vertex uses its own normal, so normal_indices = triangles
    PolyMesh { vertices, normal_indices: triangles.clone(), triangles, normals, material: m }
}


// hardcoded meshes, a pyramid (hard edges) and 4 triangles with smooth edges
fn render_mesh_tests() {
    let sky = vec3(0.42, 0.52, 0.68);
    let ambient = vec3(0.07, 0.07, 0.07);

    //pyramid with hard edges
    let shapes: Vec<Box<dyn Shape>> = vec![
        floor(0.58),
        Box::new(pyramid(mat(0.82, 0.47, 0.22, 0.3, 22.0))),
    ];
    let scene = Scene {
        shapes,
        lights: vec![
            Light { position: vec3( 4.3, 6.4, 2.8), intensity: vec3(0.75, 0.75, 0.75) }, // main
            Light { position: vec3(-5.2, 3.7, 1.9), intensity: vec3(0.28, 0.28, 0.28) }, // fill
        ],
        ambient,
        background: sky,
    };
    save_image(&scene, vec3(2.7, 2.3, 4.6), vec3(0.1, 0.55, 0.0), "pyramid.png");

    //4 connected triangles with smooth edges
    let blue = mat(0.22, 0.43, 0.78, 0.55, 38.0);
    let shapes: Vec<Box<dyn Shape>> = vec![
        floor(0.58),
        Box::new(four_triangles(vec3(-2.0, 0.0, 0.0), blue)),
    ];
    let scene = Scene {
        shapes,
        lights: vec![
            Light { position: vec3(-2.8, 4.6, 6.3), intensity: vec3(0.8, 0.8, 0.8) },    // main
            Light { position: vec3( 5.1, 2.4, 4.2), intensity: vec3(0.25, 0.25, 0.25) }, // fill
        ],
        ambient,
        background: sky, 
    };
    save_image(&scene, vec3(0.2, 1.9, 5.4), vec3(0.0, 1.6, 0.0), "smooth_triangles.png");
}

    // read a public domain .obj file and render it
fn render_obj_model() {
    //read the obj fil into text, then Polymesh
    let text = std::fs::read_to_string("model.obj").unwrap();
    let model = load_obj(&text, mat(0.74, 0.58, 0.43, 0.4, 28.0));

    // scene is floor and model
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Plane::new(vec3(0.0, -0.5, 0.0), vec3(0.0, 1.0, 0.0), mat(0.58, 0.58, 0.58, 0.0, 1.0))), // floor under spot
        Box::new(model),
    ];
    let scene = Scene {
        shapes,
        lights: vec![
            Light { position: vec3( 4.1, 6.2, 5.3), intensity: vec3(0.75, 0.75, 0.75) }, // main
            Light { position: vec3(-5.4, 3.8, 2.6), intensity: vec3(0.28, 0.28, 0.28) }, // fill
        ],
        ambient: vec3(0.07, 0.07, 0.07),
        background: vec3(0.42, 0.52, 0.68),
    };
    // camera in front and above the model
    save_image(&scene, vec3(1.3, 1.9, 4.7), vec3(0.0, 0.6, 0.0), "obj_model.png");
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
    let scene = Scene {
        shapes,
        lights: vec![
            Light { position: vec3( 3.2, 5.1, 4.4), intensity: vec3(0.6, 0.6, 0.6) },    // main
            Light { position: vec3(-4.3, 2.8, 3.1), intensity: vec3(0.25, 0.25, 0.3) },  // fill
            Light { position: vec3( 0.4, 6.3, 1.2), intensity: vec3(0.2, 0.2, 0.2) },    // top
        ],
        ambient: vec3(0.07, 0.07, 0.07),
        background: vec3(0.1, 0.1, 0.12),
    };

    // every camera looks at the vase
    let target = vec3(0.0, 1.5, 0.0);

    // 3 camera angles
    save_image(&scene, vec3( 0.0, 2.2, 5.5), target, "scene_front.png"); // front
    save_image(&scene, vec3(-3.8, 2.6, 4.2), target, "scene_left.png");  // front left
    save_image(&scene, vec3( 3.9, 1.9, 4.4), target, "scene_right.png"); // front right
}

fn main() {
    render_blender_scene();
}

