use core::fmt::{self, Pointer};

vstd::prelude::verus! {

/// `T`'s `Pointer::fmt`, called on `input` with a formatter in state `before`,
/// can return `result` and leave the formatter in state `after`.
///
/// `formatter` is the reborrow passed to that call: a different mutable
/// reference from the caller's, with the same initial and final values.
#[verifier::prophetic]
pub open spec fn pointer_fmt_effect<'f, T: Pointer + ?Sized>(
    input: &T,
    before: &fmt::Formatter<'f>,
    after: &fmt::Formatter<'f>,
    result: fmt::Result,
) -> bool {
    exists|formatter: &mut fmt::Formatter<'f>|
        {
            &&& *formatter == *before
            &&& *final(formatter) == *after
            &&& #[trigger] vstd::prelude::call_ensures(<T as Pointer>::fmt, (input, formatter), result)
        }
}

pub struct Var<'a, T: ?Sized>(pub &'a T);

impl<'a, T: Pointer + ?Sized> Pointer for Var<'a, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> (result: fmt::Result)
        ensures
            pointer_fmt_effect(self.0, &*vstd::prelude::old(formatter), &*final(formatter), result),
    {
        Pointer::fmt(self.0, formatter)
    }
}

} // verus!
