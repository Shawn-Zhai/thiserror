# What the human-written spec added to Claude's verification of thiserror

Claude first verified thiserror's runtime library (`src/`) with Verus on its own, in
[`verus/`](../verus/). A developer then wrote a specification of the crate's public functions,
[`verus_human_writtent_spec/`](../verus_human_writtent_spec/src/). Using it as a reference, Claude
amended the first attempt into [`verus_fixed/`](../verus_fixed/). This note summarizes what that
reference contributed, what Claude adopted, and where the reference itself needed correcting.

## In short

The reference found the three places where Claude's first attempt had given up on a contract. All
three now have one, and all three express the developer's intent.

| | `verus/` (first attempt) | `verus_fixed/` (after the reference) |
|---|---|---|
| Public functions with a postcondition | 3 | 6 (`Path` and `PathBuf` with the `std` feature) |
| Specification clauses removed or weakened | — | 0 |
| Executable code changed relative to `verus/` | — | none |
| Verified functions, every configuration | 6 | 6 |

The amendment is purely additive. Every added clause is proved by Verus, and the trusted base grows
only where `std` itself must be modeled.

## The amendments that came from the reference

### 1. `as_display` for `Path` and `PathBuf`: a contract where there was none

**Before.** `verus/` gave these two functions no postcondition. Its documentation explained why:
"it returns `self.display()`, which has no specification". The opaque `std::path::Display` type
seemed to leave nothing to say.

**What the reference showed.** The developer modeled the opaque type instead of giving up
([`display.rs:26-53`](../verus_human_writtent_spec/src/display.rs#L26-L53)):

- an uninterpreted function `adapter_path`, "the path a `path::Display` displays", and another,
  `pathbuf_path`, "the path a `PathBuf` dereferences to";
- trusted contracts for `Path::display` and for `PathBuf`'s `Deref`, stated with those functions;
- postconditions in terms of them: the returned adapter displays `self` for `Path`, and the path
  `self` dereferences to for `PathBuf`.

**What Claude adopted.** All of it: the same clauses
([`display.rs:49`](../verus_fixed/src/display.rs#L49), [`:62`](../verus_fixed/src/display.rs#L62)),
the same helper definitions, and the same trusted model, kept with the rest of the trusted base:
the two uninterpreted functions, a new contract for `PathBuf`'s `Deref`, and a postcondition on
the `Path::display` contract `verus/` already had ([`trusted.rs:43-71`](../verus_fixed/src/trusted.rs#L43-L71)). Before adopting the two
assumptions, Claude checked them against std 1.100's source. `Path::display` only wraps the reference
(`path.rs:3306`), and `PathBuf::deref` only reborrows the buffer (`path.rs:2096`).

**Why it matters.** A caller of `as_display`, such as the code `#[derive(Error)]` generates to
format a path field, now has a contract saying the adapter displays that very path, not an
unspecified one.
Removing either trusted `ensures` makes the proofs fail, so each assumption is load-bearing. The
cost is four trusted declarations, all limited to the `std` feature.

### 2. `Pointer::fmt` for `Var`: the developer's intent, made provable

**Before.** No postcondition either: "it forwards to the field's `Pointer::fmt`, which has no
specification".

**What the reference showed.** The right property: `Var` should format exactly as the reference it
wraps. The developer stated it as `pointer_fmt_effect(self.0, old(formatter), final(formatter),
result)` ([`var.rs:8-24`](../verus_human_writtent_spec/src/var.rs#L8-L24)).

**Where the reference fell short.** `pointer_fmt_effect` was declared `uninterp`, and nothing related
it to `T::fmt`. The postcondition was therefore unprovable as written, and the developer "proved" it
with `assume(false)` ([`var.rs:22`](../verus_human_writtent_spec/src/var.rs#L22)). That proves
anything, and Verus's `--no-cheating` check rejects it.

**What Claude did.** Kept the developer's clause unchanged, and gave `pointer_fmt_effect` a definition
instead ([`var.rs:10-23`](../verus_fixed/src/var.rs#L10-L23)): the call is one that `T`'s
`Pointer::fmt` can make, expressed with Verus's `call_ensures` over the reborrowed formatter. The
proof needs no assumption at all and passes `--no-cheating`. Verus rejects a body that skips the
call, one that ignores its result, and one that calls it twice, so the contract really pins down
delegation.

**Why it matters.** This is the clearest case of the reference's value. It supplied *what* to
guarantee, which the first attempt had not attempted. The amendment supplied *how* to state it
provably.

## What the reference confirmed without changes

For the other public functions, the reference agreed with the first attempt. The spec comparison
(`compare_specs.py`) proves each pair of contracts equivalent in both directions:

- `as_dyn_error` for `T: Error` (the error, viewed as `dyn Error`) and for `dyn Error` (itself);
- `as_display` for `&T` (the same reference).

With one modeling step, the two `Path`/`PathBuf` contracts are proved equivalent in both directions
as well. The step identifies the reference's uninterpreted helpers with `verus_fixed`'s copies of
them, and was tried in a scratch run only. `Var::fmt` cannot be compared, because the reference's
predicate has no meaning to compare against.

The two specs also agree on what must stay trusted: `as_dyn_error` for the `dyn Error + Send…` trait
objects (Verus cannot represent them) and `ThiserrorProvide` (its signature uses a type Verus cannot
declare).

## What was not adopted from the reference

The reference was used as a guide, not copied. These parts were left out:

| In the reference | Why it was not adopted |
|---|---|
| `assume(false)` in `Var::fmt` | proves any postcondition; replaced by a real proof (above) |
| Declarations of `std` items without `#[cfg(verus_keep_ghost)]` | they end up as real items in the normal, non-Verus build |
| `use vstd::prelude::*;` in every module | adds imports to the normal build |
| `when_used_as_spec(pathbuf_path)` on `PathBuf`'s `deref` | no specification uses it |
| The no_std `Placeholder` module left unverified | `verus_fixed` keeps the first attempt's proof that its `unreachable!()` cannot run, at the cost of one reviewed visibility change |

## Evidence

- **Verification.** Each configuration (`no_std`, `std`, each with and without the nightly
  `provide` module) verifies 6 functions with 0 errors. `no_std` also passes `--no-cheating`. In
  `std`, `--no-cheating` rejects exactly the four trusted std declarations adopted above.
- **Mutation tests.** Removing each new trusted `ensures`, or changing `Var::fmt`'s body, makes
  verification fail where expected.
- **Spec comparison.** [`spec_comparison.md`](../claude_human_spec_comparison/spec_comparison.md)
  and [`spec_comparison_std.md`](../claude_human_spec_comparison/spec_comparison_std.md).
- **Specification diff.** [`spec_diff_report.md`](spec_diff_report.md): 5 clauses added and 0 removed,
  each classified in [`amendment_notes.json`](amendment_notes.json).
- **Unchanged behaviour.** [`changes_report.md`](../code_change_detection/changes_report.md) lists
  every difference from upstream, each approved. The compiled function bodies (MIR) are identical
  to upstream's.

## Takeaway

The human-written spec added the most where Claude's first attempt had stopped. It showed that
opaque `std` types can be modeled rather than left unspecified, and it named the delegation
property `Var` should have. Its value lay in the properties it chose to state. Its proofs were
weaker: one rested on `assume(false)`, and some declarations leaked into the normal build. Checking
the reference, rather than copying it, kept the good ideas and dropped those defects.
