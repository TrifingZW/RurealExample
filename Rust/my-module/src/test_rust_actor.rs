use rureal::prelude::*;

#[uclass(name = "ATestRustActor", base = "/Script/Engine.Actor")]
pub struct ATestRustActor {
    base: Base<marker::AActor>,
}

impl Default for ATestRustActor {
    fn default() -> Self {
        Self { base: Base::null() }
    }
}

#[ufunction]
impl ATestRustActor {
    pub fn ping(&mut self) -> i32 {
        0
    }
}

#[uapi]
impl IActor for ATestRustActor {
    fn begin_play(&mut self) {
        info!("ATestRustActor begins play");
    }
}
