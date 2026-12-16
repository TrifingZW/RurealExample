use rureal::prelude::*;

#[uclass(name = "AMyRustType", base = "/Script/Engine.Actor")]
pub struct AMyRustType {
    base: Base<marker::AActor>,
}

impl Default for AMyRustType {
    fn default() -> Self {
        Self { base: Base::null() }
    }
}

#[ufunction]
impl AMyRustType {
    pub fn ping(&mut self) -> i32 {
        0
    }
}

#[uapi]
impl IActor for AMyRustType {
    fn begin_play(&mut self) {
        info!("AMyRustType begins play");
    }
}
