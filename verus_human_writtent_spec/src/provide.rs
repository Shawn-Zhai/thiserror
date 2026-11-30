use core::error::{Error, Request};

use vstd::prelude::*;

verus! {

// // opaque external representations
// #[verifier::external_type_specification]
// #[verifier::external_body]
// pub struct ExRequest<'a>(Request<'a>);

// // abstract identifier of the requested type
// pub uninterp spec fn request_kind<'a>(
//     request: &Request<'a>
// ) -> int;

// // whether the request is fulfilled
// pub uninterp spec fn request_is_fulfilled<'a>(
//     request: &Request<'a>
// ) -> bool;

// // constraints on the effect of Error::provide() on the request:
// // 1. the request kind remains unchanged
// // 2. if the request was fulfilled before, it remains fulfilled after
// pub open spec fn provide_effect<'a, T: ?Sized>(
//     _input: &'a T,
//     before: &Request<'a>,
//     after: &Request<'a>,
// ) -> bool {
//     &&& request_kind(before) == request_kind(after)
//     &&& (request_is_fulfilled(before)
//          ==> request_is_fulfilled(after))
// }

#[verifier::external]
#[doc(hidden)]
pub trait ThiserrorProvide: Sealed {
    fn thiserror_provide<'a>(&'a self, request: &mut Request<'a>)
        ensures true,
    ;
}

#[verifier::external]
impl<T> ThiserrorProvide for T
where
    T: Error + ?Sized,
{
    #[inline]
    fn thiserror_provide<'a>(&'a self, request: &mut Request<'a>)
        // ensures provide_effect(self, &*old(request), &*final(request)),
    {
        self.provide(request);
    }
}

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error + ?Sized> Sealed for T {}

}