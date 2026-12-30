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

| Flag                 | Meaning                                                                                             |
| -------------------- | --------------------------------------------------------------------------------------------------- |
| `--file=<path>`      | Translate one source file. A name ending in `.c` is compiled as C, anything else as C++.            |
| `--dir=<path>`       | Translate every file of the `compile_commands.json` in that directory into one output file.         |
| `-o <path>`          | The Rust output file. Required.                                                                     |
| `--model=<model>`    | `unsafe` or `refcount`. The default is `refcount`.                                                  |
| `--cxxflags=<flags>` | Extra compiler flags for `--file`, for example `--cxxflags="-std=c++23"`. Not allowed with `--dir`. |
| `--rules=<dir>`      | The rules directory (see [Loading and Matching](../rules/loading.md)).                              |
| `--verbose`          | Enable verbose logging, which includes the text of the rules loaded for each unit.                  |

Each flag can be written with one or two dashes. Exactly one of `--file` and
`--dir` must be given.

Without `--rules` the driver looks for a directory that holds rule IR files
(`ir_unsafe.json` or `ir_refcount.json` in some subdirectory): first `./rules`,
then `rules` in the parent of the executable's directory. The converter itself
reads the rule index (`c.json`, `cpp.json`) and the rule IR from the
`rules_index` and `rules` directories of the build tree, whose paths are
compiled into it.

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
   handler of the pragma (`RulesLoader::PragmaHandler`) then finishes the
   pending template instantiations, collects the library declarations that
   the program uses, and feeds clang the C++ source of the matching rules and
   of the requirements they bound on, as more text of the same unit. For C++
   this text ends with the pragma again, so the handler runs once more: it
   instantiates the requirement templates with the types of the uses found
   so far, scans the bodies of these instantiations for further library uses,
   and loads the rules and requirements that they need. This repeats until a
   round loads no text and makes no instantiation. For C there is one round.
4. `ASTConsumer::HandleTranslationUnit` stops with `the translation unit and
   its loaded rules do not compile` if clang reported an error. Otherwise it
   loads the Rust side of the rules for the selected model and constructs a
   `Converter` or a `ConverterRefCount`.
5. The converter emits the file preamble if this is the first unit, then
   traverses the unit and appends Rust text to `rs_code`, followed by the
   requirement impls of the unit (see [Traits](./types/traits.md)).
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
`RvalueRefUnsafe`, `ParameterObjectUnsafe`, `CppRecordUnsafe`,
`object_unsafe!`, `assign_unsafe!`, `temporary_unsafe!`, `lambda_unsafe!`),
and `unsafe_model` re-exports each one under the plain name (`Destructible`,
`LvalueRef`, `RvalueRef`, `ParameterObject`, `CppRecord`, `object!`,
`assign!`, `temporary!`, `lambda!`), next to everything else of the crate
root. The converter always emits the plain name.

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
all the argument bytes, passed as `Ptr<Ptr<i8>>`:

```rust
// unsafe
pub fn main() {
    let mut args: Vec<Vec<u8>> = std::env::args()
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args
        .iter()
        .map(|arg| arg.as_ptr() as *mut libc::c_char)
        .collect();
    argv.push(::std::ptr::null_mut());
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, argv.as_mut_ptr()) as i32)
    }
}
unsafe fn main_0(mut argc: i32, mut argv: *mut *mut libc::c_char) -> i32 { ... }
```

A `main` without a final `return` ends with `0`. Any other non-void function
whose body does not end with a `return` ends with
`panic!("ub: non-void function does not return a value")`.

## End of the file

For

```cpp
struct Opaque;
struct Decl {
  Decl(const Decl &);
  ~Decl();
  Decl &operator=(const Decl &);
  int x;
};
struct Base { virtual int get() = 0; };
struct Derived : Base {
  int v;
  int get() override { return v; }
};
int count = 3;
static int g = count + 1;
int use(Opaque *o, Decl *d, Base *b) { return b->get(); }
```

the unsafe model ends the file with

```rust
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct Opaque;
impl CopyAssignable for Decl {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("Decl::copy_assign is never defined")
    }
}
impl Destructible for Decl {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("Decl::destroy is never defined")
    }
}
unsafe impl Base for Derived {
    unsafe fn get(&mut self) -> i32 {
        return self.v;
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const count_0);
    std::cell::LazyCell::force(&*&raw const g_1);
}
```

and the refcount model with

```rust
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct Opaque;
impl CopyAssignable for Decl {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("Decl::copy_assign is never defined")
    }
}
impl Destructible for Decl {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("Decl::destroy is never defined")
    }
}
impl Base for Derived {
    fn get(&mut self) -> i32 {
        return { self.v };
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = count_0.with(|_| ());
    let _ = g_1.with(|_| ());
}
```

The four parts are:

- A record that is mentioned but defined in no unit (`Opaque`) becomes a unit
  struct, so that pointers to it still have a type.
- A copy assignment operator, move assignment operator or destructor that a
  class declares and no unit defines (`Decl::operator=`, `Decl::~Decl`)
  becomes a trait impl whose method is `unreachable!`, so that code bounded
  on the trait still compiles.
- The `impl Base for Derived` blocks hold the virtual methods that a class
  overrides (see [Classes and Structs](./types/classes.md)).
- `__cpp2rust_init_globals` forces the initializer of every namespace-scope
  variable and static data member, as C++ runs dynamic initializers before
  `main` (see [Global Variables](./globals.md)).

These parts are emitted after the last unit because they depend on all units:
a record or a special member may be defined by a later unit than the one that
first mentions it.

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
  spans units (which declarations, globals and records have already been
  emitted, the numbering of names) is kept in `static` members of `Converter`
  and in function-local statics.
- A `static_assert` is emitted as `const _: () = assert!(cond, "...");`,
  where the condition is translated if Rust can evaluate it in a constant
  and is otherwise the literal `true` or `false` that clang computed.
- An expression that clang could not type (a `RecoveryExpr`) stops the
  translation.
- A failing `rustfmt` is reported as an error, but the unformatted file stays
  on disk for inspection.
