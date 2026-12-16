use rureal::prelude::*;
use rureal_engine::{AActor, USceneComponent};

use crate::object_ref_probe::ObjectRefProbe;
use crate::reflection_probe::{EActorMode, FProbeSignal, FProbeStats};

#[uclass(
    name = "ANewRustActor",
    base = "/Script/Engine.Actor",
    components = { Anchor: "/Script/Engine.SceneComponent" },
    delegates = { on_probe_signal: "FProbeSignal" }
)]
pub struct ANewRustActor {
    base: Base<marker::AActor>,

    #[uproperty(
        edit,
        blueprint_read_write,
        default = 10,
        meta(Category = "Rureal Example", DisplayName = "Counter")
    )]
    counter: i32,

    #[uproperty(
        edit,
        blueprint_read_write,
        default = "Rureal Actor",
        meta(Category = "Rureal Example", DisplayName = "Label")
    )]
    label: String,

    #[uproperty(
        edit,
        blueprint_read_write,
        meta(Category = "Rureal Example", DisplayName = "Mode")
    )]
    mode: EActorMode,

    #[uproperty(
        edit,
        blueprint_read_write,
        struct_path = "/Script/RurealGenerated.FProbeStats",
        meta(Category = "Rureal Example", DisplayName = "Probe Stats")
    )]
    probe_stats: FProbeStats,

    tick_count: u32,
    object_ref_probe: ObjectRefProbe,
}

impl Default for ANewRustActor {
    fn default() -> Self {
        Self {
            base: Base::null(),
            counter: 10,
            label: String::from("Rureal Actor"),
            mode: EActorMode::Idle,
            probe_stats: FProbeStats::default(),
            tick_count: 0,
            object_ref_probe: ObjectRefProbe::default(),
        }
    }
}

#[ufunction]
impl ANewRustActor {
    pub fn ping(&mut self) -> i32 {
        0
    }

    /// Add `amount` to the Blueprint-visible counter and return the new value.
    pub fn add_to_counter(&mut self, amount: i32) -> i32 {
        self.counter += amount;
        info!(
            "ANewRustActor add_to_counter: amount={}, counter={}",
            amount, self.counter
        );
        self.counter
    }

    /// Apply an enum and struct by value from Blueprint and return updated stats.
    pub fn apply_probe_stats(&mut self, mode: EActorMode, stats: FProbeStats) -> FProbeStats {
        self.mode = mode;
        self.probe_stats = stats;
        info!(
            "ANewRustActor apply_probe_stats: mode={mode:?}, counter={}, threshold={:.2}",
            stats.counter, stats.threshold
        );
        FProbeStats {
            counter: stats.counter + 1,
            threshold: stats.threshold + 0.5,
        }
    }
}

#[uapi]
impl IActor for ANewRustActor {
    fn begin_play(&mut self) {
        info!(
            "ANewRustActor begins play: counter={}, label={}",
            self.counter, self.label
        );
        info!(
            "ANewRustActor reflection values: mode={:?}, probe_stats=(counter={}, threshold={:.2})",
            self.mode, self.probe_stats.counter, self.probe_stats.threshold
        );

        // 1) Typed engine view over the script instance's owning object.
        let actor_object = ObjectPtr::from_id(self.base.id());
        let actor = AActor::from_object(actor_object);
        info!(
            "ANewRustActor engine call: layouts_ok={}, actor_label={:?}, has_authority={:?}",
            rureal_engine::assert_layouts(),
            actor.get_actor_label(true),
            actor.has_authority()
        );

        // 2) Generated native call returning a verified `FVector` mirror.
        // SAFETY: the slot is written by the engine as `/Script/CoreUObject.Vector`;
        // the generated `FVector` mirror is `#[repr(C)]` with matching `f64` fields.
        let actor_location = unsafe { actor.get_actor_location() };
        info!("ANewRustActor engine call: actor_location={actor_location:?}");

        // 3) Component lookup by reflected name and by class path.
        let by_name = actor_component_by_name(actor_object, "Anchor");
        let by_class = actor_component_by_class(actor_object, "/Script/Engine.SceneComponent");
        info!(
            "ANewRustActor component lookup: by_name={:?}, by_class={:?}, same={}",
            by_name.map(|component| component.id()),
            by_class.map(|component| component.id()),
            by_name.is_some() && by_name == by_class
        );

        if let Some(component) = by_name.or(by_class) {
            let scene = USceneComponent::from_object(component);
            // SAFETY: the slot is written by the engine as `/Script/CoreUObject.Vector`;
            // the generated `FVector` mirror is `#[repr(C)]` with matching `f64` fields.
            let world_location = unsafe { scene.get_world_location() };
            info!(
                "ANewRustActor component: id={}, name={:?}, visible={}, relative_location={:?}, world_location={world_location:?}, is_root={}",
                component.id(),
                component.name(),
                scene.visible(),
                scene.relative_location(),
                actor
                    .get_root_component()
                    .is_some_and(|root| root.raw() == component)
            );
        }

        // 4) Engine property round trip through generated accessors.
        let previous = actor.custom_time_dilation();
        actor.set_custom_time_dilation(1.5);
        let updated = actor.custom_time_dilation();
        actor.set_custom_time_dilation(previous);
        info!(
            "ANewRustActor engine property: CustomTimeDilation {previous} -> {updated} -> {}",
            actor.custom_time_dilation()
        );

        self.object_ref_probe.begin(actor_object);
        self.schedule_probe_signal(actor_object);
    }

    fn tick(&mut self, delta_seconds: f32) {
        self.tick_count += 1;
        if self.tick_count <= 3 || self.tick_count % 120 == 0 {
            info!(
                "ANewRustActor tick #{}: delta={:.3}, counter={}",
                self.tick_count, delta_seconds, self.counter
            );
        }
        if self.tick_count == 1 {
            info!(
                "ANewRustActor tick #1 reflection values: mode={:?}, probe_stats=(counter={}, threshold={:.2})",
                self.mode, self.probe_stats.counter, self.probe_stats.threshold
            );
        }
        self.object_ref_probe.on_tick(self.tick_count);
    }

    fn end_play(&mut self, reason: EEndPlayReason) {
        info!(
            "ANewRustActor end_play: reason={:?}, tick_count={}, counter={}",
            reason, self.tick_count, self.counter
        );
        self.object_ref_probe.end_play(reason);
    }
}

impl ANewRustActor {
    fn schedule_probe_signal(&self, actor_object: ObjectPtr) {
        let Some(world) = actor_object.world() else {
            info!("ANewRustActor probe signal skipped: world unavailable");
            return;
        };
        let actor_id = actor_object.id();
        let value = self.counter;
        let handle = set_timeout(world, 0.25, move || {
            let accepted =
                delegate::broadcast(actor_id, "OnProbeSignal", &[DelegateValue::I32(value)]);
            info!(
                "ANewRustActor delayed broadcast OnProbeSignal: accepted={accepted}, value={value}"
            );
        });
        info!(
            "ANewRustActor delayed broadcast scheduled: ok={}, delay=0.25",
            handle.is_some()
        );
    }
}

#[uapi]
impl FProbeSignal for ANewRustActor {
    fn on_probe_signal(&mut self, value: i32) {
        info!(
            "ANewRustActor OnProbeSignal received: value={value}, counter={}",
            self.counter
        );
    }
}
