use rureal::prelude::*;

#[uclass(name = "ANewRustActor", base = "/Script/Engine.Actor")]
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
}

impl Default for ANewRustActor {
    fn default() -> Self {
        Self {
            base: Base::null(),
            counter: 10,
            label: String::from("Rureal Actor"),
            tick_count: 0,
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
    }

    fn tick(&mut self, delta_seconds: f32) {
        self.tick_count += 1;
        if self.tick_count <= 3 || self.tick_count % 120 == 0 {
            info!(
                "ANewRustActor tick #{}: delta={:.3}, counter={}",
                self.tick_count, delta_seconds, self.counter
            );
        }
    }

    fn end_play(&mut self, reason: EEndPlayReason) {
        info!(
            "ANewRustActor end_play: reason={:?}, tick_count={}, counter={}",
            reason, self.tick_count, self.counter
        );
    }
}
