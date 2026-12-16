use rureal::prelude::*;
use rureal_engine::{AActor, USceneComponent};

use crate::object_ref_probe::ObjectRefProbe;

#[uclass(
    name = "ANewRustActor",
    base = "/Script/Engine.Actor",
    components = { Anchor: "/Script/Engine.SceneComponent" }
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

    tick_count: u32,
    object_ref_probe: ObjectRefProbe,
}

impl Default for ANewRustActor {
    fn default() -> Self {
        Self {
            base: Base::null(),
            counter: 10,
            label: String::from("Rureal Actor"),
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
}

#[uapi]
impl IActor for ANewRustActor {
    fn begin_play(&mut self) {
        info!(
            "ANewRustActor begins play: counter={}, label={}",
            self.counter, self.label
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
    }

    fn tick(&mut self, delta_seconds: f32) {
        self.tick_count += 1;
        if self.tick_count <= 3 || self.tick_count % 120 == 0 {
            info!(
                "ANewRustActor tick #{}: delta={:.3}, counter={}",
                self.tick_count, delta_seconds, self.counter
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
