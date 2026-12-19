use std::sync::Mutex;

use guise::{
    math::{Vec3, vec3}, print, println, vanilla_model::{self},
};

#[guise::init]
fn main() {
    print("Hello, land!");
    //vanilla_model::all().set_visible(false);
    //vanilla_model::elytra().set_visible(true);
}

static TICKS: Mutex<f32> = Mutex::new(0.0);

#[guise::render]
fn tick(partial_ticks: f32) {
    *TICKS.lock().unwrap() += partial_ticks / 200.0;

    let head = vanilla_model::head();
    head.set_scale(Vec3::splat(TICKS.lock().unwrap().sin() * 2.0 + 1.0));

    let hat = vanilla_model::hat();
    hat.set_scale(Vec3::splat(TICKS.lock().unwrap().sin() * 2.0 + 1.0));
}
