use core::fmt::Display;
#[cfg(feature = "std")]
use std::path::{self, Path, PathBuf};

vstd::prelude::verus! {

/// `display` is an adapter that displays `path`.
#[cfg(feature = "std")]
pub open spec fn path_display_matches<'a>(path: &'a Path, display: path::Display<'a>) -> bool {
    crate::trusted::std_specs::adapter_path(&display) == path
}

/// `display` is an adapter that displays the path that `path_buf`
/// dereferences to.
#[cfg(feature = "std")]
pub open spec fn pathbuf_display_matches<'a>(path_buf: &'a PathBuf, display: path::Display<'a>) -> bool {
    path_display_matches(crate::trusted::std_specs::pathbuf_path(path_buf), display)
}

#[doc(hidden)]
pub trait AsDisplay<'a>: Sealed {
    // TODO: convert to generic associated type.
    // https://github.com/dtolnay/thiserror/pull/253
    type Target: Display;

    fn as_display(&'a self) -> Self::Target;
}

impl<'a, T> AsDisplay<'a> for &T
where
    T: Display + ?Sized + 'a,
{
    type Target = &'a T;

    fn as_display(&'a self) -> (target: Self::Target)
        ensures
            target == *self,
    {
        *self
    }
}

#[cfg(feature = "std")]
impl<'a> AsDisplay<'a> for Path {
    type Target = path::Display<'a>;

    #[inline]
    fn as_display(&'a self) -> (target: Self::Target)
        ensures
            path_display_matches(self, target),
    {
        self.display()
    }
}

#[cfg(feature = "std")]
impl<'a> AsDisplay<'a> for PathBuf {
    type Target = path::Display<'a>;

    #[inline]
    fn as_display(&'a self) -> (target: Self::Target)
        ensures
            pathbuf_display_matches(self, target),
    {
        self.display()
    }
}

#[doc(hidden)]
pub trait Sealed {}
impl<T: Display + ?Sized> Sealed for &T {}
#[cfg(feature = "std")]
impl Sealed for Path {}
#[cfg(feature = "std")]
impl Sealed for PathBuf {}

// Add a synthetic second impl of AsDisplay to prevent the "single applicable
// impl" rule from making too weird inference decision based on the single impl
// for &T, which could lead to code that compiles with thiserror's std feature
// off but breaks under feature unification when std is turned on by an
// unrelated crate.
#[cfg(not(feature = "std"))]
mod placeholder {
    use super::{AsDisplay, Sealed};
    use core::fmt::{self, Display};

    // Upstream declares this `pub`. Inside the private module `placeholder`,
    // that reaches only `display`, which is what `pub(super)` says; but Verus
    // rejects a type invariant on a struct declared `pub`.
    #[allow(dead_code)]
    pub(super) struct Placeholder;

    impl Placeholder {
        /// No `Placeholder` is ever constructed. Verus checks this wherever one
        /// is built: only in `as_display`, which already has one (`self`).
        #[verifier::type_invariant]
        spec fn never_constructed(&self) -> bool {
            false
        }
    }

    impl<'a> AsDisplay<'a> for Placeholder {
        type Target = Self;

        #[inline]
        fn as_display(&'a self) -> Self::Target {
            proof {
                vstd::prelude::use_type_invariant(self);
            }
            Placeholder
        }
    }

    impl Display for Placeholder {
        fn fmt(&self, _formatter: &mut fmt::Formatter) -> fmt::Result {
            // The type invariant of `self` is `false`, so the `unreachable!()`
            // below is proven unreachable.
            proof {
                vstd::prelude::use_type_invariant(self);
            }
            unreachable!()
        }
    }

    impl Sealed for Placeholder {}
}

} // verus!
