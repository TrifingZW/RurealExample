use rureal::prelude::*;
use rureal_engine::{AActor, USceneComponent};

use crate::interface_probe::IProbeRustContract;
use crate::object_ref_probe::ObjectRefProbe;
use crate::reflection_probe::{EActorMode, FProbeSignal, FProbeStats};

static PROBE_GAME_COUNTER: GameStaticVar<i32> = GameStaticVar::new("my-module.probe.game_counter");
static PROBE_WORLD_COUNTER: WorldStaticVar<i32> =
    WorldStaticVar::new("my-module.probe.world_counter");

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

    #[uproperty(
        edit,
        blueprint_read_write,
        struct_path = "/Script/RurealGenerated.FProbeStats",
        meta(Category = "Rureal Example", DisplayName = "Probe History")
    )]
    probe_history: RsArray<FProbeStats>,

    #[uproperty(
        edit,
        blueprint_read_write,
        object = "/Script/RurealGenerated.IProbeRustContract",
        meta(Category = "Rureal Example", DisplayName = "Probe Target")
    )]
    probe_target: UInterface<()>,

    tick_count: u32,
    object_ref_probe: ObjectRefProbe,
    pending_timer: Option<TimerHandle>,
}

impl Default for ANewRustActor {
    fn default() -> Self {
        Self {
            base: Base::null(),
            counter: 10,
            label: String::from("Rureal Actor"),
            mode: EActorMode::Idle,
            probe_stats: FProbeStats::default(),
            probe_history: RsArray::new(),
            probe_target: UInterface::from_id(0),
            tick_count: 0,
            object_ref_probe: ObjectRefProbe::default(),
            pending_timer: None,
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

    /// Exercise enum array marshaling from Blueprint and back.
    pub fn probe_mode_array(&mut self, modes: RsArray<EActorMode>) -> RsArray<EActorMode> {
        let mut active = 0usize;
        let mut result = RsArray::new();
        for mode in modes.iter() {
            info!("ANewRustActor probe_mode_array input: mode={mode:?}");
            if *mode != EActorMode::Idle {
                active += 1;
            }
            result.push(*mode);
        }
        info!(
            "ANewRustActor probe_mode_array: count={}, active={active}",
            result.len()
        );
        result
    }

    /// Exercise script-enum map key marshaling from Blueprint.
    pub fn probe_mode_map(&mut self, values: RsMap<EActorMode, i32>) -> i32 {
        let mut total = 0i32;
        for (mode, value) in values.iter() {
            info!("ANewRustActor probe_mode_map input: mode={mode:?}, value={value}");
            total = total.saturating_add(*value);
        }
        info!(
            "ANewRustActor probe_mode_map: count={}, total={total}",
            values.len()
        );
        total
    }

    /// Exercise string-keyed map marshaling from Blueprint.
    pub fn probe_text_map(&mut self, values: RsMap<String, i32>) -> i32 {
        let mut total = 0i32;
        for (key, value) in values.iter() {
            info!("ANewRustActor probe_text_map input: key={key:?}, value={value}");
            total = total.saturating_add(*value);
        }
        info!(
            "ANewRustActor probe_text_map: count={}, total={total}",
            values.len()
        );
        total
    }

    /// Reentrant self-call must be rejected with `None` instead of a fabricated result.
    pub fn probe_reentrant_call(&mut self, value: i32) -> i32 {
        match self
            .probe_target
            .call("RustPing", &[DelegateValue::I32(value)])
        {
            Some(InterfaceResult::I32(result)) => {
                info!("ANewRustActor probe_reentrant_call: unexpected result={result}");
                result
            }
            Some(other) => {
                info!("ANewRustActor probe_reentrant_call: unexpected result={other:?}");
                -1
            }
            None => {
                info!("ANewRustActor probe_reentrant_call: rejected as expected (None)");
                -1
            }
        }
    }

    /// Calls `BlueprintPing` through `IProbeBlueprintContract` on this Blueprint instance.
    pub fn invoke_blueprint_ping(&mut self, value: i32) -> i32 {
        let interface = UInterface::<()>::from_id(self.base.id());
        match interface.call("BlueprintPing", &[DelegateValue::I32(value)]) {
            Some(InterfaceResult::I32(result)) => {
                info!("ANewRustActor interface call BlueprintPing: value={value}, result={result}");
                result
            }
            Some(other) => {
                info!(
                    "ANewRustActor interface call BlueprintPing: value={value}, unexpected result={other:?}"
                );
                -1
            }
            None => {
                info!(
                    "ANewRustActor interface call BlueprintPing: value={value}, failed (implement IProbeBlueprintContract on the Blueprint)"
                );
                -1
            }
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

        for (index, item) in self.probe_history.iter().enumerate() {
            info!(
                "ANewRustActor probe_history[{index}]: counter={}, threshold={:.2}",
                item.counter, item.threshold
            );
        }
        info!(
            "ANewRustActor probe_history: count={}",
            self.probe_history.len()
        );
        info!(
            "ANewRustActor probe_target: id={}, valid={}",
            self.probe_target.id(),
            self.probe_target.is_valid()
        );
        if let Some(world) = actor_object.world() {
            let target_id = self.probe_target.id();
            let handle = set_timeout(world, 0.05, move || {
                let target = UInterface::<()>::from_id(target_id);
                match target.call("RustPing", &[DelegateValue::I32(41)]) {
                    Some(InterfaceResult::I32(result)) => {
                        info!(
                            "ANewRustActor probe_target deferred call RustPing(41): result={result}"
                        );
                    }
                    Some(other) => {
                        info!(
                            "ANewRustActor probe_target deferred call RustPing(41): unexpected result={other:?}"
                        );
                    }
                    None => {
                        info!("ANewRustActor probe_target deferred call RustPing(41): failed");
                    }
                }
            });
            info!(
                "ANewRustActor probe_target deferred call scheduled: ok={}, delay=0.05",
                handle.is_some()
            );
        }

        self.object_ref_probe.begin(actor_object);
        self.schedule_probe_signal(actor_object);
        self.schedule_session_timer(actor_object);
        self.schedule_async_probe(actor_object);
        self.probe_static_vars(actor_object);
        self.probe_world_subsystem(actor_object);
        let _ = self.invoke_blueprint_ping(5);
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
        let cancel_result = self.pending_timer.take().map(|handle| handle.cancel());
        info!("ANewRustActor end_play timer cleanup: cancel_result={cancel_result:?}");
        self.object_ref_probe.end_play(reason);
    }
}

impl ANewRustActor {
    fn schedule_session_timer(&mut self, actor_object: ObjectPtr) {
        let Some(world) = actor_object.world() else {
            info!("ANewRustActor lifecycle timer skipped: world unavailable");
            return;
        };
        self.pending_timer = set_timeout(world, 8.0, || {
            info!("ANewRustActor lifecycle timer fired (UNEXPECTED after end_play cancel)");
        });
        info!(
            "ANewRustActor lifecycle timer scheduled: ok={}, delay=8.0",
            self.pending_timer.is_some()
        );
        let orphan_handle = set_timeout(world, 5.0, || {
            info!("ANewRustActor orphan timer fired (UNEXPECTED after world teardown)");
        });
        info!(
            "ANewRustActor orphan timer scheduled: ok={}, delay=5.0",
            orphan_handle.is_some()
        );
    }

    fn probe_world_subsystem(&self, actor_object: ObjectPtr) {
        match world_subsystem::<()>(actor_object, "/Script/RurealGenerated.UProbeWorldSubsystem") {
            Some(subsystem) => {
                info!(
                    "ANewRustActor world subsystem lookup: id={}",
                    subsystem.id()
                );
            }
            None => {
                info!("ANewRustActor world subsystem lookup: not found");
            }
        }
    }

    fn probe_static_vars(&self, actor_object: ObjectPtr) {
        let game_before = PROBE_GAME_COUNTER.get_or_init(|| 0);
        let game_next = game_before + 1;
        PROBE_GAME_COUNTER.set(game_next);

        let world = actor_object.world();
        let world_before = world
            .and_then(|value| PROBE_WORLD_COUNTER.get(value))
            .unwrap_or(0);
        let world_next = world_before + 1;
        let world_set = world.is_some_and(|value| PROBE_WORLD_COUNTER.set(value, world_next));
        info!(
            "ANewRustActor static vars: game={game_before}->{game_next}, world={world_before}->{world_next}, world_set={world_set}"
        );
    }

    fn schedule_async_probe(&self, actor_object: ObjectPtr) {
        let Some(world) = actor_object.world() else {
            info!("ANewRustActor async probe skipped: world unavailable");
            return;
        };
        let world_id = world.id();
        let _ = spawn(async move {
            info!("ANewRustActor async probe started");
            sleep(ObjectPtr::from_id(world_id), 4.0).await;
            info!("ANewRustActor async probe resumed (UNEXPECTED after PIE stop)");
        });
        info!("ANewRustActor async probe scheduled: delay=4.0");
    }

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

#[uapi]
impl IProbeRustContract for ANewRustActor {
    fn rust_ping(&mut self, value: i32) -> i32 {
        info!(
            "ANewRustActor RustPing (Rust implementation): value={value}, counter={}",
            self.counter
        );
        value.saturating_add(1)
    }
}
