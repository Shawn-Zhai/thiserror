use core::error::Error;

vstd::prelude::verus! {

/// The trait object that `error` coerces to: `error` itself, viewed as a
/// `dyn Error`.
pub open spec fn to_dyn_error<'a, T: Error + 'a>(error: &T) -> &(dyn Error + 'a) {
    error
}

#[doc(hidden)]
pub trait AsDynError<'a>: Sealed {
    fn as_dyn_error(&self) -> &(dyn Error + 'a);
}

impl<'a, T: Error + 'a> AsDynError<'a> for T {
    #[inline]
    fn as_dyn_error(&self) -> (error: &(dyn Error + 'a))
        ensures
            error == to_dyn_error(self),
    {
        self
    }
}

impl<'a> AsDynError<'a> for dyn Error + 'a {
    #[inline]
    fn as_dyn_error(&self) -> (error: &(dyn Error + 'a))
        ensures
            error == self,
    {
        self
    }
}

// The impls for `dyn Error + Send + 'a`, `dyn Error + Send + Sync + 'a` and
// `dyn Error + Send + Sync + UnwindSafe + 'a` are in trusted.rs: Verus does
// not support `dyn` with more than one trait.

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error> Sealed for T {}
impl Sealed for dyn Error + '_ {}

} // verus!
