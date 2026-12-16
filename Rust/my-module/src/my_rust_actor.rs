use rureal::prelude::*;

#[uclass(name = "AMyRustActor", base = "/Script/Engine.Actor")]
pub struct AMyRustActor {
    base: Base<marker::AActor>,
}

impl Default for AMyRustActor {
    fn default() -> Self {
        Self { base: Base::null() }
    }
}

#[ufunction]
impl AMyRustActor {
    pub fn ping(&mut self) -> i32 {
        0
    }
}

#[uapi]
impl IActor for AMyRustActor {
    fn begin_play(&mut self) {
        info!("AMyRustActor begins play");
    }
}
