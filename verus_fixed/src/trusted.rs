// The trusted base of the crate: what Verus assumes instead of verifying.
//
// - `std_specs`: declarations that make the std items used by the verified
//   code known to Verus, and specifications of the std functions it calls.
//   They exist only when Verus checks the crate (`verus_keep_ghost`), the same
//   way vstd gates its own `std_specs`, so a normal build does not contain
//   them.
// - `aserror`, `provide`: upstream code, unchanged apart from being moved
//   here, that Verus cannot check. Each item is `#[verifier::external]`.
//
// Nothing here is an `assume`, `admit` or axiom about the crate's own code.

#[cfg(verus_keep_ghost)]
pub(crate) mod std_specs {
    #[cfg(feature = "std")]
    use std::path::{self, Path, PathBuf};

    vstd::prelude::verus! {

    // `core::error::Error`, with its supertraits. It declares no methods: the
    // verified code calls none.
    #[verifier::external_trait_specification]
    pub trait ExError: core::fmt::Debug + core::fmt::Display {
        type ExternalTraitSpecificationFor: core::error::Error;
    }

    // Opaque std types: Verus assumes nothing about their values.
    #[cfg(feature = "std")]
    #[verifier::external_type_specification]
    #[verifier::external_body]
    pub struct ExPath(Path);

    #[cfg(feature = "std")]
    #[verifier::external_type_specification]
    #[verifier::external_body]
    pub struct ExPathBuf(PathBuf);

    #[cfg(feature = "std")]
    #[verifier::external_type_specification]
    #[verifier::external_body]
    pub struct ExPathDisplay<'a>(path::Display<'a>);

    // The path that a `path::Display` adapter displays. Uninterpreted: Verus
    // knows only what the specification of `Path::display` says about it.
    #[cfg(feature = "std")]
    pub uninterp spec fn adapter_path<'a>(display: &path::Display<'a>) -> &'a Path;

    // The path that a `PathBuf` dereferences to. Uninterpreted: Verus knows
    // only what the specification of `PathBuf`'s `Deref` says about it.
    #[cfg(feature = "std")]
    pub uninterp spec fn pathbuf_path<'a>(path_buf: &'a PathBuf) -> &'a Path;

    // `Path::display`: no precondition; returns an adapter that displays
    // `path`. Assumed to return without panicking, and to display `path`
    // itself, which std's implementation does: it wraps the reference,
    // `Display { inner: self.inner.display() }`.
    #[cfg(feature = "std")]
    pub assume_specification<'a>[ Path::display ](path: &'a Path) -> (display: path::Display<'a>)
        ensures
            adapter_path(&display) == path,
    ;

    // `PathBuf`'s `Deref`, through which `PathBuf` reaches `Path::display`:
    // no precondition; returns `pathbuf_path(path_buf)`. Assumed to return
    // without panicking, and to depend only on `path_buf`, which std's
    // implementation does: it reborrows the buffer, `Path::new(&self.inner)`.
    #[cfg(feature = "std")]
    pub assume_specification<'a>[ <PathBuf as core::ops::Deref>::deref ](path_buf: &'a PathBuf) -> (path: &'a Path)
        ensures
            path == pathbuf_path(path_buf),
    ;

    } // verus!
}

// `AsDynError` and `Sealed` for trait objects with auto traits, upstream's code
// from aserror.rs. Verus rejects these types: "Verus does not currently support
// dyn with more than one trait".
mod aserror {
    use crate::aserror::{AsDynError, Sealed};
    use core::error::Error;
    use core::panic::UnwindSafe;

    vstd::prelude::verus! {

    #[verifier::external]
    impl<'a> AsDynError<'a> for dyn Error + Send + 'a {
        #[inline]
        fn as_dyn_error(&self) -> &(dyn Error + 'a) {
            self
        }
    }

    #[verifier::external]
    impl<'a> AsDynError<'a> for dyn Error + Send + Sync + 'a {
        #[inline]
        fn as_dyn_error(&self) -> &(dyn Error + 'a) {
            self
        }
    }

    #[verifier::external]
    impl<'a> AsDynError<'a> for dyn Error + Send + Sync + UnwindSafe + 'a {
        #[inline]
        fn as_dyn_error(&self) -> &(dyn Error + 'a) {
            self
        }
    }

    #[verifier::external]
    impl Sealed for dyn Error + Send + '_ {}
    #[verifier::external]
    impl Sealed for dyn Error + Send + Sync + '_ {}
    #[verifier::external]
    impl Sealed for dyn Error + Send + Sync + UnwindSafe + '_ {}

    } // verus!
}

// `ThiserrorProvide`, upstream's code from provide.rs. Its signature mentions
// `core::error::Request<'a>`, an unsized type whose last field is a trait
// object of `core::error::Erased`, a trait private to core: it cannot be
// named here, so neither it nor `Request` can be declared to Verus.
#[cfg(error_generic_member_access)]
pub(crate) mod provide {
    use crate::provide::Sealed;
    use core::error::{Error, Request};

    vstd::prelude::verus! {

    #[verifier::external]
    #[doc(hidden)]
    pub trait ThiserrorProvide: Sealed {
        fn thiserror_provide<'a>(&'a self, request: &mut Request<'a>);
    }

    #[verifier::external]
    impl<T> ThiserrorProvide for T
    where
        T: Error + ?Sized,
    {
        #[inline]
        fn thiserror_provide<'a>(&'a self, request: &mut Request<'a>) {
            self.provide(request);
        }
    }

    } // verus!
}
