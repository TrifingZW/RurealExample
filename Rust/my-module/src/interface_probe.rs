use rureal::prelude::*;

/// 由 Rust 实现、Blueprint 调用的示例接口。
#[uinterface(
    name = "IProbeRustContract",
    path = "/Script/RurealGenerated.IProbeRustContract"
)]
pub trait IProbeRustContract {
    fn rust_ping(&mut self, value: i32) -> i32;
}

/// 由 Blueprint 实现、Rust 调用的示例接口。
#[allow(dead_code)]
#[uinterface(
    name = "IProbeBlueprintContract",
    path = "/Script/RurealGenerated.IProbeBlueprintContract"
)]
pub trait IProbeBlueprintContract {
    fn blueprint_ping(&mut self, value: i32) -> i32;
}
