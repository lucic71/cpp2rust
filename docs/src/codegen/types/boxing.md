# Boxing

In the refcount model a variable that a pointer can be made to is boxed: its
type `T` is wrapped in `Value<T>`, an alias for `Rc<RefCell<T>>` (see
[Reference Counting](../../runtime/rc.md)), and its initializer in
`Rc::new(RefCell::new(...))`. Without the box, taking the address of a
variable would need a Rust reference, and arbitrary C++ aliasing cannot be
expressed with references. `Value`, `Rc::new(RefCell::new(...))`,
`.borrow()`, `.borrow_mut()` and `.as_pointer()` are spelled by the converter.

## Which variables are boxed

A local variable or parameter stays unboxed, a plain `let mut x: T`, when
both hold:

- Its type can be stored directly: a scalar, a pointer, an array whose
  elements are not arrays, a user-defined struct, or a library type whose rule
  maps it to a refcount pointer (such as a vector iterator), and the type has
  no destructor to run. A local that is constructed by a rule which only
  needs access to it, such as a `std::vector`, also qualifies.
- No pointer to it is ever made. Any use other than reading or writing the
  variable's value, or a field or element of it, counts as making a pointer:
  `&x`, binding a reference to it (including passing it by reference and
  calling a method on it), capturing it in a lambda, and array-to-pointer
  decay.

Everything else is boxed: globals and static locals, structured bindings,
lambda init-captures, `va_list` variables, and every local that fails one of
the two conditions.

```cpp
int a[3] = {1, 2, 3};     // only indexed
int arr2[3] = {1, 2, 3};
int *pa = arr2;           // decays
int x = 1;
int *px = &x;             // address taken
double dd = 1.5;          // only read and written
```

```rust
let mut a: [i32; 3] = [1, 2, 3];
let arr2: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
let mut pa: Ptr<i32> = arr2.decay();
let x: Value<i32> = Rc::new(RefCell::new(1));
let mut px: Ptr<i32> = (x.as_pointer());
let mut dd: f64 = 1.5_f64;
```

An unboxed variable is used by name (`dd`, `a[(0) as usize]`). A
boxed variable is read with `(*x.borrow())`, written with
`(*x.borrow_mut())`, and `x.as_pointer()` makes a `Ptr` to it.

## Conversion kinds

Not every type position is boxed. `ConverterRefCount` keeps a stack of
conversion kinds, and the construct that owns the type pushes one before
printing it:

- `FullRefCount`: boxed variable declarations and lambda captures;
  `Convert(QualType)` wraps the result in `Value<...>`.
- `Pointee`: field declarations and values stored in a `Value`; the bare type
  is printed, with arrays as `Box<[T]>`.
- `Unboxed`: parameter lists, return types, unboxed variables, and record
  names; the bare type is printed, with arrays as `[T; N]`.
- `Ptr`: pushed by a pointer type for its pointee; also printed bare.

The result by position:

| Position                           | `int`        | `Item`        | `int[3]`             |
| ---------------------------------- | ------------ | ------------- | -------------------- |
| boxed local, global                | `Value<i32>` | `Value<Item>` | `Value<Box<[i32]>>`  |
| unboxed local                      | `i32`        | `Item`        | `[i32; 3]`           |
| function parameter, return type    | `i32`        | `Item`        | decays to `Ptr<i32>` |
| struct field                       | `i32`        | `Item`        | `Box<[i32]>`         |
| pointee of `Ptr<T>`                | `i32`        | `Item`        | `i32` (element)      |

## Parameters

Parameters arrive unboxed. A parameter that must be boxed is re-boxed by the
first statements of the function, under the same name; the others are left
alone:

```cpp
int twice(int a) { return a + a; }
int deref(int a) { int *p = &a; return *p; }
```

```rust
pub fn twice_1(mut a: i32) -> i32 {
    return (a + a);
}
pub fn deref_2(a: i32) -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(a));
    let mut p: Ptr<i32> = (a.as_pointer());
    return (p.read());
}
```

C++ passes arguments by copy, so signatures stay unboxed. Reference
parameters are never boxed: they arrive as `LvalueRef<T>` or `RvalueRef<T>`
and are unwrapped to a `Ptr<T>` by `as_pointer()` or `const_cast()` (see
[Pointers and References](./pointers.md#references)). The variadic
arguments of a variadic function are boxed as
`let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));`.

## Fields and nested arrays

Struct fields are stored inline, arrays and library containers included, so
that a whole struct is a single allocation, and a pointer to a field records
the struct's allocation and the field's byte offset (see
[Pointers](pointers.md)). Nested arrays store their inner levels inline too:
`int m[2][2]` is `Value<Box<[Box<[i32]>]>>`. As nothing inside a struct is a
`Value`, a struct with a defaulted copy constructor derives `Clone`, which
copies its arrays.

Class objects built with `object!(name, ...)` and temporaries built with
`temporary!` are always in a `Value` in the refcount model, since their
constructor receives a pointer to them. The exception is
`object!(mut name, (Type), |name| init)`, emitted for a local that a rule
constructs and only needs access to: it declares a `Local<Type>` and gives
`init` a `&mut` to it.
