use rureal::prelude::*;

/// 用于验证世界子系统生命周期的 Rust 脚本类。
#[uclass(
    name = "UProbeWorldSubsystem",
    base = "/Script/Rureal.RurealWorldSubsystem"
)]
pub struct UProbeWorldSubsystem {
    base: Base<marker::UWorldSubsystem>,
}

impl Default for UProbeWorldSubsystem {
    fn default() -> Self {
        Self { base: Base::null() }
    }
}

#[uapi]
impl IWorldSubsystem for UProbeWorldSubsystem {
    fn initialize(&mut self) {
        info!("UProbeWorldSubsystem initialize");
    }

    fn world_begin_play(&mut self) {
        info!("UProbeWorldSubsystem world_begin_play");
    }

    fn deinitialize(&mut self) {
        info!("UProbeWorldSubsystem deinitialize");
    }
}
