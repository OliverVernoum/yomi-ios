//! Our own replacement for the game's fight library: same class and function names, same answers.
//! Written from how the functions are called and from comparing their answers; it holds none of the original code.

mod maths;
mod object;
mod state;

use gdnative::prelude::*;

/// Every number in a fight: 48 whole bits, 16 fraction bits, so all devices agree exactly.
pub type Num = fixed::types::I48F16;

pub fn num(text: &str) -> Num {
    text.parse().unwrap()
}

fn init(handle: InitHandle) {
    handle.add_class::<object::FGObject>();
    handle.add_class::<maths::FixedMath>();
    handle.add_class::<state::NativeMethods>();
}

godot_init!(init);
