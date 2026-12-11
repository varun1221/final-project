mod camera;
mod film;
mod material;
mod moving;
mod plane;
mod ray;
mod render;
mod scene;
mod shape;
mod sphere;
mod mesh;
mod obj;

use moving::Moving;
use sphere::Sphere;
use plane::Plane;
use camera::Camera;
use film::Film;
use glam::{vec3, Vec3};
use material::Material;
use render::render;
use scene::{Light, Scene};
use shape::Shape;

// make a material
fn mat(r: f32, g: f32, b: f32, specular: f32, shininess: f32) -> Material {
    Material {
        diffuse: vec3(r, g, b),
        specular: vec3(specular, specular, specular),
        shininess,
    }
}

// square light centered at c
fn area_light(c: Vec3, size: f32, power: f32) -> Light {
    let half = size * 0.5;
    Light {
        position: vec3(c.x - half, c.y, c.z - half), // corner
        edge_u: vec3(size, 0.0, 0.0),
        edge_v: vec3(0.0, 0.0, size),
        intensity: vec3(power, power, power),
    }
}

// render a scene from one camera, save it
fn save_image(scene: &Scene, eye: Vec3, target: Vec3, path: &str, n: u32, aperture: f32, focus: f32) {
    let start = std::time::Instant::now(); // time the render
    let mut film = Film::new(1024, 768);
    let cam = Camera::new(eye, target, Vec3::Y, 60.0, film.aspect(), aperture, focus);
    render(scene, &cam, &mut film, n);
    film.save(path);
    println!("saved {path} in {:.1?}", start.elapsed());
}

// spheres on a floor in front of a wall (like the handout's left image)
// light_size 0 = point light, ball_speed 0 = blue ball stays still
fn studio_scene(light_size: f32, ball_speed: f32) -> Scene {
    let blue_ball = Sphere::new(vec3(1.0, 0.3, 1.2), 0.3, mat(0.2, 0.4, 0.9, 0.5, 40.0));

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Plane::new(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), mat(0.85, 0.82, 0.78, 0.0, 1.0))),  // floor
        Box::new(Plane::new(vec3(0.0, 0.0, -3.0), vec3(0.0, 0.0, 1.0), mat(0.8, 0.8, 0.82, 0.0, 1.0))),   // back wall
        Box::new(Sphere::new(vec3(-1.8, 0.7, 0.0), 0.7, mat(0.9, 0.35, 0.1, 0.5, 40.0))),   // orange
        Box::new(Sphere::new(vec3( 0.0, 0.9, -0.8), 0.9, mat(0.1, 0.5, 0.55, 0.6, 60.0))),  // teal
        Box::new(Sphere::new(vec3( 1.9, 0.75, -0.4), 0.75, mat(0.3, 0.7, 0.2, 0.5, 40.0))), // green
        Box::new(Sphere::new(vec3(-0.9, 0.35, -1.6), 0.35, mat(0.95, 0.85, 0.2, 0.5, 40.0))), // yellow
        Box::new(Sphere::new(vec3( 0.1, 0.3, 1.3), 0.3, mat(0.85, 0.2, 0.6, 0.5, 40.0))),   // pink
        Box::new(Moving { shape: Box::new(blue_ball), velocity: vec3(ball_speed, 0.0, 0.0) }), // blue (moves)
    ];

    Scene {
        shapes,
        lights: vec![
            area_light(vec3(-2.0, 5.0, 3.0), light_size, 0.8), // main
            area_light(vec3( 4.0, 3.0, 4.0), 0.0, 0.2),        // fill (point)
        ],
        ambient: vec3(0.1, 0.1, 0.1),
        background: vec3(0.45, 0.55, 0.7),
        shadow_n: 4,
    }
}

// a row of colored spheres going back (like the handout's right image)
fn row_scene() -> Scene {
    let colors = [
        vec3(0.9, 0.15, 0.1),  // red
        vec3(0.95, 0.55, 0.1), // orange
        vec3(0.95, 0.85, 0.2), // yellow
        vec3(0.3, 0.75, 0.2),  // green
        vec3(0.1, 0.7, 0.7),   // cyan
        vec3(0.2, 0.35, 0.9),  // blue
        vec3(0.6, 0.25, 0.85), // purple
    ];

    let mut shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Plane::new(vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0), mat(0.85, 0.82, 0.78, 0.0, 1.0))), // floor
    ];

    // one sphere every 1.5 units going back
    for i in 0..colors.len() {
        let z = 1.5 - 1.5 * i as f32;
        let c = colors[i];
        shapes.push(Box::new(Sphere::new(vec3(0.0, 0.5, z), 0.5, mat(c.x, c.y, c.z, 0.5, 40.0))));
    }

    Scene {
        shapes,
        lights: vec![
            area_light(vec3(3.0, 5.0, 3.0), 2.0, 0.8),   // main
            area_light(vec3(-4.0, 3.0, 2.0), 0.0, 0.2),  // fill (point)
        ],
        ambient: vec3(0.1, 0.1, 0.1),
        background: vec3(0.45, 0.55, 0.7),
        shadow_n: 4,
    }
}

// every image the handout asks for
fn render_final_images() {
    // studio camera
    let eye = vec3(0.0, 2.0, 7.0);
    let target = vec3(0.0, 0.6, 0.0);
    let focus = (target - eye).length();

    let plain = studio_scene(0.0, 0.0);   // point light, still ball
    let moving = studio_scene(2.0, 0.8);  // area light, moving ball

    // 1. before: base renderer
    save_image(&plain, eye, target, "renders/base.png", 1, 0.0, focus);

    // 2-3. noise strip: few vs many shadow rays
    let mut strip = studio_scene(2.0, 0.0);
    strip.shadow_n = 1;
    save_image(&strip, eye, target, "renders/shadow_1.png", 2, 0.0, focus);  // 1 shadow ray
    strip.shadow_n = 8;
    save_image(&strip, eye, target, "renders/shadow_64.png", 2, 0.0, focus); // 64 shadow rays

    // 4-5. focus plane moves: row of spheres, near vs far
    let row = row_scene();
    let row_eye = vec3(1.0, 1.0, 4.5);
    let row_target = vec3(0.0, 0.5, -3.0);
    let focus_near = (vec3(0.0, 0.5, 0.0) - row_eye).length();  // 2nd sphere (orange)
    let focus_far = (vec3(0.0, 0.5, -7.5) - row_eye).length();  // last sphere (purple)
    save_image(&row, row_eye, row_target, "renders/nearfocus.png", 4, 0.3, focus_near);
    save_image(&row, row_eye, row_target, "renders/farfocus.png", 4, 0.3, focus_far);

    // 6. after: hero, everything on
    save_image(&moving, eye, target, "renders/hero.png", 8, 0.2, focus);

    // 7. bug: set EPS = 1e-6 in material.rs, comment out 1-6, uncomment this, run, then set EPS back to 1e-3
    // save_image(&plain, eye, target, "renders/bug_acne.png", 1, 0.0, focus);
    save_image(&moving, eye, target, "renders/motion_on.png", 4, 0.0, focus);
}

fn main() {
    render_final_images();
}