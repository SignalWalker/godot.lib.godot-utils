use godot::{
    classes::{
        RefCounted,
        class_macros::private::virtuals::{
            Xrvrs::Gd,
            ZipReader::{Callable, Signal, Variant},
        },
        object::ConnectFlags,
    },
    meta::{ToGodot, conv::ParamTuple},
    obj::{Base, WithSignals, WithUserSignals},
    register::{GodotClass, godot_api},
    signal::TypedSignal,
};

/// A signal wrapper that receives a signal once and stores the result.
#[derive(GodotClass)]
#[class(no_init, base = RefCounted)]
pub struct SignalLatch {
    base: Base<RefCounted>,

    #[var(no_set)]
    emitted: bool,
    result: Variant,
}

impl SignalLatch {
    pub fn empty() -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            emitted: false,
            result: Variant::nil(),
        })
    }

    pub fn emit(&mut self, result: Variant) {
        self.emitted = true;
        self.result = result.clone();
        self.signals().received_signal().emit(&result)
    }

    pub fn after_task(task: impl Future<Output = ()> + 'static) -> Gd<Self> {
        let latch = Self::empty();
        let mut latch_cap = latch.clone();
        godot::task::spawn(async move {
            task.await;
            latch_cap.bind_mut().emit(Variant::nil());
        });
        latch
    }

    pub fn from_typed_signal<Obj, Ps>(signal: &TypedSignal<Obj, Ps>) -> Gd<Self>
    where
        Obj: WithSignals,
        Ps: ParamTuple,
    {
        Self::from_signal(signal.to_untyped())
    }
}

#[godot_api]
impl SignalLatch {
    #[signal]
    pub fn received_signal(result: Variant);

    #[func]
    pub fn from_signal(signal: Signal) -> Gd<Self> {
        let res = Self::empty();
        let mut res_cap = res.clone();
        signal.connect_flags(
            &Callable::from_linked_fn("SignalLatch::on_signal", &res, move |result| {
                res_cap.bind_mut().emit(
                    result
                        .first()
                        .map(|&v| v.clone())
                        .unwrap_or_else(Variant::nil),
                );
            }),
            ConnectFlags::ONE_SHOT,
        );
        res
    }

    #[func]
    pub fn ready(result: Variant) -> Gd<Self> {
        Gd::from_init_fn(|base| Self {
            base,
            emitted: true,
            result,
        })
    }

    /// Returns either the result or a signal that can be waited on for the result.
    #[func]
    fn get_result(&mut self) -> Variant {
        if self.emitted {
            self.result.clone()
        } else {
            self.signals().received_signal().to_untyped().to_variant()
        }
    }
}
