# Distributed Ray Tracing: Soft Shadows, Depth of Field and Motion Blur

Varun Venkatesh · CS 116A Final Project (Project D)

My Rust ray tracer extended with jittered supersampling, a rectangular area light (soft shadows), a thin-lens camera (depth of field) and motion blur.

**Video:** : Linked on Canvas


**Poster:** : finalprojectposter2.pdf

## Build and run

Requires Rust and Cargo.

git clone https://github.com/varun1221/final-project.git
cd final-project
cargo run --release

This renders every image into `renders/` (about 1 minute on a MacBook Pro M3).

To make the bug image `renders/bug_acne.png`: set `const EPS: f32 = 1e-6;` in `src/material.rs`, uncomment the `bug_acne.png` line in `render_final_images()` in `src/main.rs` (comment out the others), run `cargo run --release`, then set `EPS` back to `1e-3`.

## Lectures it builds on

- Lecture 15, Accelerating Ray Tracing I: shadow-ray any-hit query with `t_min` / `t_max`
- Lecture 16, Accelerating Ray Tracing II: timing a release build
- Lecture 17, Image-Based Lighting: averaging random rays, more rays give less noise
- Lecture 18, Particle Systems I: random point on a line or disc

## Where the technique lives

| Technique | File | Function |
|---|---|---|
| Jittered supersampling | `src/render.rs` | `render()` |
| Rectangular area light | `src/material.rs`, `src/scene.rs` | `shade_pixel()`, `Light` |
| Thin-lens camera | `src/camera.rs` | `Camera::new()`, `ray()` |
| Motion blur | `src/moving.rs` | `Moving::hit()` |
| Scenes and final images | `src/main.rs` | `studio_scene()`, `row_scene()`, `render_final_images()` |

## Assets

All scenes are built in code in `src/main.rs`. No third-party assets are used.

## References

1. R. L. Cook, T. Porter, L. Carpenter. "Distributed Ray Tracing." SIGGRAPH '84, *Computer Graphics* 18(3), pp. 137–145, 1984.
2. R. L. Cook. "Stochastic Sampling in Computer Graphics." *ACM Transactions on Graphics* 5(1), pp. 51–72, 1986.
3. M. Pharr, W. Jakob, G. Humphreys. *Physically Based Rendering*, 4th ed. MIT Press, 2023.
