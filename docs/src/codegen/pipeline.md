# The Translation Pipeline

<style>pre.mermaid { text-align: center; }</style>

```mermaid
flowchart TD
    driver["<b>cpp2rust</b><br/><code>cpp2rust/cpp2rust.cpp</code>"]
    lib["<b>TranspileSrc / TranspileDir</b><br/><code>cpp2rust/cpp2rust_lib.cpp</code>"]
    action["<b>FrontendAction</b><br/><code>cpp2rust/frontend_action.h</code>"]
    loader["<b>RulesLoader</b><br/><code>cpp2rust/converter/rules/rules_loader.cpp</code>"]
    consumer["<b>ASTConsumer</b><br/><code>cpp2rust/ast_consumer.cpp</code>"]
    conv["<b>Converter / ConverterRefCount</b><br/><code>cpp2rust/converter/</code>"]
    out["<b>output file</b><br/>rustfmt"]
    driver -->|"source or compilation database"| lib
    lib -->|"one per translation unit"| action
    action -->|"at the end of the unit's text"| loader
    loader -->|"rules and requirements, compiled with the unit"| consumer
    consumer --> conv
    conv -->|"rs_code"| out
```

## Command line

| Flag                 | Meaning                                                                                      |
| -------------------- | -------------------------------------------------------------------------------------------- |
| `--file=<path>`      | Translate one source file. A name ending in `.c` is compiled as C, anything else as C++.     |
| `--dir=<path>`       | Translate every file of the `compile_commands.json` in that directory into one output file.  |
| `-o <path>`          | The Rust output file. Required.                                                              |
| `--model=<model>`    | `unsafe` or `refcount`. The default is `refcount`.                                           |
| `--cxxflags=<flags>` | Extra compiler flags for `--file`, for example `--cxxflags="-std=c++23"`. Not allowed with `--dir`. |
| `--rules=<dir>`      | The rules directory (see [Loading and Matching](../rules/loading.md)).                       |
| `--verbose`          | Log what is loaded and instantiated.                                                         |

Each flag can be written with one or two dashes.

The two models share the whole pipeline and differ only in the converter
class: `Converter` for `unsafe`, which emits raw pointers and `unsafe fn`, and
`ConverterRefCount`, a subclass, for `refcount`, which emits safe code over
`Value<T>` and `Ptr<T>`. The output of either model is a single Rust file that
depends on the `libcc2rs` crate (and on `libc` in the unsafe model).

## The stages

1. `cpp2rust` (`cpp2rust/cpp2rust.cpp`) parses the flags, resolves the rules
   directory, and calls `TranspileSrc` for `--file` or `TranspileDir` for
   `--dir`.
2. `TranspileSrc` / `TranspileDir` (`cpp2rust/cpp2rust_lib.cpp`) run clang
   tooling over the source or over every file in `compile_commands.json`, with
   one `FrontendAction` per translation unit.
3. `FrontendAction` appends `#pragma cpp2rust_rules` to the text of the unit.
   When clang reaches the pragma, the whole program has been parsed. The
   rules loader then finishes the pending template instantiations, collects
   the library declarations that the program uses, and feeds clang the C++
   source of the matching rules and of the requirements they bound on, as
   more text of the same unit. For C++ this repeats until no new rule or
   requirement is needed. Finally it instantiates the requirement templates
   with the program's types (see
   [Requirement impls](./types/traits.md#requirement-impls)).
4. `ASTConsumer::HandleTranslationUnit` stops with `the translation unit and
   its loaded rules do not compile` if clang reported an error. Otherwise it
   loads the Rust side of the rules for the selected model and constructs a
   `Converter` or a `ConverterRefCount`.
5. The converter emits the file preamble if this is the first unit, then
   traverses the unit and appends Rust text to `rs_code`, followed by the
   requirement impls of the unit.
6. After the last unit the converter appends, in this order: the records that
   were referenced but never defined, the stubs for declared but undefined
   special members, the `impl Base for Derived` blocks of virtual methods, and
   `__cpp2rust_init_globals` (see [End of the file](#end-of-the-file)).
7. The driver writes `rs_code` to the `-o` path and runs `rustfmt` on it.

## The file preamble

The unsafe model starts the file with

```rust
#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
```

and the refcount model with

```rust
extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
```

Everything the converter and the rule targets name without a path must
therefore be exported from the root of `libcc2rs` for the refcount model, and
from `libcc2rs::unsafe_model` for the unsafe model.

`libcc2rs::unsafe_model` exists so that both models can emit one spelling. The
crate root defines the unsafe-model variant of an item with the suffix
`Unsafe` or `_unsafe` (`DestructibleUnsafe`, `LvalueRefUnsafe`,
`CppRecordUnsafe`, `object_unsafe!`, `assign_unsafe!`, `temporary_unsafe!`,
`lambda_unsafe!`), and `unsafe_model` re-exports each one under the plain name
(`Destructible`, `LvalueRef`, `CppRecord`, `object!`, `assign!`, `temporary!`,
`lambda!`). The converter always emits the plain name.

## main

The C++ `main` is renamed `main_0`, and a Rust `main` is emitted that
initializes the globals, calls it, and exits with its result:

```rust
// unsafe
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 { ... }
// refcount
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 { ... }
```

When `main` takes `argc` and `argv`, the Rust `main` builds them from
`std::env::args()`: a `Vec<*mut libc::c_char>` in the unsafe model, and in the
refcount model a `Value<Box<[Ptr<i8>]>>` over one `Value<Box<[i8]>>` holding
all the argument bytes, passed as `Ptr<Ptr<i8>>`.

A `main` without a final `return` returns `0`. Any other non-void function
whose body does not end with a `return` ends with
`panic!("ub: non-void function does not return a value")`.

## End of the file

```rust
// unsafe
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const count_0);
    std::cell::LazyCell::force(&*&raw const g_1);
}
// refcount
pub fn __cpp2rust_init_globals() {
    let _ = count_0.with(|_| ());
    let _ = g_1.with(|_| ());
}
```

`__cpp2rust_init_globals` forces the initializer of every global, as C++ runs
dynamic initializers before `main`. A global is
a `static mut` `std::cell::LazyCell` in the unsafe model and a
`thread_local!` `Value` in the refcount model:

```cpp
static int g = 3;
```

```rust
// unsafe
pub static mut g_1: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 3 });
// read as
(*std::cell::LazyCell::force_mut(&mut *&raw mut g_1))
// refcount
thread_local!(
    pub static g_1: Value<i32> = Rc::new(RefCell::new(3));
);
// read as
g_1.with(|rc| *rc.borrow())
```

The other end-of-file items are shown in
[Classes and Structs](./types/classes.md): records that are never defined,
`unreachable!` stubs for special members that are declared but never defined,
and the `impl Base for Derived` blocks.

## Gotchas

- Every unit is parsed with the platform flags from
  `cpp2rust/compat/platform_flags.h`, which put the
  [compat headers](../rules/compat.md) ahead of the system headers and set
  `-D_FORTIFY_SOURCE=0`, so macro-heavy libc APIs reach the converter as plain
  function calls.
- In `--dir` mode `__FILE__` is redefined to the file's basename, so the
  generated code does not embed the absolute paths of the build machine.
- The rules and the program are one translation unit. A rule or requirement
  that does not compile against the program's headers and flags stops the
  translation.
- The file preamble is emitted once, by the first unit; the bookkeeping that
  spans units (which declarations and records have already been emitted, the
  numbering of names) is kept in `static` members of `Converter`.
- A `static_assert` is emitted as `const _: () = assert!(cond);`.
- A failing `rustfmt` is reported as an error, but the unformatted file stays
  on disk for inspection.
