use core::fmt::{self, Pointer};

use vstd::prelude::*;

verus! {

// abstract relation describing the formatting effect of T::fmt
pub uninterp spec fn pointer_fmt_effect<'f, T: Pointer + ?Sized>(
    input: &T,
    before: &fmt::Formatter<'f>,
    after: &fmt::Formatter<'f>,
    result: fmt::Result,
) -> bool;

pub struct Var<'a, T: ?Sized>(pub &'a T);

impl<'a, T: Pointer + ?Sized> Pointer for Var<'a, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> (result: fmt::Result)
        ensures
            pointer_fmt_effect(self.0, &*old(formatter), &*final(formatter), result),
    {
        assume(false);
        Pointer::fmt(self.0, formatter)
    }
}

}