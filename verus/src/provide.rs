use core::error::Error;

// `ThiserrorProvide` is in trusted.rs: its signature mentions
// `core::error::Request`, which Verus cannot represent (see there).
pub use crate::trusted::provide::ThiserrorProvide;

vstd::prelude::verus! {

#[doc(hidden)]
pub trait Sealed {}
impl<T: Error + ?Sized> Sealed for T {}

} // verus!
