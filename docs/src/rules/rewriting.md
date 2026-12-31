# Rule Rewriting

When a rule [matches](./matching.md), the converter does not call the target
function. It expands the body of the target at the use, substituting the
translated arguments for the parameters `a0`, `a1`, ... and the bound types for
the generics `T1`, `T2`, ... The body is the list of fragments that the
[Rules IR](./ir.md) stores, and the same expansion code serves both models. The
target declares a reference parameter as a marker (`LvalueRef<T>`,
`RvalueRef<T>`) and an object that C++ passes by value as `ParameterObject<T>`;
how an argument is passed is decided by the type that the source rule declares
for the parameter, never by what the body does with it.

## Arguments

The arguments of a rule are numbered like the parameters of the source rule:

- For a member call or a member access, `a0` is the object and the call
  arguments follow. For `p->f(x)`, `a0` is the pointer `p`, which is passed
  where the rule expects a reference to the object.
- For a free function call, a construction or a braced initialization, the
  arguments are those of the use. An initializer list has one argument, its
  backing array.
- For a rewritten comparison, the two operands as written.
- Default arguments of the use are arguments like the others.
- A copy or move construction that C++ inserts for an argument is looked
  through when the source rule declares the parameter as a reference: the
  reference binds to the object that is copied.

## Fragments

| Fragment | Emitted as |
| --- | --- |
| `text` | the text, verbatim |
| `generic` `Tn` | the translation of its [binding](./matching.md#bindings): a Rust type, a reference marker such as `LvalueRef<Const<i32>>`, or a value |
| `placeholder` `aN` | the translated argument, see below, in parentheses |
| `method_call` | the receiver fragments followed by the body fragments |
| `generic_call` `Tn::method(args)` | `<Type>::method(args)`, or `<Type as Trait<_, ...>>::method(args)` when a bound on `Tn` names a trait whose requirement declares `method` |
| `va_args` | `Box::<[VaArg]>::from([...])` of the arguments after the last fixed parameter |
| `ret` | the storage that the result is constructed in, for rules that take `ret` |

`T1::default_constructed()` is special: unless the type is a user-defined class
with a non-trivial default constructor, it is emitted as the default value of
the type instead of the call.

A body with several statements is wrapped in `{ }` so that it stays one
expression.

## How a parameter is filled

### By the declared parameter type

The type in the first column is the one that the source rule (`src*.cpp`)
declares:

| Parameter of the source rule | What the use of `aN` becomes |
| --- | --- |
| `T &`, `const T &`, `T &&`, `const T &&` | a pointer to the argument followed by `.bind_lvalue()`, `.bind_lvalue_const()`, `.bind_rvalue()`, `.bind_rvalue_const()` |
| forwarding reference `Tn &&` | the same, with the method chosen by the argument: `bind_lvalue` or `bind_lvalue_const` for an lvalue, `bind_rvalue` or `bind_rvalue_const` otherwise; or the [forwarded argument](#forwarded-arguments) |
| a class by value that is constructed in storage (a library class template, or a class that is not passed in registers), or a dependent type by value (`T1 first`) | a pointer to a temporary that holds the argument, followed by `.bind_parameter_object()` |
| any other type by value (scalars, pointers) | the value of the argument, converted to the C++ parameter type if an implicit conversion applies |
| the object of a member call or member access | a pointer to the object; for `p->f()`, the pointer `p` itself |
| a trailing parameter pack | the [forwarded arguments](#forwarded-arguments) |

When a pointer to the argument is needed:

- an argument with no address (a literal, a call result) is first stored in a
  [temporary](../codegen/temporaries.md), converted to the C++ parameter type,
  and the pointer is to that temporary;
- an argument whose Rust type differs from that of the parameter although the
  C++ types are the same (`size_t` and `unsigned long`) gets a pointer cast.

If the body is a single expression with no `{`, `}` or `;`, a temporary is
built where the body uses the parameter, as in `(&mut (3))`. Otherwise the
temporaries are declared before the statement and initialized where the body
uses the parameter, or bound before the body (see below).

An argument of a parameter that the target types with exactly one generic
(`a0: T3`) is first converted to the type bound to that generic, when its type
differs from it.

When the source rule declares a parameter by value but the function that the
use calls takes a non-const rvalue reference, an argument of a class type is
moved from: it goes through the move constructor of the class, or its copy
constructor if there is none, unless that construction is a bitwise move.

### Forwarded arguments

A rule whose source ends in a parameter pack, or has a forwarding reference
parameter, and whose target has a bound that passes that generic to a trait
with a [requirement](./loading.md#requirements), forwards those arguments to
the requirement. The trailing parameter of a pack rule receives all the
remaining arguments.

The arguments are passed as one tuple, each converted as an initializer of the
C++ parameter it is forwarded to, references bound to their markers. The
`impl` of the requirement that receives the tuple is
[emitted](./loading.md#emitted-trait-implementations). With the arguments
`1, next()` forwarded to the constructor of

```cpp
struct Point {
  int x;
  int y;
  Point(int x, int y) : x(x), y(y) { ++counter; }
};
```

the tuple is:

```rust
(
    <RvalueRef<i32>>::bind(&mut (1)),
    <RvalueRef<i32>>::bind(&mut (next_2())),
)
```

When C++ code cannot tell whether the object is constructed earlier and moved,
the constructed object itself is passed instead of the tuple, and no `impl` is
emitted for the call. This is the case when the requirement constructs the
object with `::new (p) Self(args...)`, the class is passed in registers, the
constructor is trivial or only sets fields to its parameters and to constants,
and at most one argument is forwarded or none of them has side effects. With
`Point(int x, int y) : x(x), y(y) {}` and the arguments `1, 2`, the object is:

```rust
{
    let mut __v: Point = ZeroInitialization::zero_init();
    Point::constructor_1(&raw mut __v, 1, 2);
    __v
}
```

## Evaluating arguments once and in order

C++ evaluates each argument once, before the call. A body may mention a
parameter several times, not at all, or in another order, and a use inside a
closure, a loop, a branch or the right operand of `&&` or `||` (the IR marks it
`conditional`) counts as evaluated any number of times. The converter binds an
argument to a variable before the body when:

- it has side effects and the body would not evaluate it exactly once and in
  order;
- it has side effects, a reference parameter is bound to a temporary of it,
  and the body is not a single expression, so that the temporary would be
  initialized out of order;
- it is a computed value, or contains a temporary, and the body uses it more
  than once;
- it is a string literal and the body uses it more than once.

Arguments with side effects that are evaluated before such an argument are
bound too, to keep the order. For an assignment operator the order is right to
left. Bit-fields are never bound.

Values are bound with `let` in a block around the body:

```rust
// rules/cctype/tgt_unsafe.rs
fn f1(a0: i32) -> i32 {
    if (0..=255).contains(&a0) {
        (a0 as u8).to_ascii_uppercase() as i32
    } else {
        a0
    }
}
```

```cpp
int a = toupper(c);
int b = toupper(next());
```

```rust
let mut a: i32 = if (0..=255).contains(&(c)) {
    ((c) as u8).to_ascii_uppercase() as i32
} else {
    (c)
};
let mut b: i32 = {
    let mut __tmp_0 = { next_1() };
    if (0..=255).contains(&(__tmp_0)) {
        ((__tmp_0) as u8).to_ascii_uppercase() as i32
    } else {
        (__tmp_0)
    }
};
```

If any bound argument is an object that the rule takes a pointer to, all are
bound by a `match`, objects as references, which keeps their temporaries alive
until the end of the statement.

Rule bodies therefore need no local variables just to avoid evaluating a
parameter twice.

## The result

### Results constructed in storage

A rule whose first target parameter is named `ret` constructs its result in
storage that the use provides, and returns nothing. Every use of `ret` in the
body is a pointer to that storage. Constructor rules of the classes that are
constructed in storage are written this way, and so is any rule that returns
such a class by value.

The storage is whatever the object is constructed in: a variable, a field, a
temporary, or the return slot of the enclosing function.

### Returning references

A rule whose source returns a reference returns the marker of that reference
(`LvalueRef<T1>` for `T1 &`). The converter handles the expansion like any call
that returns a reference, by how the result is used: left unused, read with
`.read()`, bound to a reference with `.bind_lvalue()`, or written through a
pointer.

Where the object is needed, the marker is turned into a pointer to the object,
`.as_ptr()` with a cast in the unsafe model and `.as_pointer()` in refcount,
and the pointer is used like that of any other reference.

## Variadic rules

A target parameter named `va` of type `Box<[VaArg]>` stands for the variadic
arguments of the source. Every use of `va` becomes a boxed slice of the
arguments after the fixed parameters:

```rust
// rules/fcntl/tgt_refcount.rs
fn f1(a0: i32, a1: i32, va: Box<[VaArg]>) -> i32 {
    let __res = match a1 {
        ...
        ::libc::F_SETFL => {
            let __flags = nix::fcntl::OFlag::from_bits_retain(i32::get(&va[0]));
            ...
```

```c
return fcntl(fd, F_SETFL, fl | O_NONBLOCK);
```

```rust
::libc::F_SETFL => {
    let __flags = nix::fcntl::OFlag::from_bits_retain(i32::get(
        &Box::<[VaArg]>::from([(fl | ::libc::O_NONBLOCK).into()])[0],
    ));
```

`O_NONBLOCK` in the argument is itself the expansion of a rule
(`int f7(void) { return O_NONBLOCK; }`, with target `::libc::O_NONBLOCK`).

## Preprocessor-side rewrites

A few properties of the fragments that the converter relies on are decided by
`rule-preprocessor` (see [The Rule Preprocessors](./preprocessors.md)):

- Comments are dropped and line breaks become single spaces, so the expansion
  of a body is one line of text.
- An identifier that names a parameter becomes a `placeholder` fragment, one
  that names a generic a `generic` fragment, `va` a `va_args` fragment and
  `ret` a `ret` fragment. `ret.clone()` is `ret` itself: every use of `ret`
  is already a fresh pointer.
- A path call on a generic, `T1::method(args)` or `<T1>::method(args)`, becomes
  a `generic_call` fragment. A path that names a trait with `as` is left as
  text.
- A method call is split into receiver and rest. The converter emits one after
  the other.
- A use of a parameter is marked `conditional` when it is inside a closure, a
  loop body, a branch of an `if` or a `match`, or the right operand of `&&` or
  `||`.
- A body with more than one statement, or with one statement and a tail
  expression, is marked `multi_statement`.

## What a rule author can rely on

- The body is expanded textually at the use. Translated arguments are spliced
  into it, so a local variable of the body can capture a name that an argument
  uses; locals use reserved-looking names (`__res`, `__flags`).
- Each argument is evaluated once and in C++ order whatever the body does.
- Whether a parameter receives a value, a reference marker or a parameter
  object follows from the source rule alone, so the target must declare each
  parameter accordingly.
- The same target text is expanded in both models unless `tgt_refcount.rs` has
  its own version of the rule.
