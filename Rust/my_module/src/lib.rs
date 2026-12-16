//! Rureal script module `my_module`.

use rureal::prelude::*;

#[entry]
fn on_load(context: &mut InitContext) {
    context.log_info("my_module online");
}
