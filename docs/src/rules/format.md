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
the declarations it names are already visible because the input used them. The
only headers that are included ahead of the appended C++ rules are `<new>`,
`<type_traits>` and `<utility>`, and `<compare>` from C++20 on.

A C++ rule is parsed inside
`namespace cpp2rust_rules { namespace cpp2rust_rules_<dir> { ... } }`. A C rule
`fN` is parsed under the name `cpp2rust_rules_<dir>_fN`.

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

On the Rust side, the same-named function gives the expression that is emitted
for a use. Parameters must be named `a0`, `a1`, ... and correspond positionally
to the C++ parameters:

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
with the translated `x` substituted for `a0`. For `unlink("foo");` the two
models emit:

```rust
// unsafe model
libc::unlink((c"foo".as_ptr()));
```

```rust
// refcount model
match (decay_copy(Ptr::<Box<[i8]>>::from_string_literal(b"foo").bind_lvalue_const()))
    .with_c_bytes(|__path| nix::unistd::unlink(__path))
{
    Ok(()) => 0,
    Err(__e) => {
        libcc2rs::cpp2rust_errno().write(__e as i32);
        -1
    }
};
```

Template parameters are named `T1`, `T2`, ... on both sides. On the C++ side
they may be type or non-type parameters; on the Rust side, type or `const`
generics, with their trait bounds, which may also be written in a `where`
clause:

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
    ret: *mut CxxPair<T1, T2>,
    a0: LvalueRef<Const<CxxPair<T1, T2>>>,
) {
    Constructor::construct(ret, (a0,))
}
```

The example also shows `ret`, the one parameter name other than `aN` and `va`
that is allowed: a rule whose result C++ builds in storage that the caller
provides takes a pointer to that storage as a first parameter named `ret`, and
returns `()`. The pointer is a `*mut T` in the unsafe model and a `Ptr<T>` in
the refcount model. For `std::pair<S, int> q(p);` the unsafe model emits:

```rust
object!(q, (CxxPair<S, i32>), |q| Constructor::construct(
    (q),
    ((&p).bind_lvalue_const(),)
));
```

See [Conventions](./conventions.md#parameter-types) for which rules take `ret`
and how each kind of C++ parameter is passed, and
[Writing Rules](./writing-rules.md#constructors) for examples.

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
fn t1<T1: DefaultConstructible, T2: DefaultConstructible>() -> CxxPair<T1, T2> {
    CxxPair {
        first: <T1>::default_constructed(),
        second: <T2>::default_constructed(),
    }
}
```

The body of a type rule must not contain statements, only the tail expression:

```text
Type rules mustn't contain anything in the body besides the tail expression
```

Two forms of the return type have a meaning of their own:

- A return type that is one of the generics of the rule maps the C++ type to
  whatever that template argument maps to. The body is never used:

  ```cpp
  // rules/pair/src.cpp
  template <typename T1, typename T2>
  using t2 = typename std::tuple_element<0, std::pair<T1, T2>>::type;
  ```

  ```rust
  // rules/pair/tgt_unsafe.rs
  fn t2<T1>() -> T1 {
      unimplemented!()
  }
  ```

  With these two rules `std::tuple_element<0, std::pair<int, long>>::type` is
  `i32`.

- When the return type ends with generics of the rule
  (`CxxVector<T1, T2>`), and a use of the C++ type leaves the corresponding
  template arguments to their defaults, the Rust type is spelled without them.
  `rules/vector` maps `std::vector<T1, T2>` to `CxxVector<T1, T2>`, and
  `std::vector<int>` is translated to `CxxVector<i32>`. The Rust type must
  therefore declare the same defaults.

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
    fn f2(a0: *const i8, a1: i32, ...) -> i32;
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

Most other rules of the directory (byte swaps, `__builtin_expect`, ...)
translate identically in both models, so they appear only in `tgt_unsafe.rs`
and the refcount model inherits them. A directory where no rule needs a
refcount-specific translation can omit `tgt_refcount.rs` entirely
(`rules/cctype`, `rules/cmath`, `rules/stdint`, ...).

The layering has these consequences, which `rule-preprocessor` checks:

- A rule in `tgt_unsafe.rs` that the refcount model inherits must not be
  `unsafe fn`. If the unsafe translation needs `unsafe`, the rule needs its own
  refcount version:

  ```text
  <name> (<file>): the refcount model uses this rule, so it must not be unsafe
  ```

- A rule in `tgt_refcount.rs` must not be `unsafe fn`; the same message is
  given.

A rule that has a C++ side but no Rust side in the model being translated stops
the converter (`rule has no target`) when a translation unit first uses the
rule.

## C and C++ sources

`src.c` is parsed twice: once as C, for C input programs, and once as C++11,
for C++ input programs. Its rules therefore apply to both languages, and the
file must compile as both. `src.cpp` and the `src_*.cpp` files are parsed as
C++ only.

Some libc functions have _different signatures in C and C++_. For example, C
has a single `char *strchr(const char *, int)`, while C++ declares
const-correct overloads instead, such as
`const char *strchr(const char *, int)`. In that case the C rule is guarded
with `#ifndef __cplusplus` and the C++ rule goes into `src.cpp`, under a
different name:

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

```rust
// rules/cstring/tgt_unsafe.rs
unsafe fn f5(a0: *const libc::c_char, a1: i32) -> *mut libc::c_char {
    libc::strchr(a0, a1)
}

unsafe fn f6(a0: *const libc::c_char, a1: i32) -> *const libc::c_char {
    (libc::strchr(a0, a1) as *const libc::c_char)
}
```

Without the guard, a rule of `src.c` and a rule of `src.cpp` for the same
function would both match a C++ use, which stops the translation:

```text
LLVM ERROR: use matches several rules, none more specialized
```

## Standard versions

The file name of a C++ rule source selects the range of C++ standards that its
rules are loaded for, and the standard that the file is parsed as when it is
indexed:

| File name                   | Loaded for                        | Parsed as |
| --------------------------- | --------------------------------- | --------- |
| `src.cpp`, `src.c`          | every standard                    | C++11     |
| `src_cxxNN.cpp`             | C++NN and later                   | C++NN     |
| `src_until_cxxMM.cpp`       | before C++MM                      | C++11     |
| `src_cxxNN_until_cxxMM.cpp` | C++NN up to, not including, C++MM | C++NN     |

`NN` and `MM` are the two-digit numbers of a standard: 11, 14, 17, 20, 23, 26.
An input compiled as an older standard than C++11 counts as C++11. Any other
file name that starts with `src_` and ends with `.cpp` is rejected
(`ERROR: unexpected rule file ...`).

```cpp
// rules/new/src_cxx17.cpp
template <typename T1> T1 *f5(T1 *a0) { return std::launder(a0); }
```

A pair of `src_cxxNN.cpp` and `src_until_cxxNN.cpp` files expresses an API that
changed in C++NN. `rules/vector` has the relational operators of `std::vector`
in `src_until_cxx20.cpp` (`f127` to `f131`), and their C++20 form, with
`operator<=>` (`f132` to `f137`), in `src_cxx20.cpp`. The two files use
different rule names, and `tgt_*.rs` has a function for each of them.

Rule names are shared across all the files of a directory. Platform `#if`s are
fine in any file; `#if __cplusplus` is not needed to select a standard.

## Shims

`rules/<dir>/shim_refcount.rs` and `rules/<dir>/shim_unsafe.rs` hold the Rust
code that the rule targets of the directory need at run time and that is too
large for a rule body: types, traits and their implementations, helper
functions. `shim_refcount.rs` holds what the refcount model uses and starts
with `#![forbid(unsafe_code)]`, so the compiler rejects any `unsafe` in it;
`shim_unsafe.rs` holds the code of the unsafe model. They are not part of the
`rules` crate. The build script of `libcc2rs` (`libcc2rs/build.rs`) compiles
each one as a private module of the `libcc2rs` crate, named
`rule_<dir>_refcount` or `rule_<dir>_unsafe`, and re-exports all of its public
items at the root of the crate:

```rust
// generated into libcc2rs for rules/pair/shim_refcount.rs
#[path = r#"<repo>/rules/pair/shim_refcount.rs"#]
mod rule_pair_refcount;
#[allow(unused_imports)]
pub use rule_pair_refcount::*;
```

Consequences for the author of a shim:

- Inside a shim, `crate` is `libcc2rs`. The rest of the runtime library, and
  the public items of every other shim and requirement file, are reached with
  `use crate::...`:

  ```rust
  // rules/pair/shim_refcount.rs
  #![forbid(unsafe_code)]

  use crate::{
      AssignableFrom, ByteRepr, Const, ConstReferenceBinding, Constructor, CppRecord, ForwardLvalue,
      LvalueRef, Ptr, ReferenceBinding, RvalueRef,
  };

  #[repr(C)]
  #[derive(CppRecord)]
  #[byte_size(std::mem::size_of::<Self>().max(1))]
  pub struct CxxPair<T1, T2> {
      #[offset(std::mem::offset_of!(Self, first))]
      pub first: T1,
      #[offset(std::mem::offset_of!(Self, second))]
      pub second: T2,
  }
  ```

- A public item `X` of a shim is `libcc2rs::X` for the rule targets and for the
  translated programs. Since every shim is re-exported at the same root, public
  names must be unique across all shims, all requirement files, and `libcc2rs`
  itself.
- A shim cannot use anything from a `tgt_*.rs` file: `libcc2rs` is built before
  the `rules` crate.
- The files must be named exactly `shim_refcount.rs` and `shim_unsafe.rs`, at
  most one of each per rule directory. One that is added is picked up without
  any registration.
- The two files of a directory are separate modules: what `shim_unsafe.rs` uses
  from `shim_refcount.rs` must be `pub` or `pub(crate)`, and is named through
  `crate::`.

### The names of the two models

Both models live in the one `libcc2rs` crate. By convention, the item of the
refcount model has the plain name and that of the unsafe model has the suffix
`Unsafe` (`_unsafe` for functions and macros): `CxxPair` and `CxxPairUnsafe`,
`CopyConstructible` and `CopyConstructibleUnsafe`, `copy_constructed` and
`copy_constructed_unsafe`.

The module `libcc2rs::unsafe_model` re-exports the whole root of the crate, and
on top of that gives the unsafe items their plain names
(`pub use crate::CxxPairUnsafe as CxxPair;`). A `tgt_unsafe.rs` that needs
these items starts with `use libcc2rs::unsafe_model::*;` and a
`tgt_refcount.rs` with `use libcc2rs::*;`, so that both spell a type or a trait
the same way. The translated programs do the same. The list of aliases in
`unsafe_model` is written by hand in `libcc2rs/src/lib.rs`; it is not generated
from the shims. An unsafe item that has no alias there is only reachable under
its suffixed name.

## Requirements

A generic rule states what it needs from its type parameters as trait bounds,
such as `T1: CopyConstructible` above. `rules/requirements/` defines these
traits, in two halves that are named after the subclause of the C++ standard
that they come from:

- `rules/requirements/<section>.rs` has the Rust traits, for both models. Like
  a shim, each file is compiled as a private module of `libcc2rs`, named
  `requirement_<section>` with a `_` for each `.` and `-`, and re-exported at
  the root of the crate. Everything said about shims above applies.
- `rules/requirements/<section>.cpp` has, for each trait, its _requirement_:
  C++ templates that the converter instantiates with the types that a use of a
  rule binds to the trait, to check that the types meet the bound and to find
  the C++ functions that implement the trait for them. `<section>-cxxNN.cpp` is
  the same for requirements that only exist from C++NN on (`cmp-cxx20.cpp`); it
  is parsed as C++NN, and the others as C++11.

The two halves are matched by trait name only, not by file name: a `.cpp` file
needs no `.rs` file of the same name (`over.oper.cpp`), and the other way
around (`dcl.init.rs`).

A requirement file has this shape:

```cpp
// rules/requirements/concepts.cpp
#pragma once

#include <new>
#include <type_traits>

#include "cmp.cpp"
#include "type.traits.cpp"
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

// [concept.moveconstructible]
namespace MoveConstructible {
template <class Self> void check(Self &a) {
  return Destructible::check<Self>(),
         cpp2rust_requirements::Constructor::construct<Self, Self &&>(
             static_cast<Self &&>(a));
}
} // namespace MoveConstructible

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
  (`Constructor<(A, B)>`) contributes one template argument per element. An
  associated type binding (`Trait<Name = X>`) and the argument
  `OrphanRuleMarker` contribute none.
- In `cpp2rust_requirements`, every function template directly inside the
  requirement must instantiate for the types of a use; otherwise translation
  stops with `the requirement is not met: <Trait>::<function><types>`. Each of
  these functions is a method of the trait. Its body is one statement: a
  `return`, an expression, or the declaration of one object.
- An alias template directly inside a requirement is an associated type of the
  trait. A bound of a rule refers to it as `<T1 as Trait>::Name`:

  ```cpp
  // rules/requirements/type.traits.cpp
  namespace Decay {
  template <class Self> using Type = typename std::decay<Self>::type;
  } // namespace Decay
  ```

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

A requirement is loaded into a C++ translation unit when a rule that the unit
uses has a bound on a trait of that name, in its Rust side for the model being
translated. A bound on a trait that has neither a requirement nor a concept is
not checked against the C++ types. A bound whose type is a C++ reference is not
checked either, and a `DefaultConstructible` bound of a type rule is only
checked where the program builds a default value of the type.

Requirements may also be declared in a C++ rule source file, in the same two
namespaces, in which case they take the standard range of that file.

### What a requirement produces

Take the rule `pair/f2` above, whose bounds are `T1: CopyConstructible` and
`T2: CopyConstructible`, and this input:

```cpp
struct S {
  int v;
  S(int v) : v(v) {}
  S(const S &o) : v(o.v + 1) {}
};

int main() {
  S s(1);
  const std::pair<S, int> p(s, 2);
  std::pair<S, int> q(p);
  return q.first.v;
}
```

The copy of `p` uses `pair/f2` with `T1 = S`, so the converter instantiates
`cpp2rust_concepts::CopyConstructible::check<S>`. That function calls
`Constructor::construct<S, const S &>` and, through `MoveConstructible`,
`Constructor::construct<S, S &&>`, which are requirements too. For a class of
the input program, the converter translates each instantiated function of
`cpp2rust_requirements` into a method of an implementation of the trait
(refcount model):

```rust
impl Constructor<(LvalueRef<Const<Self>>,)> for S {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        S::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for S {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        S::constructor_2(
            __return.clone(),
            ((args.as_pointer()).clone()).bind_lvalue_const(),
        );
    }
}
```

`S` has no move constructor, so both call the copy constructor, as overload
resolution in C++ does. The implementations for the types that are not classes
of the input program (`int`, `std::pair<S, int>`) are not generated: they come
from `libcc2rs`, that is, from the requirement `.rs` files and the shims.

If a type does not meet a bound, the instantiation fails and translation stops.
With `S(S &&) = delete;` added to `S`:

```text
<cpp2rust-rules>:17:8: error: call to deleted constructor of 'S'
   17 |   Self t(static_cast<Args &&>(args)...);
      |        ^ ~~~~~~~~~~~~~~~~~~~~~~~~~~
<cpp2rust-rules>:110:46: note: in instantiation of function template specialization 'cpp2rust_requirements::Constructor::construct<S, S &&>' requested here
  110 |          cpp2rust_requirements::Constructor::construct<Self, Self &&>(
      |                                              ^
<cpp2rust-rules>:118:29: note: in instantiation of function template specialization 'cpp2rust_concepts::MoveConstructible::check<S>' requested here
  118 |   return MoveConstructible::check<Self>(a),
      |                             ^
<cpp2rust-rules>:117:28: note: in instantiation of function template specialization 'cpp2rust_concepts::CopyConstructible::check<S>' requested here
  117 | template <class Self> void check(Self &a) {
      |                            ^
y.cpp:7:3: note: 'S' has been explicitly marked deleted here
    7 |   S(S &&) = delete;
      |   ^
LLVM ERROR: the translation unit and its loaded rules do not compile
```

`<cpp2rust-rules>` is the name of the buffer that holds the rules and
requirements appended to the translation unit.

### `OrphanRuleMarker`

A rule that forwards arguments to a trait adds `OrphanRuleMarker` as the last
argument of the bound:

```rust
// rules/pair/tgt_unsafe.rs
unsafe fn f7<
    T1: ConstructibleFrom<T3, OrphanRuleMarker>,
    T2: ConstructibleFrom<T4, OrphanRuleMarker>,
    T3,
    T4,
>(
    ret: *mut CxxPair<T1, T2>,
    a0: T3,
    a1: T4,
) {
    T1::construct_from(&raw mut (*ret).first, a0);
    T2::construct_from(&raw mut (*ret).second, a1)
}
```

At a use, the converter either passes the object that the forwarded arguments
construct, when constructing it only sets its value, or passes the arguments
as a tuple and generates the implementation of the trait for their types. It
generates that implementation whatever the type that implements the trait is,
also one that the program does not define. The marker is a type that the
translated program declares itself, which is what lets it implement a trait of
`libcc2rs` there. For `std::pair<S, int> p(s, 2);` with the `S` above, the
unsafe model emits:

```rust
object!(p, (CxxPair<S, i32>), |p| {
    <S as ConstructibleFrom<_, _>>::construct_from(
        &raw mut (*(p)).first,
        (<LvalueRef<S>>::bind(&mut s),),
    );
    <i32 as ConstructibleFrom<_, _>>::construct_from(&raw mut (*(p)).second, 2)
});
```

```rust
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(LvalueRef<Self>,), OrphanRuleMarker> for S {
    unsafe fn construct_from(mut p: *mut Self, __args: (LvalueRef<Self>,)) {
        let (mut args,) = __args;
        &({
            let __p: *mut Self = ((p as *const ::libc::c_void).cast_mut()).cast();
            S::constructor_2(__p, (args.as_ptr() as *mut Self).bind_lvalue_const());
            __p
        });
    }
}
```

In a target file the name is `crate::OrphanRuleMarker` (see
[The `rules` crate](#the-rules-crate)). See
[Writing Rules](./writing-rules.md#constructing-from-forwarded-arguments).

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

The shim files and `rules/requirements/*.rs` are not part of the `rules` crate.
