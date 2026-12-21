#![no_main]

use std::cell::Cell;

use guise::{math::{HostMath, Vec3}, print, vanilla_model};

#[guise::init]
fn main() {
    print("Hello, land!");
}

thread_local! {
    static TICKS: Cell<f32> = const { Cell::new(0.0) };
}

#[guise::render]
fn tick(partial_ticks: f32) {
    let ticks = TICKS.get() + partial_ticks / 200.0;
    TICKS.set(ticks);

    let scale = Vec3::splat(ticks.host_sin() * 2.0 + 1.0);
    vanilla_model::all().set_group_scale(scale);
}
