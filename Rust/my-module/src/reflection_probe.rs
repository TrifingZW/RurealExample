use rureal::prelude::*;

/// Blueprint 可编辑的示例枚举。
#[uenum(name = "EActorMode", path = "/Script/RurealGenerated.EActorMode")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EActorMode {
    #[default]
    Idle,
    Listening,
    Completed,
}

/// Blueprint 可编辑、可按值传递的示例结构体。
#[ustruct(name = "FProbeStats", path = "/Script/RurealGenerated.FProbeStats")]
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FProbeStats {
    #[uproperty(
        edit,
        blueprint_read_write,
        meta(Category = "Rureal Example", DisplayName = "Counter")
    )]
    pub counter: i32,

    #[uproperty(
        edit,
        blueprint_read_write,
        meta(Category = "Rureal Example", DisplayName = "Threshold")
    )]
    pub threshold: f32,
}

// SAFETY: `#[repr(C)]` 仅包含原生 i32/f32 字段，无隐式填充或所有权状态，与引擎注册布局一致。
unsafe impl rureal::core::script::structure::ScriptStructBlittable for FProbeStats {}

/// 由 Rust 广播、也可由 Blueprint 触发的示例多播委托。
#[udelegate(name = "FProbeSignal", path = "/Script/RurealGenerated.FProbeSignal")]
pub trait FProbeSignal {
    fn on_probe_signal(&mut self, value: i32);
}
