use core::error::Error;
use core::panic::UnwindSafe;

use vstd::prelude::*;

verus! {

// Error::provide (only with cfg error_generic_member_access) cannot be
// specified: its signature mentions core::error::Request, which Verus
// cannot represent. core defines it as
//     pub struct Request<'a>(Tagged<dyn Erased<'a> + 'a>);
// an unsized struct whose last field is a trait object of `Erased`, a trait
// private to core. Declaring Request to Verus (external_type_specification)
// makes Verus check Request's implicit `Sized` bound, which mentions
// `dyn Erased`, and that fails with "trait core::error::Erased not declared
// to Verus": Erased cannot be declared, because it cannot be named outside
// core. Without the declaration, Verus rejects the type itself
// ("`core::error::Request` is not supported"). So no spec can mention
// Request, and ThiserrorProvide in provide.rs is #[verifier::external]
// (trusted) instead.

// the standard Error trait is not modeled in verus:
// register it as an external trait
#[verifier::external_trait_specification]
pub trait ExStdError: core::fmt::Debug + core::fmt::Display {
    type ExternalTraitSpecificationFor: Error;

    // #[cfg(error_generic_member_access)]
    // fn provide<'a>(&'a self, request: &mut core::error::Request<'a>)
    //     ensures crate::provide::provide_effect(self, &*old(request), &*final(request)),
    // ;
}

// model for sized to dyn coercion
pub open spec fn erase_error<'a, 'r, T: Error + 'a>(
    input: &'r T,
) -> &'r (dyn Error + 'a) {
    input
}

#[doc(hidden)]
pub trait AsDynError<'a>: Sealed {
    fn as_dyn_error(&self) -> (result: &(dyn Error + 'a))
        requires true,
    ;
}

impl<'a, T: Error + 'a> AsDynError<'a> for T {
    #[inline]
    fn as_dyn_error(&self) -> (result: &(dyn Error + 'a))
        ensures result == erase_error(self),
    {
        self
    }
}

impl<'a> AsDynError<'a> for dyn Error + 'a {
    #[inline]
    fn as_dyn_error(&self) -> (result: &(dyn Error + 'a))
        ensures result == self,
    {
        self
    }
}

// verus does not support trait objects with multiple trait bounds
// intended contract: erase auto-traits, preserve the same underlying error
#[verifier::external]
impl<'a> AsDynError<'a> for dyn Error + Send + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

// verus does not support trait objects with multiple trait bounds
// intended contract: erase auto-traits, preserve the same underlying error
#[verifier::external]
impl<'a> AsDynError<'a> for dyn Error + Send + Sync + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

// verus does not support trait objects with multiple trait bounds
// intended contract: erase auto-traits, preserve the same underlying error
#[verifier::external]
impl<'a> AsDynError<'a> for dyn Error + Send + Sync + UnwindSafe + 'a {
    #[inline]
    fn as_dyn_error(&self) -> &(dyn Error + 'a) {
        self
    }
}

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error> Sealed for T {}
impl Sealed for dyn Error + '_ {}
#[verifier::external]
impl Sealed for dyn Error + Send + '_ {}
#[verifier::external]
impl Sealed for dyn Error + Send + Sync + '_ {}
#[verifier::external]
impl Sealed for dyn Error + Send + Sync + UnwindSafe + '_ {}

}