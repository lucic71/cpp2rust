# Special-cased Library Types

Library types are translated by [type rules](../../rules/overview.md), and
the converter does nothing for them beyond applying the rule. It has no code
that knows a library type or function by name: their types, constructors,
methods, operators, default values and destruction all come from rules and
from the requirement impls that connect them to user classes (see
[Traits](./traits.md)).

The converter's part in the declaration of a variable of a library type is
the declaration form. `object!` declares zero-initialized storage, runs the
initializer on a pointer to it, and adds a guard that destroys the object
when the block ends. The text of the initializer comes from the Rust target
of the rule of the constructor or of the initializing call. The Rust type
that a rule maps such a type to must therefore implement `ZeroInitialization`
and `Destructible`.

The few library entities that the converter does treat specially are listed
below.

## `__builtin_is_constant_evaluated`

A call to `__builtin_is_constant_evaluated` is emitted as the literal `true`
or `false`, according to whether the converter is translating a
constant-evaluated expression:

```cpp
constexpr int pick() { return __builtin_is_constant_evaluated() ? 1 : 2; }
```

```rust
pub unsafe fn pick_0() -> i32 {
    return if false { 1 } else { 2 };
}
```

## Pointers to library functions

Taking the address of a library function that has a rule yields the name
`c_<function>`, a function that the runtime library must provide under that
name in both models:

```cpp
size_t (*len)(const char *) = strlen;
```

```rust
// unsafe
let mut len: Option<unsafe fn(*const libc::c_char) -> usize> =
    (Some(c_strlen as unsafe fn(*const libc::c_char) -> usize)
        as Option<unsafe fn(*const libc::c_char) -> usize>);
// refcount
let mut len: FnPtr<fn(Ptr<i8>) -> usize> = FnPtr::<fn(Ptr<i8>) -> usize>::new(c_strlen);
```
