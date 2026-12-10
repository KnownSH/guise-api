#![no_std]

use guise::{print, vanilla_model};

#[guise::init]
fn main() {
    print("Hello, world!");
    vanilla_model::player().set_visible(false);
}