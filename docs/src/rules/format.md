# Rule Format

A rule directory is a directory under `rules/`, usually named after the header
or library it covers (`rules/unistd`, `rules/vector`, `rules/pair`, ...). The
build picks up every `rules/*` directory that has at least one C or C++ rule
source; nothing has to be registered anywhere. A rule directory contains:

- `src.c`: rules for both C and C++ input (see
  [C and C++ sources](#c-and-c-sources)).
- `src.cpp`: rules for C++ input, for every standard.
- `src_cxxNN.cpp`, `src_until_cxxNN.cpp`, `src_cxxNN_until_cxxMM.cpp`: rules for
  a range of C++ standards (see [Standard versions](#standard-versions)).
- `*.h`: headers that the sources above include. The rule directory is on the
  include path of its own sources.
- `tgt_unsafe.rs`: the Rust side for the unsafe model.
- `tgt_refcount.rs`: the Rust side for the reference counting model (optional,
  see [Model layering](#model-layering)).
- `shim_refcount.rs`, `shim_unsafe.rs`: Rust support code for the rules, per
  model (optional, see [Shims](#shims)).

Two subdirectories of `rules/` are not rule directories: `rules/src/`, the
sources of the `rules` crate, and `rules/requirements/` (see
[Requirements](#requirements)).

A rule is a pair of same-named declarations on the two sides. Names determine
the rule kind:

- `f1`, `f2`, ... are _expression rules_: they map a C++ call, member access,
  constructor, operator, or constant to a Rust expression.
- `t1`, `t2`, ... are _type rules_: they map a C++ type to a Rust type.

A rule name is the letter `f` or `t` followed by decimal digits only. A rule is
identified by its directory and its name (`pair/f2`), so a name must be used
once across all the source files of a directory. Numbers need not be
consecutive.

## What a C or C++ source file may contain

Every top-level declaration of a rule source file must be a rule. The only
exceptions are `#include`s, preprocessor directives, and the two namespaces
`cpp2rust_requirements` and `cpp2rust_concepts`. Anything else, for example a
helper function, a `using namespace`, or a `struct`, is rejected:

```text
ERROR: declaration 'helper' in rule dir pair is not a rule
```

Only the source text of each rule is kept, not the file. A rule must therefore
not depend on other declarations of its file (another rule, a macro defined in
the file, a `using`), and must spell every name it uses fully qualified. The
`#include`s serve only to parse the file when it is indexed: when a rule is
used, its text is appended to the translation unit of the input program, where
the declarations it names are already visible because the input used them.

A C++ rule is parsed inside `namespace cpp2rust_rules::cpp2rust_rules_<dir>`. A
C rule `fN` is parsed under the name `cpp2rust_rules_<dir>_fN`.

## Expression rules

On the C++ side, an `fN` rule is a function, or a function template, whose body
is exactly one `return` statement. The returned expression is the pattern: the
construct it uses (the function, method, constructor, operator, enum constant,
or macro) is what the rule translates. The function parameters stand for the
arguments at the use site, in order; their names are free.

```cpp
// rules/unistd/src.c
int f4(const char *pathname) { return unlink(pathname); }
```

Any other body is rejected:

```text
ERROR: body of rule 'f4' in rule dir unistd is not a single return statement
```

An `fN` rule may also be a variable that is a pointer to a function, which is
how C-variadic functions are named:

```c
// rules/fcntl/src.c
int (*f1)(int, int, ...) = fcntl;
```

On the Rust side, the same-named function gives the replacement expression.
Parameters must be named `a0`, `a1`, ... and correspond positionally to the C++
parameters:

```rust
// rules/unistd/tgt_unsafe.rs
unsafe fn f4(a0: *const libc::c_char) -> i32 {
    libc::unlink(a0)
}
```

```rust
// rules/unistd/tgt_refcount.rs
fn f4(a0: Ptr<i8>) -> i32 {
    match a0.with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    }
}
```

When the converter encounters `unlink(x)` in the input, it emits the rule body
with the translated `x` substituted for `a0`.

Template parameters are named `T1`, `T2`, ... on both sides. On the C++ side
they may be type or non-type parameters; on the Rust side, type or `const`
generics, with their trait bounds:

```cpp
// rules/pair/src.cpp
template <typename T1, typename T2>
std::pair<T1, T2> f2(const std::pair<T1, T2> &a0) {
  return std::pair<T1, T2>(a0);
}
```

```rust
// rules/pair/tgt_unsafe.rs
unsafe fn f2<T1: CopyConstructible, T2: CopyConstructible>(
    ret: *mut (T1, T2),
    a0: LvalueRef<Const<(T1, T2)>>,
) {
    Constructor::construct(ret, (a0,))
}
```

The example also shows `ret`, the one parameter name other than `aN` that is
allowed: a rule that constructs its result in storage that the caller provides
takes it as a first parameter named `ret` and returns `()`. See
[Writing Rules](./writing-rules.md) for when to use it.

## Type rules

On the C++ side, a `tN` rule is a type alias (`using`, `typedef`, or an alias
template). On the Rust side, it is a _zero-argument function_ whose return type
is the mapped Rust type and whose body is a single expression, the initializer
of a default value of that type:

```cpp
// rules/pair/src.cpp
template <typename T1, typename T2> using t1 = std::pair<T1, T2>;
```

```rust
// rules/pair/tgt_unsafe.rs
fn t1<T1: DefaultConstructible, T2: DefaultConstructible>() -> (T1, T2) {
    (<T1>::default_constructed(), <T2>::default_constructed())
}
```

The body of a type rule must not contain statements, only the tail expression.

## Names in Rust target files

`rule-preprocessor` treats every function of a `tgt_*.rs` file, at any nesting
depth, whose name starts with `f` as an expression rule and every one whose
name starts with `t` as a type rule. It ignores all other items. A helper
function in a target file must therefore not have a name that starts with `f` or
`t`; in practice target files hold only rules and `use` declarations, and
helpers go into [shims](#shims).

A function of an `extern` block is a rule too: it declares that the C function
is called directly, with the arguments as they are.

```rust
// rules/fcntl/tgt_unsafe.rs
unsafe extern "C" {
    fn f1(a0: i32, a1: i32, ...) -> i32;
}
```

A rule function may be gated with `#[cfg(target_os = "...")]` or
`#[cfg(target_arch = "...")]`; it is dropped if the condition does not hold on
the host. Only `linux` and `macos`, and `x86_64` and `x86`, are supported
values, and no other `cfg` predicate is. The C++ side uses `#if` for the same
purpose.

## Model layering

When translating with the unsafe model, the converter takes the Rust side of
rule `<dir>/<name>` from `ir_unsafe.json`. When translating with the reference
counting model, it takes it from `ir_refcount.json` if that file has the rule,
and from `ir_unsafe.json` otherwise. This holds for expression rules and type
rules alike.

This means `tgt_refcount.rs` only needs to contain the rules that _differ_ from
the unsafe model. For example, the `__builtin_mul_overflow` rule in
`rules/builtin` has a pointer out-parameter (`a2` below), so the two models
translate it differently: in the unsafe model `a2` is a raw `*mut i64` written
through a deref, while in the refcount model it is a `Ptr<i64>` written through
`Ptr::write`:

```rust
// rules/builtin/tgt_unsafe.rs
unsafe fn f9(a0: i64, a1: i64, a2: *mut i64) -> bool {
    let (val, ovf) = a0.overflowing_mul(a1);
    *a2 = val;
    ovf
}
```

```rust
// rules/builtin/tgt_refcount.rs
fn f9(a0: i64, a1: i64, a2: Ptr<i64>) -> bool {
    let (val, ovf) = a0.overflowing_mul(a1);
    a2.write(val);
    ovf
}
```

The other rules of the directory (byte swaps, `__builtin_expect`, ...) translate
identically in both models, so they appear only in `tgt_unsafe.rs` and the
refcount model inherits them. A directory where no rule needs a
refcount-specific translation can omit `tgt_refcount.rs` entirely.

The layering has three consequences, all of which are checked by
`rule-preprocessor`:

- An expression rule in `tgt_refcount.rs` that is token for token the same as
  the one in `tgt_unsafe.rs` is rejected; it must be removed.
- A rule in `tgt_unsafe.rs` that the refcount model inherits must not be
  `unsafe fn`. If the unsafe translation needs `unsafe`, the rule needs its own
  refcount version.
- A rule in `tgt_refcount.rs` must not be `unsafe fn`.

A rule that has a C++ side but no Rust side in the model being translated is a
fatal error of the converter (`rule has no target`), raised when a translation
unit first uses the rule.

## C and C++ sources

`src.c` is parsed twice: once as C, for C input programs, and once as C++11,
for C++ input programs. Its rules therefore apply to both languages, and the
file must compile as both. `src.cpp` and the `src_*.cpp` files are parsed as
C++ only.

Some libc functions have _different signatures in C and C++_. For example, C
has a single `char *strchr(const char *, int)`, while C++ replaces it with
const-correct overloads such as `const char *strchr(const char *, int)`. In
that case the C rule is guarded with `#ifndef __cplusplus` and the C++ rule goes
into `src.cpp`, under a different name:

```c
// rules/cstring/src.c
#ifndef __cplusplus
char *f5(const char *a0, int a1) { return (strchr)(a0, a1); }
#endif
```

```cpp
// rules/cstring/src.cpp
const char *f6(const char *a0, int a1) { return strchr(a0, a1); }
```

The Rust side does not distinguish the two languages: `f5` and `f6` are two
functions of the same `tgt_*.rs` files.

## Standard versions

The file name of a C++ rule source selects the range of C++ standards that its
rules are loaded for, and the standard that the file is parsed as when it is
indexed:

| File name                   | Loaded for          | Parsed as |
| --------------------------- | ------------------- | --------- |
| `src.cpp`, `src.c`          | every standard      | C++11     |
| `src_cxxNN.cpp`             | C++NN and later     | C++NN     |
| `src_until_cxxMM.cpp`       | before C++MM        | C++11     |
| `src_cxxNN_until_cxxMM.cpp` | C++NN up to, not including, C++MM | C++NN |

`NN` and `MM` are the two-digit numbers of a standard: 11, 14, 17, 20, 23, 26.
An input compiled as an older standard than C++11 counts as C++11. Any other
file name that starts with `src_` and ends with `.cpp` is rejected
(`ERROR: unexpected rule file ...`).

```cpp
// rules/new/src_cxx17.cpp
template <typename T1> T1 *f5(T1 *a0) { return std::launder(a0); }
```

A pair of `src_cxxNN.cpp` and `src_until_cxxNN.cpp` files expresses an API that
changed in C++NN. `rules/array` has the relational operators of `std::array` in
`src_until_cxx20.cpp` (`f15` to `f18`), and their C++20 form, with `operator<=>`
(`f20` to `f24`), in `src_cxx20.cpp`. The two files use different rule names,
and `tgt_*.rs` has a function for each of them.

Rule names are shared across all the files of a directory. Platform `#if`s are
fine in any file; `#if __cplusplus` is not needed to select a standard.

## Shims

`rules/<dir>/shim_refcount.rs` and `rules/<dir>/shim_unsafe.rs` hold the Rust
code that the rule targets of the directory need at run time and that is too large for a rule body: types, traits
and their implementations, helper functions. `shim_refcount.rs` holds what the refcount model uses and starts with
`#![forbid(unsafe_code)]`, so the compiler rejects any `unsafe` in it;
`shim_unsafe.rs` holds the code of the unsafe model. They are not part of the
`rules` crate. The build script of `libcc2rs` (`libcc2rs/build.rs`) compiles
each one as a private module of the `libcc2rs` crate, named
`rule_<dir>_refcount` or `rule_<dir>_unsafe`, and re-exports all of its public
items at the root of the crate:

```rust
// generated into libcc2rs for rules/pair/shim_refcount.rs
#[path = "<repo>/rules/pair/shim_refcount.rs"]
mod rule_pair_refcount;
#[allow(unused_imports)]
pub use rule_pair_refcount::*;
```

Consequences for the author of a shim:

- Inside `shim_refcount.rs`, `crate` is `libcc2rs`. The rest of the runtime library, and
  the public items of every other shim and requirement file, are reached with
  `use crate::...`:

  ```rust
  // rules/pair/shim_refcount.rs
  use crate::{Const, LvalueRef, Ptr, Value};

  pub trait TupleElement<const N: usize> {
      type Type;
      // ...
  }
  ```

- A public item `X` of a shim is `libcc2rs::X` for the rule targets and for the
  translated programs. Since every shim is re-exported at the same root, public
  names must be unique across all shims, all requirement files, and `libcc2rs`
  itself.
- A shim cannot use anything from a `tgt_*.rs` file: `libcc2rs` is built before
  the `rules` crate.
- The files must be named exactly `shim_refcount.rs` and `shim_unsafe.rs`, at
  most one of each per rule directory. A new one is picked up without any
  registration.
- The two files of a directory are separate modules: what `shim_unsafe.rs` uses
  from `shim_refcount.rs` must be `pub` or `pub(crate)`, and is named through
  `crate::`.

### The names of the two models

Both models live in the one `libcc2rs` crate. By convention, the item of the
refcount model has the plain name and that of the unsafe model has the suffix
`Unsafe` (`_unsafe` for functions): `CopyConstructible` and
`CopyConstructibleUnsafe`, `array_three_way` and `array_three_way_unsafe`.

The module `libcc2rs::unsafe_model` re-exports the whole root of the crate, and
on top of that gives the unsafe items their plain names
(`pub use crate::CopyConstructibleUnsafe as CopyConstructible;`). A
`tgt_unsafe.rs` starts with `use libcc2rs::unsafe_model::*;` and a
`tgt_refcount.rs` with `use libcc2rs::*;`, so that both spell a trait the same
way. The list of aliases in `unsafe_model` is written by hand in
`libcc2rs/src/lib.rs`; it is not generated from the shims. An unsafe item that
has no alias there is only reachable under its suffixed name.

## Requirements

A generic rule states what it needs from its type parameters as trait bounds,
such as `T1: CopyConstructible` above. `rules/requirements/` defines these
traits, in two halves that are named after the subclause of the C++ standard
that they come from:

- `rules/requirements/<section>.rs` has the Rust traits. Like a shim, each file
  is compiled as a private module of `libcc2rs`, named `requirement_<section>`
  with `.` and `-` replaced by `_`, and re-exported at the root of the crate.
  Everything said about shims above applies.
- `rules/requirements/<section>.cpp` has, for each trait, its _requirement_:
  C++ function templates that the converter instantiates with the types that a
  use of a rule binds to the trait, to check that the types meet the bound and
  to find the C++ functions that implement the trait for them.
  `<section>-cxxNN.cpp` is the same for requirements that only exist from C++NN
  on (`cmp-cxx20.cpp`); it is parsed as C++NN, and the others as C++11.

The two halves are matched by trait name only, not by file name: a `.cpp` file
needs no `.rs` file of the same name, and the other way around.

A requirement file has this shape:

```cpp
// rules/requirements/concepts.cpp
#pragma once

#include <type_traits>

#include "utility.requirements.cpp"

namespace cpp2rust_requirements {

// [concept.assignable]
namespace AssignableFrom {
template <class Self, class Rhs> Self &assign_from(Self &lhs, Rhs &&rhs) {
  return lhs = static_cast<Rhs &&>(rhs);
}
} // namespace AssignableFrom

} // namespace cpp2rust_requirements

namespace cpp2rust_concepts {

// [concept.copyconstructible]
namespace CopyConstructible {
template <class Self> void check(Self &a) {
  return MoveConstructible::check<Self>(a),
         cpp2rust_requirements::Constructor::construct<Self, const Self &>(a);
}
} // namespace CopyConstructible

} // namespace cpp2rust_concepts
```

The rules that the tools enforce:

- A requirement is a namespace named exactly as the Rust trait
  (`AssignableFrom`), directly inside one of the two top-level namespaces
  `cpp2rust_requirements` or `cpp2rust_concepts`. Anything else directly inside
  those two namespaces is rejected
  (`ERROR: <file> declares something outside a requirement`). Top-level
  declarations outside the two namespaces are ignored.
- The first template parameter of every template of a requirement stands for
  the type that implements the trait (`Self`), and the following ones for the
  type arguments of the trait, in order. A tuple argument of the trait
  (`Constructor<(A, B)>`) contributes one template argument per element, and an
  associated type binding (`Trait<Name = X>`) none.
- In `cpp2rust_requirements`, every function template directly inside the
  requirement must instantiate for the types of a use; otherwise translation
  stops with `the requirement is not met: <Trait>::<function><types>`. Each of
  these functions is a method of the trait that the converter implements for
  the types.
- In `cpp2rust_concepts`, a requirement is only instantiated, as a check. It
  produces no implementation; it is how a trait that has no methods of its own
  (`CopyConstructible`) states what it implies.
- A namespace nested inside a requirement holds function templates that may
  fail to instantiate, in which case they are skipped. In a nested namespace
  named `optional_clauses` they are only checks. In a nested namespace of any
  other name (`optional_members` by convention) they are methods that the
  trait provides by default, and that the implementation overrides if the type
  has the member.
- A requirement may be declared in several files, and in both top-level
  namespaces. All the declarations whose standard range includes that of the
  input are loaded.
- A requirement that refers to another one (`MoveConstructible::check` above)
  loads it as well. The `#include` of the other file is only there to parse the
  file when it is indexed, and `#pragma once` to allow it; as for rules, only
  the text of each requirement namespace is kept.

A requirement is loaded into a translation unit when a rule that the unit uses
has a bound on a trait of that name, in its Rust side for the model being
translated. A bound on a
trait that has no requirement is not checked against the C++ types.

Requirements may also be declared in a C++ rule source file, in the same two
namespaces, in which case they take the standard range of that file.

## The `rules` crate

The whole `rules/` tree is a single Rust crate, named `rules`. `rules/build.rs`
walks the tree, collects every file whose name starts with `tgt_` and ends with
`.rs`, and generates one module per file. Building the crate therefore
type-checks every rule body against the crates that rule targets may call into,
which are declared as dependencies in `rules/Cargo.toml`: `libcc2rs`, `libc`,
`nix`, `jiff`, and `xattr`.

`rule-preprocessor` then compiles the target files once more, one rule
directory at a time, as a crate of their own that has only the `tgt_*.rs` files
of that directory. A target file can therefore not refer to a target file of
another directory. The one item that both crates define at their root, besides
the target modules, is `pub struct OrphanRuleMarker;`
(`rules/src/orphan_rule_marker.rs`), which a target file names as
`crate::OrphanRuleMarker`.

`shim_refcount.rs` files and `rules/requirements/*.rs` are not part of the `rules` crate.
