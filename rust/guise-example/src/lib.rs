#![no_main]

use std::cell::Cell;

use guise::{math::{Vec3, noise, vec3}, print, vanilla_model};

thread_local! {
    static TIME: Cell<f32> = const { Cell::new(0.0) };
}

#[guise::init]
fn main() {
    print("Hello, land!");
}

#[guise::render]
fn tick(_partial_ticks: f32) {
    let time = TIME.get() + 0.01;
    TIME.set(time);

    let sway = Vec3::new(
        noise::perlin(vec3(time, 0.0, 0.0), 2) * 30.0,
        noise::simplex(vec3(time, 10.0, 0.0), 3) * 30.0,
        time.sin() * 10.0,
    );
    vanilla_model::all().set_offset_rot(sway);
}
