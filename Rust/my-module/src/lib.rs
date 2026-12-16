//! Rureal script module `my-module`.

use rureal::prelude::*;

#[entry]
fn on_load(context: &mut InitContext) {
    context.log_info("my-module online hot reload2");
}

mod my_rust_type;

mod my_rust_type2;

mod test_rust_actor;

mod my_rust_actor;

mod new_rust_actor;

mod object_ref_probe;

mod reflection_probe;
