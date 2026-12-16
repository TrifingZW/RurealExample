use rureal::prelude::*;
use rureal_engine::SystemLibrary;

const SPAWNED_DESTROY_TICK: u32 = 3;
const POST_GC_CHECK_TICK: u32 = 8;

/// 对象引用与所有权探针：覆盖强引用、弱引用、GC 回收、软引用和销毁路径。
#[derive(Default)]
pub(crate) struct ObjectRefProbe {
    spawned_strong: StrongObjectPtr<marker::AActor>,
    spawned_weak: WeakObjectPtr<marker::AActor>,
    gc_strong: StrongObjectPtr<marker::UDataTable>,
    gc_weak: WeakObjectPtr<marker::UDataTable>,
    step: u8,
}

impl ObjectRefProbe {
    pub(crate) fn begin(&mut self, actor_object: ObjectPtr) {
        info!("ObjectRefProbe begin: owner_actor_id={}", actor_object.id());

        self.probe_spawned_actor(actor_object);
        self.probe_gc_strong_reference();
        self.probe_soft_references();

        let requested = SystemLibrary::collect_garbage();
        info!(
            "ObjectRefProbe gc request #1: accepted={}",
            requested.is_some()
        );
    }

    pub(crate) fn on_tick(&mut self, tick_count: u32) {
        if tick_count == SPAWNED_DESTROY_TICK && self.step == 0 {
            self.step = 1;
            info!(
                "ObjectRefProbe tick #{tick_count} after GC: spawned strong_valid={}, weak_valid={}, upgrade={} | gc strong_valid={}, weak_valid={}, upgrade={}",
                self.spawned_strong.is_valid(),
                self.spawned_weak.is_valid(),
                self.spawned_weak.upgrade().is_some(),
                self.gc_strong.is_valid(),
                self.gc_weak.is_valid(),
                self.gc_weak.upgrade().is_some()
            );

            let destroyed = self.spawned_strong.object().destroy();
            info!(
                "ObjectRefProbe destroy spawned: ok={destroyed}, strong_valid={}, weak_valid={}, upgrade={}",
                self.spawned_strong.is_valid(),
                self.spawned_weak.is_valid(),
                self.spawned_weak.upgrade().is_some()
            );

            let released_id = self.gc_strong.id();
            self.gc_strong = StrongObjectPtr::default();
            info!(
                "ObjectRefProbe release gc strong: id={released_id}, strong_valid={}",
                self.gc_strong.is_valid()
            );

            let requested = SystemLibrary::collect_garbage();
            info!(
                "ObjectRefProbe gc request #2: accepted={}",
                requested.is_some()
            );
        } else if tick_count == POST_GC_CHECK_TICK && self.step == 1 {
            self.step = 2;
            info!(
                "ObjectRefProbe tick #{tick_count} after destroy+GC: spawned strong_valid={}, weak_valid={}, upgrade={} | gc strong_valid={}, weak_valid={}, upgrade={}",
                self.spawned_strong.is_valid(),
                self.spawned_weak.is_valid(),
                self.spawned_weak.upgrade().is_some(),
                self.gc_strong.is_valid(),
                self.gc_weak.is_valid(),
                self.gc_weak.upgrade().is_some()
            );

            let released_id = self.spawned_strong.id();
            self.spawned_strong = StrongObjectPtr::default();
            info!("ObjectRefProbe release spawned strong: id={released_id}");
        }
    }

    pub(crate) fn end_play(&mut self, reason: EEndPlayReason) {
        info!(
            "ObjectRefProbe end_play: reason={reason:?}, step={}, spawned weak_valid={}, upgrade={} | gc weak_valid={}, upgrade={}",
            self.step,
            self.spawned_weak.is_valid(),
            self.spawned_weak.upgrade().is_some(),
            self.gc_weak.is_valid(),
            self.gc_weak.upgrade().is_some()
        );
    }

    fn probe_spawned_actor(&mut self, actor_object: ObjectPtr) {
        let Some(world) = actor_object.world() else {
            info!("ObjectRefProbe spawn skipped: world unavailable");
            return;
        };
        let Some(actor_class) = UClass::<marker::AActor>::from_path("/Script/Engine.Actor") else {
            info!("ObjectRefProbe spawn skipped: actor class unavailable");
            return;
        };
        let Some(spawned) = actor_class.spawn_actor(
            world,
            (200.0, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            Some(actor_object),
            None,
        ) else {
            info!("ObjectRefProbe spawn failed");
            return;
        };

        let spawned_id = spawned.id();
        let Some(strong) = spawned.into_owned() else {
            info!("ObjectRefProbe spawn: id={spawned_id} strong reference acquire failed");
            return;
        };
        self.spawned_weak = WeakObjectPtr::from_id(spawned_id);
        info!(
            "ObjectRefProbe spawn: id={spawned_id}, name={:?}, class={:?}, strong_valid={}, weak_valid={}, upgrade={}",
            strong.object().name(),
            actor_class.name(),
            strong.is_valid(),
            self.spawned_weak.is_valid(),
            self.spawned_weak.upgrade().is_some()
        );
        self.spawned_strong = strong;
    }

    fn probe_gc_strong_reference(&mut self) {
        let Some(table_class) = UClass::<marker::UDataTable>::from_path("/Script/Engine.DataTable")
        else {
            info!("ObjectRefProbe gc probe skipped: DataTable class unavailable");
            return;
        };
        let Some(table) = table_class.new_object(None, Some("RurealOwnershipProbe")) else {
            info!("ObjectRefProbe gc probe skipped: new_object failed");
            return;
        };
        let table_id = table.id();
        self.gc_weak = WeakObjectPtr::from_id(table_id);
        info!(
            "ObjectRefProbe gc probe: id={table_id}, name={:?}, strong_valid={}, weak_valid={}, upgrade={}",
            table.object().name(),
            table.is_valid(),
            self.gc_weak.is_valid(),
            self.gc_weak.upgrade().is_some()
        );
        self.gc_strong = table;
    }

    fn probe_soft_references(&self) {
        let soft_class_hit = SoftClassPtr::<marker::AActor>::new("/Script/Engine.Actor").load();
        let soft_class_miss =
            SoftClassPtr::<marker::AActor>::new("/Script/Engine.DoesNotExist").load();
        info!(
            "ObjectRefProbe soft class: hit={:?}, miss_absent={}",
            soft_class_hit.as_ref().and_then(|class| class.path_name()),
            soft_class_miss.is_none()
        );

        let object_path = "/Game/BP_NewRustActor.BP_NewRustActor";
        let soft_object_hit = SoftObjectPtr::<marker::UObject>::new(object_path).load();
        let soft_object_miss =
            SoftObjectPtr::<marker::UObject>::new("/Game/RurealExample/DoesNotExist.DoesNotExist")
                .load();
        info!(
            "ObjectRefProbe soft object: path={object_path:?}, hit={:?}, valid={:?}, miss_absent={}",
            soft_object_hit
                .as_ref()
                .and_then(|object| object.object().name()),
            soft_object_hit
                .as_ref()
                .map(|object| object.object().is_valid()),
            soft_object_miss.is_none()
        );
    }
}

impl Drop for ObjectRefProbe {
    fn drop(&mut self) {
        info!(
            "ObjectRefProbe dropped: step={}, spawned_strong_id={}, gc_strong_id={}",
            self.step,
            self.spawned_strong.id(),
            self.gc_strong.id()
        );
    }
}
