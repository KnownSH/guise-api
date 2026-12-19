#![no_std]

extern crate alloc;

mod bindings {
    wit_bindgen::generate!({
        path: "../../wit",
        world: "guise:api/api",
    });
}

pub mod vanilla_model;
pub mod math;
pub use glam;
pub use guise_macros::{init, render, tick};

#[cfg(not(feature = "small-alloc"))]
#[global_allocator]
static ALLOCATOR: talc::wasm::WasmDynamicTalc = talc::wasm::new_wasm_dynamic_allocator();

#[cfg(feature = "small-alloc")]
#[global_allocator]
static ALLOCATOR: lol_alloc::AssumeSingleThreaded<lol_alloc::FreeListAllocator> =
    unsafe { lol_alloc::AssumeSingleThreaded::new(lol_alloc::FreeListAllocator::new()) };

pub fn print(message: &str) {
    bindings::print(message);
}

#[macro_export]
macro_rules! println {
    ($($arguments:tt)*) => {
        $crate::print(&$crate::__private::format(::core::format_args!($($arguments)*)))
    };
}

#[cfg(feature = "no-std")]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    print(&alloc::format!("{info}"));
    core::arch::wasm32::unreachable()
}

#[doc(hidden)]
pub mod __private {
    pub fn format(arguments: core::fmt::Arguments) -> alloc::string::String {
        alloc::fmt::format(arguments)
    }
}
