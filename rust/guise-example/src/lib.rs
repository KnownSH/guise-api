use std::sync::Mutex;

use guise::{
    print,
    vanilla_model::{self},
};

#[guise::init]
fn main() {
    print("Hello, land!");
    vanilla_model::all().set_visible(false);
    //vanilla_model::get(PartTypes::All).set_visible(false);
}

static TICKS: Mutex<u32> = Mutex::new(0);

#[guise::tick]
fn tick() {
    *TICKS.lock().unwrap() += 1;

    let current_tick = *TICKS.lock().unwrap();
    if current_tick % 10 == 0 {
        //vanilla_model::armor().set_visible(current_tick % 20 == 0);
        //vanilla_model::player().set_visible(current_tick % 20 == 0);
        vanilla_model::left_elytra().set_visible(current_tick % 20 == 0);
        vanilla_model::right_elytra().set_visible(current_tick % 20 != 0);
    }
}
