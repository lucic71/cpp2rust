# Special-cased Library Types

Library types are translated by [type rules](../../rules/overview.md), and
the converter does nothing for them beyond applying the rule. It has no code
that knows a library type or function by name: their types, constructors,
methods, operators, default values and destruction all come from rules and
from the [requirement impls](./traits.md#requirement-impls) that connect them
to user classes.

The converter's part in the declaration of a variable of a library type is
the declaration form (`let`, `object!`, boxing in `Value`) and the
`DestroyGuard`, which it adds for any variable whose type needs destruction.
A library type needs destruction when its C++ destructor is not trivial, so
the Rust type that a rule maps such a type to must implement `Destructible`.

The few library entities that the converter does treat specially are listed
below.

## Calls that are transparent

A library call that a rule translates to its first argument unchanged is
looked through by the converter when it decides whether an expression
designates an existing object or a temporary. The assignment of the result
of such a call on `c` to `b` is therefore emitted with `c` itself as the
operand of `assign!`.

## `__builtin_is_constant_evaluated`

A call to `__builtin_is_constant_evaluated` is emitted as the literal `true`
or `false`, according to whether the converter is translating a
constant-evaluated expression.

## Pointers to library functions

Taking the address of a library function that has a rule yields the name
`c_<function>` (for example `c_strlen`), a function that the runtime library
must provide under that name in both models.
