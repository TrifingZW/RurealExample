use rureal::prelude::*;

#[uclass(name = "AMyRustType2", base = "/Script/Engine.Actor")]
pub struct AMyRustType2 {
    base: Base<marker::AActor>,
}

impl Default for AMyRustType2 {
    fn default() -> Self {
        Self { base: Base::null() }
    }
}

#[ufunction]
impl AMyRustType2 {
    pub fn ping(&mut self) -> i32 {
        0
    }
}

#[uapi]
impl IActor for AMyRustType2 {
    fn begin_play(&mut self) {
        info!("AMyRustType2 begins play");
    }
}
