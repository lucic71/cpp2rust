# Overview

Proving ownership in the presence of C++'s unrestricted aliasing is undecidable
in general, so `cpp2rust` does not try to satisfy Rust's borrow checker
statically. Its default output, the refcount model, moves Rust's ownership and
mutability checks to run time: reference counting stands in for static
ownership, and dynamic borrow checks for static mutability checks. This trades
some speed for safety, and it lets every program be translated.

`libcc2rs` is the runtime library where those checks live: a crate of auxiliary
types and functions, such as `Value<T>`, `Ptr<T>`, and `AnyPtr`, that translated
programs link against. Keeping this machinery in one library keeps the generated
refcount code free of `unsafe`.

Every Rust file `cpp2rust` emits imports the whole crate:

```rust
extern crate libcc2rs;
use libcc2rs::*;
```

A file translated with the unsafe model imports `libcc2rs::unsafe_model::*`
instead:

```rust
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
```

That module of `lib.rs` re-exports the whole crate, plus a list of `...Unsafe`
and `..._unsafe` names without their suffix (`LvalueRefUnsafe` as `LvalueRef`,
`object_unsafe!` as `object!`, `c_malloc_unsafe` as `c_malloc`,
`CxxVectorUnsafe` as `CxxVector`), so that the code of both models reads the
same. Each such name is listed there explicitly, whether it is defined in the
core or under `rules/`.

## The core and the rules

The crate is built from three sources, which all end up at the crate root, so
translated code and rules write `libcc2rs::Name` whatever the origin of `Name`:

	libcc2rs/src/*.rs
		The core: pointers, references, objects and their lifetime, struct
		fields, byte views, function pointers, variadic arguments, and the
		C runtime surface (heap, streams, descriptors, formatting, errno).
		These pages describe it.
	rules/requirements/<section>.rs
		The C++ requirement traits (Constructor, Destructible,
		CopyAssignable, ZeroInitialization, TriviallyCopyable, the
		comparison and operator traits, the type traits) and their generic
		impls, one file per section of the C++ standard (dcl.init.rs,
		concepts.rs, type.traits.rs, utility.requirements.rs, and so on).
	rules/<dir>/shim_refcount.rs, rules/<dir>/shim_unsafe.rs
		The types that library types are translated to (CxxVector, Map,
		CFile, Stat, the iterators, and so on) and the functions that rules
		call, next to the rules that use them.

`libcc2rs/build.rs` lists every `rules/<dir>/shim_refcount.rs`,
`rules/<dir>/shim_unsafe.rs` and `rules/requirements/*.rs` file, and writes
`rule_shims.rs` to the build output directory, which `lib.rs` includes. Each
file becomes a private module of the crate (`rule_<dir>_refcount`,
`rule_<dir>_unsafe` or `requirement_<section>`, with `.` and `-` in the name
turned into `_`) that is glob re-exported:

```rust
#[path = r#".../rules/vector/shim_refcount.rs"#]
mod rule_vector_refcount;
#[allow(unused_imports)]
pub use rule_vector_refcount::*;
#[path = r#".../rules/requirements/type.traits.rs"#]
mod requirement_type_traits;
#[allow(unused_imports)]
pub use requirement_type_traits::*;
```

So a shim or a requirement file is compiled as part of `libcc2rs`: it refers to
core items and to items of other shims through `crate::`, it can use
`pub(crate)` items of the core, and whatever it declares `pub` is visible to
translated code as `libcc2rs::Name`. The build script reruns when a rule
directory changes, so a rule directory is picked up as soon as it has a shim
file; a directory without one (such as `rules/cstring` or `rules/utility`) adds
nothing to the crate. Directories of `rules/` named `src`, `target` or `.git`
are skipped.

The dependency also runs the other way: the core uses requirement traits.
`Ptr::read` is bounded by `TriviallyCopyable`, `DestroyGuard` calls
`Destructible::destroy`, and `reference.rs` implements `Constructor`,
`CopyAssignable`, `Swappable` and the comparison traits for the reference types.

Names defined under `rules/` are not part of the core. These pages say so
wherever they mention one.

## Core source map

The refcounted pointer model:

| File             | Provides                                                                                                   | Page                                                 |
| ---------------- | ---------------------------------------------------------------------------------------------------------- | ---------------------------------------------------- |
| `rc.rs`          | `Value<T>`, `Ptr<T>`, `StrongPtr<T>`, `AsPointer`, `DecayPointer`, `ToOwnedOption`, `reorder`              | [Reference Counting](./rc.md)                        |
| `reference.rs`   | `LvalueRef`, `RvalueRef`, `Const`, `Volatile`, `Cv`, `ParameterObject`, the binding traits `ReferenceBinding`, `ConstReferenceBinding` and `ParameterObjectBinding`, and the `...Unsafe` twins | [References](./rc.md#references) |
| `object.rs`      | `object!`, `object_unsafe!`, `DestroyGuard`, `DestroyGuardUnsafe`                                          | [Objects](./rc.md#objects)                           |
| `field.rs`       | `Record`, `FieldPtr`, `field_ptr!`, `array_field_ptr!`, `field_ref!`, `field!`, `elem!`, `index!`, `array_elem!`, `vec_elem!`, `size_of_field!`, `offset_of_field!` | [Pointers to fields](./rc.md#pointers-to-fields) |
| `member_ptr.rs`  | `DataMemberPointer`, `Ptr::member`                                                                         | [Member pointers](./rc.md#member-pointers)           |
| `alloc.rs`       | `c_malloc`, `c_free`, `c_realloc`, `c_calloc`, `c_strdup` and their `_unsafe` twins                        | [The heap](./rc.md#the-heap)                         |
| `escape.rs`      | the integers that pointers are cast to (crate-private; reached through `to_int` and `from_int`)            | [Integer casts](./rc.md#integer-casts)               |
| `reinterpret.rs` | `ByteRepr`, and the byte views behind `reinterpret_cast`                                                   | [Type Reinterpretation](./reinterpret.md)            |
| `cstr.rs`        | `CChar`, string literals, the `string.h` memory functions and C string access on `Ptr<T: CChar>`           | [C Strings](./cstr.md)                               |
| `void.rs`        | `AnyPtr`, `ErasedPtr`                                                                                      | [void Pointers](./void.md)                           |
| `ptr_dyn.rs`     | `PtrDyn<dyn T>`, `StrongPtrDyn`, `Ptr::to_dyn`                                                             | [Virtual Classes](./ptr-dyn.md)                      |

Language-feature emulation, used by both models:

| File                | Provides                                                                                     | Page                                              |
| ------------------- | -------------------------------------------------------------------------------------------- | ------------------------------------------------- |
| `inc_dec.rs`        | `PrefixInc`, `PostfixInc`, `PrefixDec`, `PostfixDec` and the `Unsafe...` traits for raw pointers | [Increment and Decrement](./inc-dec.md)       |
| `iterators.rs`      | `CStringIterator`                                                                            | [Iterators](./iterators.md)                       |
| `fn_ptr.rs`         | `FnPtr<T>`, `Generic`, `AnyPtr::cast_fn`                                                     | [Function Pointers](./fn-ptr.md)                  |
| `fn_ptr_arg.rs`     | `FnPtrArg`, `ArgRepr`, `record_from_repr`                                                    | [Function Pointers](./fn-ptr.md#casts)            |
| `capture.rs`        | the copy, move and destroy helpers of `lambda!` captures (`libcc2rs::__capture`)             | [Lambdas](./fn-ptr.md#lambdas)                    |
| `va_args.rs`        | `VaArg`, `VaArgs`, `VaArgGet`, `va_record_get`                                               | [Variadic Functions](./va-args.md)                |
| `static_storage.rs` | `register_static_destructor`, `run_static_destructors`, `cpp2rust_exit`                      | [Objects](./rc.md#static-storage)                 |
| `rules.rs`          | `IgnoreRule`, a unit struct                                                                  |                                                   |

The OS and libc surface:

| File        | Provides                                                                                          | Page                                         |
| ----------- | ------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `io.rs`     | `c_stdin`/`c_stdout`/`c_stderr`, the `C_STDIN`/`C_STDOUT`/`C_STDERR` variables behind them, `cin`/`cout`/`cerr`, `fprintf`, `printf!`, `fprintf!`, `c_fread`, `c_fwrite`, `istream_get`, and the `_unsafe` twins | [I/O and Formatting](./io.md) |
| `format.rs` | `format_c`                                                                                        | [Formatting](./io.md#formatting)             |
| `fd.rs`     | `FdRegistry`                                                                                      | [File descriptors](./io.md#file-descriptors) |
| `compat.rs` | `cpp2rust_errno`, `cpp2rust_errno_unsafe`, `malloc_usable_size`                                   | [Compat Helpers](./compat.md)                |

Three hidden modules of `lib.rs` hold what the macros expand to and nothing that
translated code names itself: `__field` (for `#[derive(Record)]` and
`size_of_field!`), `__capture` (for `lambda!` and `lambda_unsafe!`) and
`__object` (for `object!`, `object_unsafe!` and `assign!`).

The proc macros, defined in `libcc2rs-macros/src` and re-exported by `lib.rs`:

- `goto_block!`, `goto!`, `switch!`: see [Control Flow Macros](./control-flow.md).
- `lambda!`, `lambda_unsafe!`: see [Lambdas](./fn-ptr.md#lambdas).
- `assign!`, `temporary!` and their `_unsafe` twins: see
  [Objects](./rc.md#objects).
- `operators!`, `operators_unsafe!`: implement the operator and comparison
  requirement traits for a type from one closure per operator.
- The derives `Record`, `ByteRepr`, `CppRecord`, `CppRecordUnsafe`, `VaArg`,
  `FnPtrArg`: see [Pointers to fields](./rc.md#pointers-to-fields),
  [derive(ByteRepr)](./reinterpret.md#derivebyterepr),
  [Variadic Functions](./va-args.md) and [Function Pointers](./fn-ptr.md).
- The derives named after requirement traits (`ZeroInitialization`,
  `DefaultConstructible`, `CopyConstructible`, `MoveConstructible`,
  `CopyAssignable`, `MoveAssignable`, `Memberwise`, `Swappable`, `Destructible`,
  `Trivial`, `TriviallyCopyable`, `TriviallyDefaultConstructible`,
  `TriviallyDestructible`, and their `...Unsafe` twins, and `TypeTraits`)
  implement those traits for a translated struct.

A translated class carries several of them at once:

```rust
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Buf {
    #[offset(0)]
    #[byte_size(8)]
    pub data: Ptr<i32>,
}
```

The [libc shims](./libc-shims.md) page describes shims under `rules/`, not the
core.

## Dependencies

The crate has these dependencies:

- `libcc2rs-macros` provides the proc macros listed above.
- `libc` and `nix` provide the raw and safe OS interfaces the shims wrap.
- `jiff` backs the time shims.
- `sprintf` backs `printf`-style formatting.
- `brotli` and `brotli-decompressor` back the shims of the `brotli` rule
  directory.
