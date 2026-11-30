use core::fmt::Display;
#[cfg(feature = "std")]
use std::path::{self, Path, PathBuf};

use vstd::prelude::*;

verus! {

// opaque external representations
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

// helpers for path::display and pathbuf::display
#[cfg(feature = "std")]
pub uninterp spec fn pathbuf_path<'a>(input: &'a PathBuf) -> &'a Path;

#[cfg(feature = "std")]
pub uninterp spec fn adapter_path<'a>(input: &path::Display<'a>) -> &'a Path;

#[cfg(feature = "std")]
pub open spec fn path_display_matches<'a>(input: &'a Path, result: path::Display<'a>) -> bool {
    adapter_path(&result) == input
}

#[cfg(feature = "std")]
pub open spec fn pathbuf_display_matches<'a>(input: &'a PathBuf, result: path::Display<'a>) -> bool {
    path_display_matches(pathbuf_path(input), result)
}

// contract for path::display
#[cfg(feature = "std")]
pub assume_specification<'a>[ Path::display ](input: &'a Path) -> (result: path::Display<'a>)
    ensures path_display_matches(input, result),
;

// contract for implicit deref from pathbuf to path
#[cfg(feature = "std")]
#[verifier::when_used_as_spec(pathbuf_path)]
pub assume_specification<'a>[<PathBuf as core::ops::Deref>::deref](input: &'a PathBuf) -> (result: &'a Path)
    ensures result == pathbuf_path(input),
;

#[doc(hidden)]
pub trait AsDisplay<'a>: Sealed {
    // TODO: convert to generic associated type.
    // https://github.com/dtolnay/thiserror/pull/253
    type Target: Display;

    fn as_display(&'a self) -> (result: Self::Target)
        ensures true,
    ;
}

impl<'a, T> AsDisplay<'a> for &T
where
    T: Display + ?Sized + 'a,
{
    type Target = &'a T;

    fn as_display(&'a self) -> (result: Self::Target)
        ensures result == *self,
    {
        *self
    }
}

#[cfg(feature = "std")]
impl<'a> AsDisplay<'a> for Path {
    type Target = path::Display<'a>;

    #[inline]
    fn as_display(&'a self) -> (result: Self::Target)
        ensures path_display_matches(self, result),
    {
        self.display()
    }
}

#[cfg(feature = "std")]
impl<'a> AsDisplay<'a> for PathBuf {
    type Target = path::Display<'a>;

    #[inline]
    fn as_display(&'a self) -> (result: Self::Target)
        ensures pathbuf_display_matches(self, result),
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
#[verifier::external]
mod placeholder {
    use super::{AsDisplay, Sealed};
    use core::fmt::{self, Display};

    #[allow(dead_code)]
    pub struct Placeholder;

    impl<'a> AsDisplay<'a> for Placeholder {
        type Target = Self;

        #[inline]
        fn as_display(&'a self) -> Self::Target {
            Placeholder
        }
    }

    impl Display for Placeholder {
        fn fmt(&self, _formatter: &mut fmt::Formatter) -> fmt::Result {
            unreachable!()
        }
    }

    impl Sealed for Placeholder {}
}

}