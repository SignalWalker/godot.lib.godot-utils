use godot::{
    classes::class_macros::private::virtuals::{Xrvrs::Gd, ZipReader::Variant},
    obj::WithBaseField,
};

use crate::SignalLatch;

pub trait WithBaseFieldExt: WithBaseField {
    fn run_deferred_with_latch<F>(&mut self, mut_self_method: F) -> Gd<SignalLatch>
    where
        F: FnOnce(&mut Self) + 'static;
}

impl<T> WithBaseFieldExt for T
where
    T: WithBaseField,
{
    fn run_deferred_with_latch<F>(&mut self, mut_self_method: F) -> Gd<SignalLatch>
    where
        F: FnOnce(&mut Self) + 'static,
    {
        let latch = SignalLatch::empty();
        let mut latch_cap = latch.clone();
        self.run_deferred(move |s| {
            mut_self_method(s);
            latch_cap.bind_mut().emit(Variant::nil());
        });
        latch
    }
}
